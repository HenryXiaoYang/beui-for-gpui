//! Draws a scene split into layers: each layer's content goes to a texture of its own, through
//! its filters, and onto its parent.

use crate::{
    Transform,
    backend::{Compiler, Pipeline, Renderer, Texture, texture_size},
    effect::{Filter, LayerParams},
    scene_tree::{self, Extent, Item, Layer, intersect, is_empty},
    shader::{MAX_UNIFORMS, ShaderParams},
    snapshot::Picture,
};
use anyhow::{Context as _, Result};
use bytemuck::{Pod, Zeroable};
use gpui::{DevicePixels, Rgba, Scene, SharedString, Size};
use parking_lot::Mutex;
use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

/// The fragment shaders in `passes.wgsl`, and whether they mix with what is there. Only drawing a
/// layer onto its parent does.
pub(crate) const PASSES: [(&str, bool); 5] = [
    ("composite", true),
    ("blur", false),
    ("resample", false),
    ("color_matrix", false),
    ("drop_shadow", false),
];

/// Compiles shaders, on any thread.
pub(crate) trait Compile {
    /// One of [`PASSES`].
    fn pass(&self, name: &'static str, blending: bool) -> Result<Pipeline>;
    fn custom(&self, source: &str, reads_layer: bool) -> Result<Pipeline>;
}

/// What a renderer does for the layers of the frame it is drawing. Textures have premultiplied
/// colors, and what is drawn first is there for what is drawn next.
pub(crate) trait Canvas {
    /// A texture that can be drawn to and read, with anything in it.
    fn allocate(&mut self, size: [usize; 2]) -> Result<Texture>;
    /// Makes the texture black with this alpha.
    fn clear(&mut self, texture: &Texture, alpha: f32) -> Result<()>;
    /// Copies the box at `origin` of `from` to the top left of `to`.
    fn copy(
        &mut self,
        from: &Texture,
        origin: [usize; 2],
        size: [usize; 2],
        to: &Texture,
    ) -> Result<()>;
    /// Draws `scene` into `texture`, whose top left corner is at `origin` in the scene. Clears the
    /// texture to black with the given alpha first, if there is one.
    fn draw_scene(
        &mut self,
        scene: &Scene,
        texture: &Texture,
        origin: [f32; 2],
        clear: Option<f32>,
    ) -> Result<()>;
    fn draw_quad(&mut self, target: &Texture, draw: Draw) -> Result<()>;
}

/// Four corners through `quad_vertex` and a fragment shader.
pub(crate) struct Draw<'a> {
    pub pipeline: &'a Pipeline,
    /// For the slots from [`beui_shaders::QUAD_BUFFER`] on: the quad, the uniforms of the pass or
    /// custom shader, and the custom shader's own values, which can be empty.
    pub uniforms: [&'a [u8]; 3],
    /// For the slots from [`beui_shaders::SOURCE_TEXTURE`] on.
    pub textures: [Option<&'a Texture>; 3],
    /// `left, top, right, bottom` in the target.
    pub scissor: [usize; 4],
    /// Whether what the target holds can go.
    pub clear: bool,
}

/// Texture sizes are rounded up to this, so that a layer that grows a little every frame keeps
/// reusing textures.
const SIZE_STEP: usize = 64;
/// Blurs wider than this run at a lower resolution, where they look the same and read less.
const MAX_SIGMA: f32 = 8.;
/// How many pixels of free textures are kept between frames. A page can have a hundred small effects of
/// different sizes, and allocating their textures for each frame takes longer than drawing them.
const MAX_FREE_PIXELS: usize = 1 << 27;
/// A texture that no frame has used for this long is released, at the latest after twice the time.
const KEEP_FREE_TEXTURES: Duration = Duration::from_secs(1);

pub(crate) struct Compositor {
    compiler: Compiler,
    /// Compiles the passes, until the first frame with an effect takes them.
    compiling: Option<JoinHandle<Result<Passes>>>,
    passes: Passes,
    custom: Vec<CustomShader>,
    free: Arc<Mutex<FreeTextures>>,
}

/// Whether textures were released since a renderer looked last. Direct3D keeps their memory until the
/// thread that draws tells it to go on.
pub(crate) static RELEASED: AtomicBool = AtomicBool::new(false);

type Passes = HashMap<&'static str, Pipeline>;

struct FreeTexture {
    since: Instant,
    size: [usize; 2],
    texture: Texture,
}

/// Textures for the layers of later frames.
#[derive(Default)]
struct FreeTextures {
    /// The one that became free last comes last.
    textures: Vec<FreeTexture>,
    /// Whether [`release_unused`] is going to look at them again.
    watched: bool,
}

// SAFETY: Resources of Metal, Direct3D and wgpu can be released on any thread, and nothing else happens to
// these there.
unsafe impl Send for FreeTextures {}

/// How many of the free textures of these sizes, the oldest first, are more than are kept.
fn too_many(sizes: &[[usize; 2]]) -> usize {
    let mut kept = 0;
    let newest = sizes.iter().rev().take_while(|[w, h]| {
        kept += w * h;
        kept <= MAX_FREE_PIXELS
    });
    sizes.len() - newest.count()
}

/// Releases textures once they are not needed, also when the window doesn't draw anymore. `false` if the
/// system has no thread left for that.
fn release_unused(free: &Arc<Mutex<FreeTextures>>) -> bool {
    let free = Arc::downgrade(free);
    let watch = move || {
        loop {
            thread::sleep(KEEP_FREE_TEXTURES);
            let Some(shared) = free.upgrade() else { return };
            let mut lock = shared.lock();
            #[cfg(target_os = "linux")]
            let _forgotten = lock.textures.first().map(|free| free.texture.forget());
            lock.textures
                .retain(|free| free.since.elapsed() < KEEP_FREE_TEXTURES);
            RELEASED.store(true, Ordering::Release);
            lock.watched = !lock.textures.is_empty();
            if !lock.watched {
                return;
            }
        }
    };
    thread::Builder::new().spawn(watch).is_ok()
}

struct CustomShader {
    source: SharedString,
    reads_layer: bool,
    /// `None` if it failed to compile, so that it is reported once.
    pipeline: Option<Pipeline>,
}

/// A texture holding a rectangle of the scene: `x, y, width, height`, in whole device pixels. The
/// texture itself can be larger.
#[derive(Clone)]
struct Tile {
    texture: Texture,
    size: [usize; 2],
    rect: [f32; 4],
}

impl Tile {
    /// The part of the scene the whole texture covers, which can be more than the tile uses.
    fn placement(&self) -> [f32; 4] {
        let [width, height] = self.size.map(|side| side as f32);
        [self.rect[0], self.rect[1], width, height]
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct QuadUniforms {
    rows: [[f32; 4]; 3],
    rect: [f32; 4],
    dest: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Default, Pod, Zeroable)]
struct PassUniforms {
    source: [f32; 4],
    mask: [f32; 4],
    backdrop: [f32; 4],
    shape: [f32; 4],
    radii: [f32; 4],
    layer: [f32; 4],
    extra: [f32; 4],
    region: [f32; 4],
    mirror: [f32; 4],
    matrix: [[f32; 4]; 4],
    offset: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct CustomUniforms {
    bounds: [f32; 4],
    scale: [f32; 4],
    source: [f32; 4],
}

/// What [`Compositor::draw_quad`] turns into a [`Draw`].
struct Quad<'a> {
    pipeline: &'a Pipeline,
    /// The box to draw, in the space of the scene before `transform`.
    rect: [f32; 4],
    transform: Transform,
    /// The pass or custom shader uniforms, then the custom shader's own values.
    uniforms: [&'a [u8]; 2],
    textures: [Option<&'a Texture>; 3],
    scissor: Option<Extent>,
    clear: bool,
}

/// Every shader that drawing `items` needs, and whether it reads a layer.
fn find_shaders<'a>(items: &'a [Item], found: &mut Vec<(&'a SharedString, bool)>) {
    for item in items {
        match item {
            Item::Shader { params, .. } => found.push((&params.source, false)),
            Item::Layer(layer) if !layer.is_invisible() => {
                find_shaders(&layer.items, found);
                find_shaders(layer.mask.as_deref().unwrap_or_default(), found);
                found.extend(
                    layer
                        .params
                        .shader
                        .iter()
                        .map(|shader| (&shader.source, true)),
                );
            }
            Item::Layer(_) | Item::Primitives { .. } | Item::Picture { .. } => {}
        }
    }
}

fn compile_passes(compiler: &Compiler) -> Result<Passes> {
    let compile = |&(name, blending): &_| Ok((name, compiler.pass(name, blending)?));
    at_once(&PASSES, compile).into_iter().collect()
}

/// Does `work` for each item on a thread of its own, or here if the system has none left.
fn at_once<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let work = &work;
    thread::scope(|scope| {
        let start = |item| {
            let thread = thread::Builder::new().spawn_scoped(scope, move || work(item));
            thread.map_err(|_| item)
        };
        let threads: Vec<_> = items.iter().map(start).collect();
        let finish = |thread: Result<thread::ScopedJoinHandle<R>, &T>| match thread {
            Ok(thread) => thread
                .join()
                .unwrap_or_else(|panic| std::panic::resume_unwind(panic)),
            Err(item) => work(item),
        };
        threads.into_iter().map(finish).collect()
    })
}

/// Starts at an even pixel, so that the blocks of two by two in which GPUs work out `fwidth` are the
/// same ones as without a layer.
fn whole_pixels(extent: &Extent) -> [f32; 4] {
    let [left, top] = [extent[0], extent[1]].map(|edge| (edge / 2.).floor() * 2.);
    [left, top, extent[2].ceil() - left, extent[3].ceil() - top]
}

/// Filters that only change colors, as one matrix with an offset column.
fn color_matrix(filter: &Filter) -> Option<[[f32; 5]; 4]> {
    let saturate = |s: f32| {
        [
            [
                0.213 + 0.787 * s,
                0.715 - 0.715 * s,
                0.072 - 0.072 * s,
                0.,
                0.,
            ],
            [
                0.213 - 0.213 * s,
                0.715 + 0.285 * s,
                0.072 - 0.072 * s,
                0.,
                0.,
            ],
            [
                0.213 - 0.213 * s,
                0.715 - 0.715 * s,
                0.072 + 0.928 * s,
                0.,
                0.,
            ],
            [0., 0., 0., 1., 0.],
        ]
    };
    let linear = |slope: f32, offset: f32| {
        [
            [slope, 0., 0., 0., offset],
            [0., slope, 0., 0., offset],
            [0., 0., slope, 0., offset],
            [0., 0., 0., 1., 0.],
        ]
    };
    Some(match *filter {
        Filter::Brightness(v) => linear(v, 0.),
        Filter::Contrast(v) => linear(v, 0.5 - 0.5 * v),
        Filter::Invert(v) => linear(1. - 2. * v, v),
        Filter::Saturate(v) => saturate(v),
        Filter::Grayscale(v) => {
            let s = 1. - v.min(1.);
            [
                [
                    0.2126 + 0.7874 * s,
                    0.7152 - 0.7152 * s,
                    0.0722 - 0.0722 * s,
                    0.,
                    0.,
                ],
                [
                    0.2126 - 0.2126 * s,
                    0.7152 + 0.2848 * s,
                    0.0722 - 0.0722 * s,
                    0.,
                    0.,
                ],
                [
                    0.2126 - 0.2126 * s,
                    0.7152 - 0.7152 * s,
                    0.0722 + 0.9278 * s,
                    0.,
                    0.,
                ],
                [0., 0., 0., 1., 0.],
            ]
        }
        Filter::Sepia(v) => {
            let s = 1. - v.min(1.);
            [
                [
                    0.393 + 0.607 * s,
                    0.769 - 0.769 * s,
                    0.189 - 0.189 * s,
                    0.,
                    0.,
                ],
                [
                    0.349 - 0.349 * s,
                    0.686 + 0.314 * s,
                    0.168 - 0.168 * s,
                    0.,
                    0.,
                ],
                [
                    0.272 - 0.272 * s,
                    0.534 - 0.534 * s,
                    0.131 + 0.869 * s,
                    0.,
                    0.,
                ],
                [0., 0., 0., 1., 0.],
            ]
        }
        Filter::HueRotate(degrees) => {
            let (s, c) = degrees.to_radians().sin_cos();
            [
                [
                    0.213 + c * 0.787 - s * 0.213,
                    0.715 - c * 0.715 - s * 0.715,
                    0.072 - c * 0.072 + s * 0.928,
                    0.,
                    0.,
                ],
                [
                    0.213 - c * 0.213 + s * 0.143,
                    0.715 + c * 0.285 + s * 0.140,
                    0.072 - c * 0.072 - s * 0.283,
                    0.,
                    0.,
                ],
                [
                    0.213 - c * 0.213 - s * 0.787,
                    0.715 - c * 0.715 + s * 0.715,
                    0.072 + c * 0.928 + s * 0.072,
                    0.,
                    0.,
                ],
                [0., 0., 0., 1., 0.],
            ]
        }
        Filter::ColorMatrix(matrix) => matrix,
        Filter::Blur(_) | Filter::DropShadow { .. } => return None,
    })
}

impl Compositor {
    /// Compiles the passes on another thread, so that they are there before the window's first
    /// effect. The first time on a machine that takes tens of milliseconds.
    pub fn new(compiler: Compiler) -> Self {
        let passes = compiler.clone();
        let compile = move || compile_passes(&passes);
        Self {
            // Without the thread the first frame with an effect does it.
            compiling: thread::Builder::new().spawn(compile).ok(),
            compiler,
            passes: HashMap::new(),
            custom: Vec::new(),
            free: Arc::default(),
        }
    }

    /// Draws a whole frame into `texture`, over black with the given alpha.
    pub fn draw(
        &mut self,
        canvas: &mut Renderer,
        items: &[Item],
        texture: &Texture,
        size: Size<DevicePixels>,
        alpha: f32,
    ) -> Result<()> {
        self.compile_shaders(items);
        if self.passes.is_empty() {
            let compiled = match self.compiling.take().map(JoinHandle::join) {
                Some(Ok(passes)) => passes,
                Some(Err(panic)) => std::panic::resume_unwind(panic),
                None => compile_passes(&self.compiler),
            };
            match compiled {
                Ok(passes) => self.passes = passes,
                Err(error) => log::error!("{error:#}"),
            }
        }
        self.draw_root(canvas, items, texture, size, alpha)
    }

    fn pipeline(&self, name: &str) -> Result<&Pipeline> {
        self.passes
            .get(name)
            .with_context(|| format!("the {name} pass did not compile"))
    }

    /// Compiles the shaders in `items` that are new, all at once: a page can bring several, and its
    /// first frame has to wait for them.
    fn compile_shaders(&mut self, items: &[Item]) {
        let mut used = Vec::new();
        find_shaders(items, &mut used);
        let mut new: Vec<(&SharedString, bool)> = Vec::new();
        for (source, reads_layer) in used {
            if self.custom_shader(source, reads_layer).is_none()
                && !new.contains(&(source, reads_layer))
            {
                new.push((source, reads_layer));
            }
        }
        if new.is_empty() {
            return;
        }
        let compiler = &self.compiler;
        self.custom
            .extend(at_once(&new, |&(source, reads_layer)| CustomShader {
                pipeline: compiler
                    .custom(source, reads_layer)
                    .inspect_err(|error| log::error!("custom shader: {error:#}"))
                    .ok(),
                source: source.clone(),
                reads_layer,
            }));
    }

    fn custom_shader(&self, source: &SharedString, reads_layer: bool) -> Option<&CustomShader> {
        // Sources can be long and are looked up every frame, so this neither hashes one nor reads it
        // again when it is the same string.
        self.custom.iter().find(|known| {
            known.reads_layer == reads_layer
                && (std::ptr::eq(&*known.source, &**source) || known.source == *source)
        })
    }

    fn texture(&mut self, canvas: &mut Renderer, rect: [f32; 4]) -> Result<Tile> {
        // Every graphics card takes textures of 16384 on a side, larger than any screen.
        let size = [rect[2], rect[3]].map(|side| {
            (side.max(1.) as usize)
                .next_multiple_of(SIZE_STEP)
                .min(16384)
        });
        let mut free = self.free.lock();
        let found = free.textures.iter().rposition(|free| free.size == size);
        let texture = found.map(|index| free.textures.remove(index).texture);
        drop(free);
        Ok(Tile {
            texture: texture.map_or_else(|| canvas.allocate(size), Ok)?,
            size,
            rect,
        })
    }

    /// Makes the tile's texture available to later passes. They run in order, so it may be reused
    /// within the frame.
    fn recycle(&mut self, tile: Tile) {
        let mut free = self.free.lock();
        free.textures.push(FreeTexture {
            since: Instant::now(),
            size: tile.size,
            texture: tile.texture,
        });
        let sizes: Vec<_> = free.textures.iter().map(|free| free.size).collect();
        free.textures.drain(..too_many(&sizes));
        if !free.watched {
            free.watched = release_unused(&self.free);
        }
    }

    fn draw_root(
        &mut self,
        canvas: &mut Renderer,
        items: &[Item],
        texture: &Texture,
        size: Size<DevicePixels>,
        alpha: f32,
    ) -> Result<()> {
        let rect = [0., 0., size.width.0 as f32, size.height.0 as f32];
        let target = Tile {
            size: texture_size(texture),
            texture: texture.clone(),
            rect,
        };
        let reads_target = items
            .iter()
            .any(|item| matches!(item, Item::Layer(layer) if layer.reads_parent()));
        if !reads_target {
            return self.draw_items(canvas, items, &target, alpha);
        }
        // A window's drawable can't be read back, so draw elsewhere and copy.
        let root = self.texture(canvas, rect)?;
        self.draw_items(canvas, items, &root, alpha)?;
        let pipeline = self.pipeline("resample")?;
        let uniforms = PassUniforms {
            source: root.placement(),
            extra: [1., 0., 0., 0.],
            ..Default::default()
        };
        self.draw_quad(
            canvas,
            &target,
            Quad {
                pipeline,
                rect,
                transform: Transform::IDENTITY,
                uniforms: [bytemuck::bytes_of(&uniforms), &[]],
                textures: [Some(&root.texture), None, None],
                scissor: None,
                clear: true,
            },
        )?;
        self.recycle(root);
        Ok(())
    }

    /// Draws `items` into `target` after clearing it to black with the given alpha.
    fn draw_items(
        &mut self,
        canvas: &mut Renderer,
        items: &[Item],
        target: &Tile,
        alpha: f32,
    ) -> Result<()> {
        let mut clear = Some(alpha);
        if !matches!(items.first(), Some(Item::Primitives { .. })) {
            canvas.clear(&target.texture, alpha)?;
            clear = None;
        }
        for item in items {
            match item {
                Item::Primitives { scene, .. } => {
                    let origin = [target.rect[0], target.rect[1]];
                    canvas.draw_scene(scene, &target.texture, origin, clear.take())?;
                }
                Item::Layer(layer) if layer.is_invisible() => {}
                Item::Layer(layer) => self.draw_layer(canvas, layer, target)?,
                Item::Shader { params, clip } => {
                    self.draw_custom(canvas, params, None, Some(*clip), target)?;
                }
                Item::Picture { picture, clip } => {
                    self.draw_picture(canvas, picture, clip, target)?;
                }
            }
        }
        Ok(())
    }

    fn draw_layer(&mut self, canvas: &mut Renderer, layer: &Layer, target: &Tile) -> Result<()> {
        let params = &*layer.params;
        let content_rect = whole_pixels(&layer.content_extent());
        let mut content = self.texture(canvas, content_rect)?;
        self.draw_items(canvas, &layer.items, &content, 0.)?;
        for filter in &params.filters {
            content = self.filter(canvas, content, filter, false)?;
        }
        if let Some(shader) = &params.shader {
            let shaded = self.texture(canvas, content_rect)?;
            if self.draw_custom(canvas, shader, Some(&content), None, &shaded)? {
                self.recycle(std::mem::replace(&mut content, shaded));
            } else {
                self.recycle(shaded);
            }
        }

        let drawn = whole_pixels(&layer.drawn_extent());
        let mask = match &layer.mask {
            Some(items) => {
                let mask = self.texture(canvas, drawn)?;
                self.draw_items(canvas, items, &mask, 0.)?;
                Some(mask)
            }
            None => None,
        };

        let backdrop = if layer.reads_parent() {
            let [x, y, w, h] = params.shape;
            let area = if params.backdrop.is_empty() {
                layer.shown_extent()
            } else {
                scene_tree::transform_extent(&params.transform, &[x, y, x + w, y + h])
            };
            self.backdrop(canvas, params, &area, target)?
        } else {
            None
        };

        let uniforms = PassUniforms {
            source: content.placement(),
            mask: mask
                .as_ref()
                .map(Tile::placement)
                .unwrap_or([0., 0., 1., 1.]),
            backdrop: backdrop
                .as_ref()
                .map(Tile::placement)
                .unwrap_or([0., 0., 1., 1.]),
            shape: params.shape,
            radii: params.radii,
            layer: [
                params.opacity,
                mask.is_some() as u32 as f32,
                params.clip as u32 as f32,
                (backdrop.is_some() && !params.backdrop.is_empty()) as u32 as f32,
            ],
            extra: [params.blend as u32 as f32, 0., 0., 0.],
            ..Default::default()
        };
        let pipeline = self.pipeline("composite")?;
        self.draw_quad(
            canvas,
            target,
            Quad {
                pipeline,
                rect: drawn,
                transform: params.transform,
                uniforms: [bytemuck::bytes_of(&uniforms), &[]],
                textures: [
                    Some(&content.texture),
                    mask.as_ref().map(|tile| &tile.texture),
                    backdrop.as_ref().map(|tile| &tile.texture),
                ],
                scissor: Some(layer.clip),
                clear: false,
            },
        )?;
        for tile in [Some(content), mask, backdrop].into_iter().flatten() {
            self.recycle(tile);
        }
        Ok(())
    }

    /// What is behind `area` of the target, through the layer's backdrop filters.
    fn backdrop(
        &mut self,
        canvas: &mut Renderer,
        params: &LayerParams,
        area: &Extent,
        target: &Tile,
    ) -> Result<Option<Tile>> {
        let [x, y, w, h] = target.rect;
        // The texture is smaller than that around a huge blur.
        let [width, height] = target.size.map(|side| side as f32);
        let area = intersect(area, &[x, y, x + w.min(width), y + h.min(height)]);
        if is_empty(&area) {
            return Ok(None);
        }
        let rect = whole_pixels(&area);
        let mut tile = self.texture(canvas, rect)?;
        // `rect` was intersected with the target and rounded to whole pixels, and the tile was
        // allocated to hold it.
        canvas.copy(
            &target.texture,
            [(rect[0] - x) as usize, (rect[1] - y) as usize],
            [rect[2] as usize, rect[3] as usize],
            &tile.texture,
        )?;
        for filter in &params.backdrop {
            tile = self.filter(canvas, tile, filter, true)?;
        }
        Ok(Some(tile))
    }

    fn filter(
        &mut self,
        canvas: &mut Renderer,
        source: Tile,
        filter: &Filter,
        mirror: bool,
    ) -> Result<Tile> {
        if let Some(matrix) = color_matrix(filter) {
            let uniforms = PassUniforms {
                source: source.placement(),
                matrix: matrix.map(|[r, g, b, a, _]| [r, g, b, a]),
                offset: matrix.map(|row| row[4]),
                ..Default::default()
            };
            let out = self.pass(
                canvas,
                "color_matrix",
                &uniforms,
                &source,
                None,
                source.rect,
            )?;
            self.recycle(source);
            return Ok(out);
        }
        match *filter {
            Filter::DropShadow { x, y, blur, color } => {
                let blurred = self.blur(canvas, &source, blur, mirror)?;
                let color = Rgba::from(color);
                let uniforms = PassUniforms {
                    source: source.placement(),
                    offset: [x, y, 0., 0.],
                    matrix: [
                        [color.r, color.g, color.b, color.a],
                        [0.; 4],
                        [0.; 4],
                        [0.; 4],
                    ],
                    ..Default::default()
                };
                let mask = blurred.as_ref().unwrap_or(&source);
                let out = self.pass(
                    canvas,
                    "drop_shadow",
                    &uniforms,
                    &source,
                    Some(mask),
                    source.rect,
                )?;
                for tile in [Some(source), blurred].into_iter().flatten() {
                    self.recycle(tile);
                }
                Ok(out)
            }
            Filter::Blur(sigma) => match self.blur(canvas, &source, sigma, mirror)? {
                Some(blurred) => {
                    self.recycle(source);
                    Ok(blurred)
                }
                None => Ok(source),
            },
            _ => Ok(source),
        }
    }

    /// `None` when `sigma` is too small to change anything.
    fn blur(
        &mut self,
        canvas: &mut Renderer,
        source: &Tile,
        sigma: f32,
        mirror: bool,
    ) -> Result<Option<Tile>> {
        if sigma < 0.05 {
            return Ok(None);
        }
        let mut sigma = sigma;
        let mut levels = 0;
        let mut current = source.clone();
        while sigma > MAX_SIGMA && current.rect[2] >= 16. && current.rect[3] >= 16. {
            let half = [
                0.,
                0.,
                (current.rect[2] / 2.).ceil(),
                (current.rect[3] / 2.).ceil(),
            ];
            let uniforms = PassUniforms {
                source: current.placement(),
                extra: [2., 0., 0., 0.],
                region: [0., 0., current.rect[2], current.rect[3]],
                mirror: [mirror as u32 as f32, 0., 0., 0.],
                ..Default::default()
            };
            let next = self.pass(canvas, "resample", &uniforms, &current, None, half)?;
            if levels > 0 {
                self.recycle(current);
            }
            current = next;
            // Averaging 2x2 blocks already blurred by a quarter pixel's variance.
            sigma = ((sigma * sigma - 0.25).max(0.)).sqrt() / 2.;
            levels += 1;
        }
        for (index, direction) in [[1., 0.], [0., 1.]].into_iter().enumerate() {
            let uniforms = PassUniforms {
                source: current.placement(),
                extra: [0., sigma, direction[0], direction[1]],
                region: [0., 0., current.rect[2], current.rect[3]],
                mirror: [mirror as u32 as f32, 0., 0., 0.],
                ..Default::default()
            };
            let next = self.pass(canvas, "blur", &uniforms, &current, None, current.rect)?;
            if index > 0 || levels > 0 {
                self.recycle(current);
            }
            current = next;
        }
        if levels > 0 {
            let uniforms = PassUniforms {
                source: current.placement(),
                extra: [0.5f32.powi(levels), 0., 0., 0.],
                region: [0., 0., current.rect[2], current.rect[3]],
                mirror: [mirror as u32 as f32, 0., 0., 0.],
                ..Default::default()
            };
            let next = self.pass(canvas, "resample", &uniforms, &current, None, source.rect)?;
            self.recycle(current);
            current = next;
        }
        Ok(Some(current))
    }

    /// Runs a pass over a whole new tile of the size of `rect`.
    fn pass(
        &mut self,
        canvas: &mut Renderer,
        fragment: &'static str,
        uniforms: &PassUniforms,
        source: &Tile,
        mask: Option<&Tile>,
        rect: [f32; 4],
    ) -> Result<Tile> {
        let out = self.texture(canvas, rect)?;
        let pipeline = self.pipeline(fragment)?;
        self.draw_quad(
            canvas,
            &out,
            Quad {
                pipeline,
                rect,
                transform: Transform::IDENTITY,
                uniforms: [bytemuck::bytes_of(uniforms), &[]],
                textures: [Some(&source.texture), mask.map(|tile| &tile.texture), None],
                scissor: None,
                clear: true,
            },
        )?;
        Ok(out)
    }

    /// Draws a snapshot of the window where it was taken.
    fn draw_picture(
        &mut self,
        canvas: &mut Renderer,
        picture: &Picture,
        clip: &Extent,
        target: &Tile,
    ) -> Result<()> {
        let [width, height] = picture.size;
        let rect = [0., 0., width, height];
        let uniforms = PassUniforms {
            source: rect,
            layer: [1., 0., 0., 0.],
            ..Default::default()
        };
        let pipeline = self.pipeline("composite")?;
        self.draw_quad(
            canvas,
            target,
            Quad {
                pipeline,
                rect,
                transform: Transform::IDENTITY,
                uniforms: [bytemuck::bytes_of(&uniforms), &[]],
                textures: [Some(&picture.texture), None, None],
                scissor: Some(*clip),
                clear: false,
            },
        )
    }

    /// Runs a custom shader over its box, or over the whole of `source` if it reads that. Returns
    /// `false` if the shader doesn't compile, and then nothing was drawn.
    fn draw_custom(
        &mut self,
        canvas: &mut Renderer,
        params: &ShaderParams,
        source: Option<&Tile>,
        scissor: Option<Extent>,
        target: &Tile,
    ) -> Result<bool> {
        let Some(pipeline) = self
            .custom_shader(&params.source, source.is_some())
            .and_then(|shader| shader.pipeline.as_ref())
        else {
            return Ok(false);
        };
        let rect = source.map_or(params.bounds, |tile| tile.rect);
        let uniforms = CustomUniforms {
            bounds: params.bounds,
            scale: [params.scale, 0., 0., 0.],
            source: rect,
        };
        let mut values = [[0f32; 4]; MAX_UNIFORMS];
        values[..params.uniforms.len()].copy_from_slice(&params.uniforms);
        self.draw_quad(
            canvas,
            target,
            Quad {
                pipeline,
                rect,
                transform: Transform::IDENTITY,
                uniforms: [bytemuck::bytes_of(&uniforms), bytemuck::bytes_of(&values)],
                textures: [source.map(|tile| &tile.texture), None, None],
                scissor,
                clear: source.is_some(),
            },
        )?;
        Ok(true)
    }

    fn draw_quad(&self, canvas: &mut Renderer, target: &Tile, quad: Quad) -> Result<()> {
        let [width, height] = target.size;
        let scissor = match quad.scissor {
            None => [0, 0, width, height],
            Some(clip) => {
                let [x, y] = [target.rect[0], target.rect[1]];
                let clip = [clip[0] - x, clip[1] - y, clip[2] - x, clip[3] - y];
                let clip = intersect(&clip, &[0., 0., width as f32, height as f32]);
                let clip = clip.map(f32::round);
                if is_empty(&clip) {
                    return Ok(());
                }
                clip.map(|edge| edge as usize)
            }
        };
        let [x, y, _, w] = quad.transform.matrix();
        let uniforms = QuadUniforms {
            rows: [x, y, w],
            rect: quad.rect,
            dest: target.placement(),
        };
        let source = quad.textures[0];
        canvas.draw_quad(
            &target.texture,
            Draw {
                pipeline: quad.pipeline,
                uniforms: [
                    bytemuck::bytes_of(&uniforms),
                    quad.uniforms[0],
                    quad.uniforms[1],
                ],
                // The shaders name all three, also those a pass has no use for.
                textures: quad.textures.map(|texture| texture.or(source)),
                scissor,
                clear: quad.clear,
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_textures_stay_within_their_limit() {
        let small = [64; 2];
        assert_eq!(too_many(&[small; 1000]), 0);
        // As a large panel grows, among many small effects.
        let mut sizes = vec![small; 1000];
        for step in 0..100 {
            sizes.push([4096, 4096 + step * 64]);
            sizes.drain(..too_many(&sizes));
            let pixels: usize = sizes.iter().map(|[w, h]| w * h).sum();
            assert!(pixels <= MAX_FREE_PIXELS, "{pixels} after {step}");
        }
        assert_eq!(sizes.len(), 3, "of the newest");
    }
}

//! Draws a scene split into layers: each layer's content goes to a texture of its own, through
//! its filters, and onto its parent.

use super::{
    super::{Texture, wgsl},
    Frame, MetalRenderer,
};
use crate::{
    Transform,
    effect::{Filter, LayerParams},
    scene_tree::{self, Extent, Item, Layer, intersect, is_empty},
    shader::{MAX_UNIFORMS, ShaderParams},
    snapshot::Picture,
};
use anyhow::{Context as _, Result};
use bytemuck::{Pod, Zeroable};
use dispatch2::{DispatchData, DispatchQoS, DispatchQueue, DispatchTime, GlobalQueueIdentifier};
use gpui::{DevicePixels, Rgba, SharedString, Size};
use objc2::{Message as _, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::NSString;
use objc2_metal::{
    MTLBlendFactor, MTLBlitCommandEncoder as _, MTLClearColor, MTLCommandBuffer as _,
    MTLCommandEncoder as _, MTLDevice, MTLLibrary, MTLLoadAction, MTLOrigin, MTLPixelFormat,
    MTLPrimitiveType, MTLRenderCommandEncoder as _, MTLRenderPassDescriptor,
    MTLRenderPipelineDescriptor, MTLRenderPipelineState, MTLSamplerAddressMode,
    MTLSamplerDescriptor, MTLSamplerMinMagFilter, MTLSamplerState, MTLScissorRect, MTLSize,
    MTLStorageMode, MTLStoreAction, MTLTexture, MTLTextureDescriptor, MTLTextureUsage,
};
use parking_lot::Mutex;
use std::{
    collections::HashMap,
    ptr::NonNull,
    sync::{Arc, Weak},
    thread::JoinHandle,
    time::{Duration, Instant},
};

type Pipeline = Retained<ProtocolObject<dyn MTLRenderPipelineState>>;

const PASSES_METALLIB: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/passes.metallib"));
/// Texture sizes are rounded up to this, so that a layer that grows a little every frame keeps
/// reusing textures.
const SIZE_STEP: usize = 64;
/// Blurs wider than this run at a lower resolution, where they look the same and read less.
const MAX_SIGMA: f32 = 8.;
/// Free textures kept between frames.
const MAX_FREE_TEXTURES: usize = 32;
/// A texture that no frame has used for this long is released, at the latest after twice the time.
const KEEP_FREE_TEXTURES: Duration = Duration::from_secs(1);

type Passes = HashMap<&'static str, Pipeline>;

pub(super) struct Compositor {
    /// Compiles the passes, until the first frame with an effect takes them.
    compiling: Option<JoinHandle<Result<Passes>>>,
    passes: Passes,
    sampler: Retained<ProtocolObject<dyn MTLSamplerState>>,
    custom: Vec<CustomShader>,
    free: Arc<Mutex<FreeTextures>>,
}

/// Textures for the layers of later frames.
#[derive(Default)]
struct FreeTextures {
    /// With the time they became free.
    textures: Vec<(Instant, Texture)>,
    /// Whether [`release_unused`] is going to look at them again.
    watched: bool,
}

// SAFETY: Metal's resources can be released on any thread, and nothing else happens to these there.
unsafe impl Send for FreeTextures {}

/// Releases textures once they are not needed, also when the window doesn't draw anymore.
fn release_unused(free: Weak<Mutex<FreeTextures>>) {
    let queue = DispatchQueue::global_queue(GlobalQueueIdentifier::QualityOfService(
        DispatchQoS::Utility,
    ));
    let after = DispatchTime::try_from(KEEP_FREE_TEXTURES).unwrap_or(DispatchTime::NOW);
    let release = move || {
        let Some(shared) = free.upgrade() else { return };
        let mut lock = shared.lock();
        lock.textures
            .retain(|(since, _)| since.elapsed() < KEEP_FREE_TEXTURES);
        lock.watched = !lock.textures.is_empty();
        if lock.watched {
            release_unused(free);
        }
    };
    if let Err(error) = queue.after(after, release) {
        log::error!("waiting to release textures: {error:?}");
    }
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
    rect: [f32; 4],
}

impl Tile {
    fn placement(&self) -> [f32; 4] {
        [
            self.rect[0],
            self.rect[1],
            self.texture.width() as f32,
            self.texture.height() as f32,
        ]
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

struct Draw<'a> {
    pipeline: &'a Pipeline,
    quad: QuadUniforms,
    /// The pass or custom shader uniforms, then the custom shader's own values.
    uniforms: [&'a [u8]; 2],
    textures: [Option<&'a ProtocolObject<dyn MTLTexture>>; 3],
    scissor: Option<Extent>,
    clear: bool,
}

impl Compositor {
    /// Compiles the passes on another thread, so that they are there before the window's first
    /// effect. The first time on a machine that takes tens of milliseconds.
    pub fn new(device: &ProtocolObject<dyn MTLDevice>) -> Result<Self> {
        let descriptor = MTLSamplerDescriptor::new();
        descriptor.setMinFilter(MTLSamplerMinMagFilter::Linear);
        descriptor.setMagFilter(MTLSamplerMinMagFilter::Linear);
        descriptor.setSAddressMode(MTLSamplerAddressMode::ClampToEdge);
        descriptor.setTAddressMode(MTLSamplerAddressMode::ClampToEdge);
        let compiled_on = device.retain();
        Ok(Self {
            compiling: Some(std::thread::spawn(move || {
                objc2::rc::autoreleasepool(|_| compile_passes(&compiled_on))
            })),
            passes: Passes::new(),
            sampler: device
                .newSamplerStateWithDescriptor(&descriptor)
                .context("creating the effect sampler")?,
            custom: Vec::new(),
            free: Arc::default(),
        })
    }

    fn pass(&self, name: &str) -> Result<&Pipeline> {
        self.passes
            .get(name)
            .with_context(|| format!("the {name} pass did not compile"))
    }

    /// Compiles the shaders in `items` that are new, all at once: a page can bring several, and its
    /// first frame has to wait for them.
    fn compile_shaders(&mut self, device: &ProtocolObject<dyn MTLDevice>, items: &[Item]) {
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
        let compiled = std::thread::scope(|scope| {
            let compile = |&(source, reads_layer): &(&SharedString, bool)| {
                let source = source.clone();
                scope.spawn(move || {
                    objc2::rc::autoreleasepool(|_| CustomShader {
                        pipeline: compile_shader(device, &source, reads_layer)
                            .inspect_err(|error| log::error!("custom shader: {error:#}"))
                            .ok(),
                        source,
                        reads_layer,
                    })
                })
            };
            let threads: Vec<_> = new.iter().map(compile).collect();
            let finished = threads.into_iter().map(|thread| thread.join());
            finished.collect::<std::thread::Result<Vec<_>>>()
        });
        self.custom
            .extend(compiled.unwrap_or_else(|panic| std::panic::resume_unwind(panic)));
    }

    fn custom_shader(&self, source: &SharedString, reads_layer: bool) -> Option<&CustomShader> {
        // Sources can be long and are looked up every frame, so this neither hashes one nor reads it
        // again when it is the same string.
        self.custom.iter().find(|known| {
            known.reads_layer == reads_layer
                && (std::ptr::eq(&*known.source, &**source) || known.source == *source)
        })
    }

    fn texture(&mut self, device: &ProtocolObject<dyn MTLDevice>, rect: [f32; 4]) -> Result<Tile> {
        // Metal devices take textures of at least 16384 on a side, larger than any screen.
        let [width, height] = [rect[2], rect[3]].map(|side| {
            (side.max(1.) as usize)
                .next_multiple_of(SIZE_STEP)
                .min(16384)
        });
        let mut free = self.free.lock();
        if let Some(index) = free
            .textures
            .iter()
            .position(|(_, texture)| texture.width() == width && texture.height() == height)
        {
            let (_, texture) = free.textures.swap_remove(index);
            return Ok(Tile { texture, rect });
        }
        drop(free);
        let descriptor = MTLTextureDescriptor::new();
        // SAFETY: Both sides are between 1 and the smallest supported maximum.
        unsafe {
            descriptor.setWidth(width);
            descriptor.setHeight(height);
        }
        descriptor.setPixelFormat(MTLPixelFormat::BGRA8Unorm);
        descriptor.setUsage(MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead);
        descriptor.setStorageMode(MTLStorageMode::Private);
        let texture = device
            .newTextureWithDescriptor(&descriptor)
            .context("allocating a layer texture")?;
        Ok(Tile { texture, rect })
    }

    /// Makes the tile's texture available to later passes. Metal keeps passes of one queue in
    /// order when they share a texture, so it may be reused within the frame.
    fn recycle(&mut self, tile: Tile) {
        let mut free = self.free.lock();
        if free.textures.len() >= MAX_FREE_TEXTURES {
            free.textures.remove(0);
        }
        free.textures.push((Instant::now(), tile.texture));
        if !std::mem::replace(&mut free.watched, true) {
            release_unused(Arc::downgrade(&self.free));
        }
    }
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

fn compile_shader(
    device: &ProtocolObject<dyn MTLDevice>,
    source: &str,
    reads_layer: bool,
) -> Result<Pipeline> {
    let source = NSString::from_str(&wgsl::custom(source, reads_layer)?);
    let library = device
        .newLibraryWithSource_options_error(&source, None)
        .map_err(|error| anyhow::anyhow!("{error}"))?;
    build_pipeline(device, &library, "custom_fragment", true)
}

fn compile_passes(device: &ProtocolObject<dyn MTLDevice>) -> Result<Passes> {
    let library = &*device
        .newLibraryWithData_error(&DispatchData::from_static_bytes(PASSES_METALLIB))
        .context("loading the effect passes")?;
    // Only drawing a layer onto its parent mixes with what is there.
    let passes = [
        ("composite", true),
        ("blur", false),
        ("resample", false),
        ("color_matrix", false),
        ("drop_shadow", false),
    ];
    let compiled = std::thread::scope(|scope| {
        let threads = passes.map(|(name, blending)| {
            let compile = move || Ok((name, build_pipeline(device, library, name, blending)?));
            scope.spawn(move || objc2::rc::autoreleasepool(|_| compile()))
        });
        threads.map(|thread| thread.join())
    });
    let compiled = compiled
        .into_iter()
        .map(|pass| pass.unwrap_or_else(|panic| std::panic::resume_unwind(panic)));
    compiled.collect()
}

fn build_pipeline(
    device: &ProtocolObject<dyn MTLDevice>,
    library: &ProtocolObject<dyn MTLLibrary>,
    fragment: &str,
    blending: bool,
) -> Result<Pipeline> {
    let function = |name: &str| {
        library
            .newFunctionWithName(&NSString::from_str(name))
            .with_context(|| format!("locating shader function {name}"))
    };
    let descriptor = MTLRenderPipelineDescriptor::new();
    descriptor.setLabel(Some(&NSString::from_str(fragment)));
    descriptor.setVertexFunction(Some(&*function("quad_vertex")?));
    descriptor.setFragmentFunction(Some(&*function(fragment)?));
    // SAFETY: Index zero is within the pipeline's color attachment array.
    let color = unsafe { descriptor.colorAttachments().objectAtIndexedSubscript(0) };
    color.setPixelFormat(MTLPixelFormat::BGRA8Unorm);
    color.setBlendingEnabled(blending);
    color.setSourceRGBBlendFactor(MTLBlendFactor::One);
    color.setSourceAlphaBlendFactor(MTLBlendFactor::One);
    color.setDestinationRGBBlendFactor(MTLBlendFactor::OneMinusSourceAlpha);
    color.setDestinationAlphaBlendFactor(MTLBlendFactor::OneMinusSourceAlpha);
    device
        .newRenderPipelineStateWithDescriptor_error(&descriptor)
        .map_err(|error| anyhow::anyhow!("creating the {fragment} pipeline: {error}"))
}

/// Starts at an even pixel, so that the blocks of two by two in which GPUs work out `fwidth` are the
/// same ones as without a layer.
fn whole_pixels(extent: &Extent) -> [f32; 4] {
    let [left, top] = [extent[0], extent[1]].map(|edge| (edge / 2.).floor() * 2.);
    [left, top, extent[2].ceil() - left, extent[3].ceil() - top]
}

fn quad(transform: &Transform, rect: [f32; 4], dest: [f32; 4]) -> QuadUniforms {
    let [x, y, _, w] = transform.matrix();
    QuadUniforms {
        rows: [x, y, w],
        rect,
        dest,
    }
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

impl MetalRenderer {
    pub(super) fn draw_layers(
        &mut self,
        frame: &mut Frame,
        items: &[Item],
        texture: &ProtocolObject<dyn MTLTexture>,
        size: Size<DevicePixels>,
        alpha: f64,
    ) -> Result<()> {
        let mut compositor = self.compositor.take().context("drawing within a frame")?;
        compositor.compile_shaders(&self.device, items);
        if let Some(thread) = compositor.compiling.take() {
            match thread.join() {
                Ok(Ok(passes)) => compositor.passes = passes,
                Ok(Err(error)) => log::error!("{error:#}"),
                Err(panic) => std::panic::resume_unwind(panic),
            }
        }
        let result = self.draw_root(&mut compositor, frame, items, texture, size, alpha);
        self.compositor = Some(compositor);
        result
    }

    fn draw_root(
        &mut self,
        compositor: &mut Compositor,
        frame: &mut Frame,
        items: &[Item],
        texture: &ProtocolObject<dyn MTLTexture>,
        size: Size<DevicePixels>,
        alpha: f64,
    ) -> Result<()> {
        let rect = [0., 0., size.width.0 as f32, size.height.0 as f32];
        let target = Tile {
            texture: texture.retain(),
            rect,
        };
        let reads_target = items
            .iter()
            .any(|item| matches!(item, Item::Layer(layer) if layer.reads_parent()));
        if !reads_target {
            return self.draw_items(compositor, frame, items, &target, alpha);
        }
        // A window's drawable can't be read back, so draw elsewhere and copy.
        let root = compositor.texture(&self.device, rect)?;
        self.draw_items(compositor, frame, items, &root, alpha)?;
        let pipeline = compositor.pass("resample")?;
        let uniforms = PassUniforms {
            source: root.placement(),
            extra: [1., 0., 0., 0.],
            ..Default::default()
        };
        self.draw_quad(
            compositor,
            frame,
            &target,
            Draw {
                pipeline,
                quad: quad(&Transform::IDENTITY, rect, rect),
                uniforms: [bytemuck::bytes_of(&uniforms), &[]],
                textures: [Some(&root.texture), None, None],
                scissor: None,
                clear: true,
            },
        )?;
        compositor.recycle(root);
        Ok(())
    }

    /// Draws `items` into `target` after clearing it to black with the given alpha.
    fn draw_items(
        &mut self,
        compositor: &mut Compositor,
        frame: &mut Frame,
        items: &[Item],
        target: &Tile,
        alpha: f64,
    ) -> Result<()> {
        let mut clear = Some(alpha);
        if !matches!(items.first(), Some(Item::Primitives { .. })) {
            clear_texture(frame, &target.texture, alpha)?;
            clear = None;
        }
        for item in items {
            match item {
                Item::Primitives { scene, .. } => {
                    let origin = [target.rect[0], target.rect[1]];
                    self.draw_scene(frame, scene, &target.texture, origin, clear.take())?;
                }
                Item::Layer(layer) if layer.is_invisible() => {}
                Item::Layer(layer) => self.draw_layer(compositor, frame, layer, target)?,
                Item::Shader { params, clip } => {
                    self.draw_custom(compositor, frame, params, None, Some(*clip), target)?;
                }
                Item::Picture { picture, clip } => {
                    self.draw_picture(compositor, frame, picture, clip, target)?;
                }
            }
        }
        Ok(())
    }

    fn draw_layer(
        &mut self,
        compositor: &mut Compositor,
        frame: &mut Frame,
        layer: &Layer,
        target: &Tile,
    ) -> Result<()> {
        let params = &*layer.params;
        let content_rect = whole_pixels(&layer.content_extent());
        let mut content = compositor.texture(&self.device, content_rect)?;
        self.draw_items(compositor, frame, &layer.items, &content, 0.)?;
        for filter in &params.filters {
            content = self.filter(compositor, frame, content, filter, false)?;
        }
        if let Some(shader) = &params.shader {
            let shaded = compositor.texture(&self.device, content_rect)?;
            if self.draw_custom(compositor, frame, shader, Some(&content), None, &shaded)? {
                compositor.recycle(std::mem::replace(&mut content, shaded));
            } else {
                compositor.recycle(shaded);
            }
        }

        let drawn = whole_pixels(&layer.drawn_extent());
        let mask = match &layer.mask {
            Some(items) => {
                let mask = compositor.texture(&self.device, drawn)?;
                self.draw_items(compositor, frame, items, &mask, 0.)?;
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
            self.backdrop(compositor, frame, params, &area, target)?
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
        let pipeline = compositor.pass("composite")?;
        self.draw_quad(
            compositor,
            frame,
            target,
            Draw {
                pipeline,
                quad: quad(&params.transform, drawn, target_rect(target)),
                uniforms: [bytemuck::bytes_of(&uniforms), &[]],
                textures: [
                    Some(&content.texture),
                    mask.as_ref().map(|tile| &*tile.texture),
                    backdrop.as_ref().map(|tile| &*tile.texture),
                ],
                scissor: Some(layer.clip),
                clear: false,
            },
        )?;
        for tile in [Some(content), mask, backdrop].into_iter().flatten() {
            compositor.recycle(tile);
        }
        Ok(())
    }

    /// What is behind `area` of the target, through the layer's backdrop filters.
    fn backdrop(
        &mut self,
        compositor: &mut Compositor,
        frame: &mut Frame,
        params: &LayerParams,
        area: &Extent,
        target: &Tile,
    ) -> Result<Option<Tile>> {
        let [x, y, w, h] = target.rect;
        let area = intersect(area, &[x, y, x + w, y + h]);
        if is_empty(&area) {
            return Ok(None);
        }
        let rect = whole_pixels(&area);
        let mut tile = compositor.texture(&self.device, rect)?;
        let encoder = frame
            .command_buffer
            .blitCommandEncoder()
            .context("creating a backdrop copy encoder")?;
        // SAFETY: `rect` was intersected with the target and rounded to whole pixels, and the
        // tile was allocated to hold it.
        unsafe {
            encoder.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toTexture_destinationSlice_destinationLevel_destinationOrigin(
                &target.texture,
                0,
                0,
                MTLOrigin {
                    x: (rect[0] - x) as usize,
                    y: (rect[1] - y) as usize,
                    z: 0,
                },
                MTLSize {
                    width: rect[2] as usize,
                    height: rect[3] as usize,
                    depth: 1,
                },
                &tile.texture,
                0,
                0,
                MTLOrigin { x: 0, y: 0, z: 0 },
            );
        }
        encoder.endEncoding();
        for filter in &params.backdrop {
            tile = self.filter(compositor, frame, tile, filter, true)?;
        }
        Ok(Some(tile))
    }

    fn filter(
        &mut self,
        compositor: &mut Compositor,
        frame: &mut Frame,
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
                compositor,
                frame,
                "color_matrix",
                &uniforms,
                &source,
                None,
                source.rect,
            )?;
            compositor.recycle(source);
            return Ok(out);
        }
        match *filter {
            Filter::DropShadow { x, y, blur, color } => {
                let blurred = self.blur(compositor, frame, &source, blur, mirror)?;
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
                    compositor,
                    frame,
                    "drop_shadow",
                    &uniforms,
                    &source,
                    Some(mask),
                    source.rect,
                )?;
                for tile in [Some(source), blurred].into_iter().flatten() {
                    compositor.recycle(tile);
                }
                Ok(out)
            }
            Filter::Blur(sigma) => match self.blur(compositor, frame, &source, sigma, mirror)? {
                Some(blurred) => {
                    compositor.recycle(source);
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
        compositor: &mut Compositor,
        frame: &mut Frame,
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
                ..Default::default()
            };
            let next = self.pass(
                compositor, frame, "resample", &uniforms, &current, None, half,
            )?;
            if levels > 0 {
                compositor.recycle(current);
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
            let next = self.pass(
                compositor,
                frame,
                "blur",
                &uniforms,
                &current,
                None,
                current.rect,
            )?;
            if index > 0 || levels > 0 {
                compositor.recycle(current);
            }
            current = next;
        }
        if levels > 0 {
            let uniforms = PassUniforms {
                source: current.placement(),
                extra: [0.5f32.powi(levels), 0., 0., 0.],
                ..Default::default()
            };
            let next = self.pass(
                compositor,
                frame,
                "resample",
                &uniforms,
                &current,
                None,
                source.rect,
            )?;
            compositor.recycle(current);
            current = next;
        }
        Ok(Some(current))
    }

    /// Runs a pass over a whole new tile of the size of `rect`.
    #[expect(clippy::too_many_arguments)]
    fn pass(
        &mut self,
        compositor: &mut Compositor,
        frame: &mut Frame,
        fragment: &'static str,
        uniforms: &PassUniforms,
        source: &Tile,
        mask: Option<&Tile>,
        rect: [f32; 4],
    ) -> Result<Tile> {
        let out = compositor.texture(&self.device, rect)?;
        let pipeline = compositor.pass(fragment)?;
        self.draw_quad(
            compositor,
            frame,
            &out,
            Draw {
                pipeline,
                quad: quad(&Transform::IDENTITY, rect, target_rect(&out)),
                uniforms: [bytemuck::bytes_of(uniforms), &[]],
                textures: [Some(&source.texture), mask.map(|tile| &*tile.texture), None],
                scissor: None,
                clear: true,
            },
        )?;
        Ok(out)
    }

    /// Draws a snapshot of the window where it was taken.
    fn draw_picture(
        &mut self,
        compositor: &mut Compositor,
        frame: &mut Frame,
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
        let pipeline = compositor.pass("composite")?;
        self.draw_quad(
            compositor,
            frame,
            target,
            Draw {
                pipeline,
                quad: quad(&Transform::IDENTITY, rect, target_rect(target)),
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
        compositor: &mut Compositor,
        frame: &mut Frame,
        params: &ShaderParams,
        source: Option<&Tile>,
        scissor: Option<Extent>,
        target: &Tile,
    ) -> Result<bool> {
        let Some(pipeline) = compositor
            .custom_shader(&params.source, source.is_some())
            .and_then(|shader| shader.pipeline.clone())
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
            compositor,
            frame,
            target,
            Draw {
                pipeline: &pipeline,
                quad: quad(&Transform::IDENTITY, rect, target_rect(target)),
                uniforms: [bytemuck::bytes_of(&uniforms), bytemuck::bytes_of(&values)],
                textures: [source.map(|tile| &*tile.texture), None, None],
                scissor,
                clear: source.is_some(),
            },
        )?;
        Ok(true)
    }

    fn draw_quad(
        &self,
        compositor: &Compositor,
        frame: &mut Frame,
        target: &Tile,
        draw: Draw,
    ) -> Result<()> {
        let size = [target.texture.width(), target.texture.height()];
        let scissor = match draw.scissor {
            None => MTLScissorRect {
                x: 0,
                y: 0,
                width: size[0],
                height: size[1],
            },
            Some(clip) => {
                let [x, y] = [target.rect[0], target.rect[1]];
                let clip = [clip[0] - x, clip[1] - y, clip[2] - x, clip[3] - y];
                let clip = intersect(&clip, &[0., 0., size[0] as f32, size[1] as f32]);
                let clip = clip.map(f32::round);
                if is_empty(&clip) {
                    return Ok(());
                }
                MTLScissorRect {
                    x: clip[0] as usize,
                    y: clip[1] as usize,
                    width: (clip[2] - clip[0]) as usize,
                    height: (clip[3] - clip[1]) as usize,
                }
            }
        };
        let encoder = color_pass(frame, &target.texture, draw.clear.then_some(0.))?;
        encoder.setRenderPipelineState(draw.pipeline);
        encoder.setScissorRect(scissor);
        // SAFETY: The buffers are copied, hold the structs the shaders declare for their slots and
        // stay below Metal's 4 KB limit. Texture and sampler slots match `wgsl`.
        unsafe {
            let quad = bytemuck::bytes_of(&draw.quad);
            for (slot, bytes) in [
                (wgsl::QUAD_BUFFER, quad),
                (wgsl::PASS_BUFFER, draw.uniforms[0]),
                (wgsl::UNIFORMS_BUFFER, draw.uniforms[1]),
            ] {
                if !bytes.is_empty() {
                    let pointer = NonNull::from(bytes).cast();
                    encoder.setFragmentBytes_length_atIndex(pointer, bytes.len(), slot);
                    if slot == wgsl::QUAD_BUFFER {
                        encoder.setVertexBytes_length_atIndex(pointer, bytes.len(), slot);
                    }
                }
            }
            let source = draw.textures[0];
            for (slot, texture) in [
                (wgsl::SOURCE_TEXTURE, draw.textures[0]),
                (wgsl::MASK_TEXTURE, draw.textures[1].or(source)),
                (wgsl::BACKDROP_TEXTURE, draw.textures[2].or(source)),
            ] {
                encoder.setFragmentTexture_atIndex(texture, slot);
            }
            encoder
                .setFragmentSamplerState_atIndex(Some(&compositor.sampler), wgsl::LINEAR_SAMPLER);
            encoder.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::TriangleStrip, 0, 4);
        }
        encoder.endEncoding();
        Ok(())
    }
}

/// The part of the scene the whole texture covers, which can be more than the tile uses.
fn target_rect(target: &Tile) -> [f32; 4] {
    target.placement()
}

fn clear_texture(
    frame: &mut Frame,
    texture: &ProtocolObject<dyn MTLTexture>,
    alpha: f64,
) -> Result<()> {
    color_pass(frame, texture, Some(alpha))?.endEncoding();
    Ok(())
}

fn color_pass(
    frame: &mut Frame,
    texture: &ProtocolObject<dyn MTLTexture>,
    clear_alpha: Option<f64>,
) -> Result<Retained<ProtocolObject<dyn objc2_metal::MTLRenderCommandEncoder>>> {
    let descriptor = MTLRenderPassDescriptor::new();
    // SAFETY: Index zero is within the render pass's color attachment array.
    let color = unsafe { descriptor.colorAttachments().objectAtIndexedSubscript(0) };
    color.setTexture(Some(texture));
    color.setStoreAction(MTLStoreAction::Store);
    match clear_alpha {
        Some(alpha) => {
            color.setLoadAction(MTLLoadAction::Clear);
            color.setClearColor(MTLClearColor {
                red: 0.,
                green: 0.,
                blue: 0.,
                alpha,
            });
        }
        None => color.setLoadAction(MTLLoadAction::Load),
    }
    frame
        .command_buffer
        .renderCommandEncoderWithDescriptor(&descriptor)
        .context("creating an effect pass encoder")
}

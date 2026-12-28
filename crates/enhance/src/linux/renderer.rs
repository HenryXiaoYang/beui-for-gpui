// Derived from gpui_renderer_wgpu 0.3.0 (src/wgpu_renderer.rs), Copyright Zed Industries, Inc.,
// licensed under Apache-2.0. Changed to draw scenes into layers: a scene can be drawn into any
// texture at an offset, and frames with effect markers go through the compositor.

use super::{
    atlas::Atlas,
    canvas::{Compiler, Pipeline, attachment},
    device::{Device, Texture},
    pipelines::{Arena, Globals, Written, bind},
    window::{LastFrame, Layer, Surface, device_size, window_id},
};
use crate::{
    compositor::{Compositor, Draw},
    shift,
};
use anyhow::{Context as _, Result};
use gpui::{
    AtlasTextureId, DevicePixels, PaintedPath, Pixels, PlatformAtlas, PlatformWindow,
    PrimitiveBatch, Scene, Size, quad_depth, quad_depth_scale,
};
use gpui_renderer_wgpu::{WgpuAtlas, wgpu};
use std::{
    collections::HashMap,
    ops::Range,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

pub(crate) struct Renderer {
    pub(super) gpu: Arc<Device>,
    pub(super) compiler: Compiler,
    /// `None` for a headless renderer, and while the graphics device is lost.
    surface: Option<(Surface, Pipeline)>,
    /// What the surface is on, so it goes after that.
    layer: Option<Layer>,
    /// The graphics card that GPUI draws with.
    card: Option<String>,
    atlas: Arc<Atlas>,
    /// `None` only while it draws.
    compositor: Option<Compositor>,
    arena: Arena,
    /// Records the frame while it is drawn.
    encoder: Option<wgpu::CommandEncoder>,
    last_frame: Rc<LastFrame>,
    /// Since when the graphics device is lost, or since the last try to replace it.
    lost: Option<Instant>,
    errors_seen: u64,
}

/// The driver needs a moment, as GPUI found.
const RECOVER_AFTER: Duration = Duration::from_millis(350);

impl Renderer {
    /// Draws in front of what GPUI's own renderer shows in the window.
    pub fn for_window(window: &dyn PlatformWindow) -> Result<Self> {
        let layer = Layer::new(window)?;
        let size = device_size(window.content_size(), window.scale_factor());
        let card = window.gpu_specs().map(|specs| specs.device_name);
        let (gpu, surface) = Device::for_window(&layer, size, card.as_deref(), false)?;
        Ok(Self {
            layer: Some(layer),
            card,
            ..Self::new(gpu, Some(surface), Some(window_id(window)?))?
        })
    }

    fn new(gpu: Arc<Device>, surface: Option<Surface>, window: Option<usize>) -> Result<Self> {
        let compiler = Compiler::new(&gpu)?;
        let atlas = WgpuAtlas::new(gpu.device.clone(), gpu.queue.clone(), gpu.picture_format);
        Ok(Self {
            surface: surface.map(|surface| {
                let pipeline = compiler.to_surface(surface.format());
                (surface, pipeline)
            }),
            layer: None,
            card: None,
            last_frame: LastFrame::new(window),
            atlas: Arc::new(Atlas(atlas)),
            compositor: Some(Compositor::new(compiler.clone())),
            compiler,
            arena: Arena::new(&gpu.device),
            encoder: None,
            lost: None,
            errors_seen: 0,
            gpu,
        })
    }

    pub fn sprite_atlas(&self) -> Arc<dyn PlatformAtlas> {
        self.atlas.clone()
    }

    /// Whether what it draws only shows with the next frame of GPUI's own renderer.
    pub fn waits_for_window(&self) -> bool {
        matches!(self.layer, Some(Layer::Wayland { .. }))
    }

    /// Tells whether the last frame has to be shown again, although nothing changed.
    pub fn uncovered(&self) -> impl Fn() -> bool + use<> {
        let uncovered = self.layer.as_ref().map(Layer::uncovered);
        move || uncovered.as_ref().is_some_and(|uncovered| uncovered())
    }

    /// Lets go of the window, before that closes.
    pub fn close(&mut self) {
        self.surface = None;
        self.layer = None;
    }

    /// Shows `scene` in the window. Returns `true` if GPUI has to paint everything again: when the
    /// frame couldn't be shown, or the graphics device was lost with the pictures that the scene
    /// names.
    pub fn draw(&mut self, scene: &Scene, size: Size<Pixels>, scale: f32, opaque: bool) -> bool {
        if self.lost.is_none() && !self.gpu.is_lost() {
            let result = self.present(scene, size, scale, opaque);
            if self.gpu.is_lost() {
                return true;
            }
            if let Some(error) = self.gpu.error(&mut self.errors_seen) {
                log::error!("failed to render: {error}");
            }
            return match result {
                Ok(shown) => !shown,
                Err(error) => {
                    log::error!("failed to render: {error:#}");
                    false
                }
            };
        }
        let since = *self.lost.get_or_insert_with(Instant::now);
        if since.elapsed() >= RECOVER_AFTER
            && let Err(error) = self.recover(device_size(size, scale))
        {
            log::error!("the graphics device is lost: {error:#}");
            self.lost = Some(Instant::now());
        }
        true
    }

    /// Returns `false` if the window can't show the frame now.
    fn present(
        &mut self,
        scene: &Scene,
        size: Size<Pixels>,
        scale: f32,
        opaque: bool,
    ) -> Result<bool> {
        self.render(scene, device_size(size, scale), opaque)?;
        let frame = self.last_frame.texture().context("nothing was drawn")?;
        let (surface, pipeline) = self.surface.as_mut().context("the renderer is headless")?;
        let layer = self.layer.as_ref().context("the renderer is headless")?;
        surface.resize(layer, &self.gpu.device, frame.size, size, opaque)?;
        let pipeline = &pipeline.clone();
        let Some(shown) = surface.next(&self.gpu.device)? else {
            return Ok(false);
        };
        let view = shown.texture.create_view(&Default::default());
        let [width, height] = frame.size.map(|side| side as f32);
        // The `Quad` and the parts of the `Pass` that copying reads.
        let area = [0., 0., width, height];
        let quad = [
            [1., 0., 0., 0.],
            [0., 1., 0., 0.],
            [0., 0., 0., 1.],
            area,
            area,
        ];
        let mut pass = [[0_f32; 4]; 14];
        pass[0] = area;
        pass[6][0] = 1.;
        self.encoder = Some(self.gpu.device.create_command_encoder(&Default::default()));
        let draw = Draw {
            pipeline,
            uniforms: [bytemuck::bytes_of(&quad), bytemuck::bytes_of(&pass), &[]],
            textures: [Some(&frame), None, None],
            scissor: [0, 0, frame.size[0], frame.size[1]],
            clear: true,
        };
        self.draw_to(&view, draw, Some(0.))?;
        self.submit()?;
        self.gpu.queue.present(shown);
        Ok(true)
    }

    fn recover(&mut self, size: Size<DevicePixels>) -> Result<()> {
        // A window has room for one surface like this.
        self.surface = None;
        self.last_frame.clear();
        let layer = self.layer.as_ref().context("the renderer is headless")?;
        let (gpu, surface) = Device::for_window(layer, size, self.card.as_deref(), true)?;
        if let Some(context) = &gpu.context {
            self.atlas.handle_device_lost(context);
        }
        self.compiler = Compiler::new(&gpu)?;
        self.compositor = Some(Compositor::new(self.compiler.clone()));
        self.arena = Arena::new(&gpu.device);
        let pipeline = self.compiler.to_surface(surface.format());
        self.surface = Some((surface, pipeline));
        self.errors_seen = 0;
        self.gpu = gpu;
        self.lost = None;
        Ok(())
    }

    pub(super) fn encoder(&mut self) -> Result<&mut wgpu::CommandEncoder> {
        self.encoder.as_mut().context("drawing outside of a frame")
    }

    fn submit(&mut self) -> Result<()> {
        let encoder = self
            .encoder
            .take()
            .context("the frame was already sent off")?;
        self.gpu.queue.submit([encoder.finish()]);
        Ok(())
    }

    pub(super) fn write(&mut self, bytes: &[u8]) -> Written {
        self.arena.write(&self.gpu.device, &self.gpu.queue, bytes)
    }

    /// Draws `scene` into the texture of the last frame.
    fn render(&mut self, scene: &Scene, size: Size<DevicePixels>, opaque: bool) -> Result<()> {
        let sides = [size.width.0, size.height.0].map(|side| side.max(1) as usize);
        let texture = match self.last_frame.texture() {
            Some(texture) if texture.size == sides => texture,
            _ => self.gpu.texture(sides)?,
        };
        let alpha = if opaque { 1. } else { 0. };
        self.atlas.before_frame();
        self.arena.start_frame();
        self.encoder = Some(self.gpu.device.create_command_encoder(&Default::default()));
        match crate::scene_tree::split(scene) {
            None => self.draw_scene(scene, &texture, [0.; 2], Some(alpha))?,
            Some(items) => {
                let mut compositor = self.compositor.take().context("drawing within a frame")?;
                let result = compositor.draw(self, &items, &texture, size, alpha);
                self.compositor = Some(compositor);
                result?;
            }
        }
        self.submit()?;
        if self.atlas.take_dropped_textures() {
            self.atlas.schedule_reclaim_poll();
        }
        self.last_frame.set(self.gpu.clone(), texture);
        Ok(())
    }

    pub(super) fn draw_scene(
        &mut self,
        scene: &Scene,
        texture: &Texture,
        origin: [f32; 2],
        clear_alpha: Option<f32>,
    ) -> Result<()> {
        let gpu = self.gpu.clone();
        let (device, pipelines) = (&*gpu.device, &gpu.pipelines);
        let depth_scale = quad_depth_scale(scene.quads.len());
        let [width, height] = texture.size.map(|side| side as f32);
        let globals = Globals {
            viewport_size: [width, height],
            path_paint_base: 0,
            path_curve_base: 0,
            depth_scale,
            quad_count: scene.quads.len() as u32,
            premultiplied_alpha: 1,
            _pad: 0,
        };
        let globals = self.write(bytemuck::bytes_of(&globals));
        let text = self.write(bytemuck::bytes_of(&pipelines.text));
        let globals = bind(
            device,
            &pipelines.globals,
            &[(0, globals.binding()), (1, text.binding())],
        );

        let quads = scene.quads.iter().map(|it| shift::quad(it, origin));
        let quads = self.instances(quads);
        let shadows = scene.shadows.iter().map(|it| shift::shadow(it, origin));
        let shadows = self.instances(shadows);
        let underlines = scene.underlines.iter();
        let underlines = self.instances(underlines.map(|it| shift::underline(it, origin)));
        let sprites = scene.monochrome_sprites.iter();
        let letters = self.instances(sprites.map(|it| shift::monochrome_sprite(it, origin)));
        let sprites = scene.polychrome_sprites.iter();
        let pictures = self.instances(sprites.map(|it| shift::polychrome_sprite(it, origin)));
        let paths = (!scene.paths.is_empty()).then(|| {
            let paths = shift::paths(scene, origin);
            let [tiles, curves, paints] = [
                bytes_of(&paths.tiles),
                bytes_of(&paths.curves),
                bytes_of(&paths.paints),
            ]
            .map(|bytes| self.write(bytes));
            let resources = [
                (0, tiles.binding()),
                (1, curves.binding()),
                (2, paints.binding()),
            ];
            bind(device, &pipelines.path_instances, &resources)
        });

        let mut atlas = HashMap::new();
        for batch in scene.batches() {
            if let PrimitiveBatch::MonochromeSprites { texture_id, .. }
            | PrimitiveBatch::PolychromeSprites { texture_id, .. } = batch
            {
                atlas
                    .entry(texture_id)
                    .or_insert_with(|| self.atlas_texture(texture_id));
            }
        }

        let mut pass = self
            .encoder()?
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[attachment(&texture.view, clear_alpha)],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: texture.depth(),
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(0.),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
        pass.set_bind_group(0, &globals, &[]);
        let draw = |pass: &mut wgpu::RenderPass,
                    pipeline: &wgpu::RenderPipeline,
                    instances: &Option<wgpu::BindGroup>,
                    range: Range<usize>| {
            if let Some(instances) = instances {
                pass.set_pipeline(pipeline);
                pass.set_bind_group(1, instances, &[]);
                pass.draw(0..4, range.start as u32..range.end as u32);
            }
        };
        draw(
            &mut pass,
            &pipelines.opaque_quads,
            &quads,
            0..scene.quads.len(),
        );
        let (mut quads_drawn, mut tiles_drawn) = (0, 0);
        for batch in scene.batches() {
            // Quads have a depth each, everything else that of the quads around it.
            let [near, far] = if matches!(batch, PrimitiveBatch::Quads(_)) {
                [0., 1.]
            } else {
                [quad_depth(quads_drawn, depth_scale); 2]
            };
            pass.set_viewport(0., 0., width, height, near, far);
            match batch {
                PrimitiveBatch::Shadows(range) => {
                    draw(&mut pass, &pipelines.shadows, &shadows, range);
                }
                PrimitiveBatch::Quads(range) => {
                    quads_drawn += range.len() as u32;
                    draw(&mut pass, &pipelines.quads, &quads, range);
                }
                PrimitiveBatch::Paths(range) => {
                    let paths_drawn = scene.paths[range].iter();
                    let tiles = paths_drawn.map(PaintedPath::tile_count).sum::<usize>();
                    let range = tiles_drawn..tiles_drawn + tiles;
                    draw(&mut pass, &pipelines.path_tiles, &paths, range);
                    tiles_drawn += tiles;
                }
                PrimitiveBatch::Underlines(range) => {
                    draw(&mut pass, &pipelines.underlines, &underlines, range);
                }
                PrimitiveBatch::MonochromeSprites { texture_id, range } => {
                    if let Some(Some(picture)) = atlas.get(&texture_id) {
                        pass.set_bind_group(2, picture, &[]);
                        draw(&mut pass, &pipelines.monochrome_sprites, &letters, range);
                    }
                }
                PrimitiveBatch::PolychromeSprites { texture_id, range } => {
                    if let Some(Some(picture)) = atlas.get(&texture_id) {
                        pass.set_bind_group(2, picture, &[]);
                        draw(&mut pass, &pipelines.polychrome_sprites, &pictures, range);
                    }
                }
                // GPUI makes surfaces and native views only on macOS, and subpixel sprites only
                // for windows that support them.
                PrimitiveBatch::Surfaces(_)
                | PrimitiveBatch::NativeViews(_)
                | PrimitiveBatch::SubpixelSprites { .. } => {}
            }
        }
        Ok(())
    }

    /// `None` without any, which can't be bound.
    fn instances<T>(&mut self, values: impl Iterator<Item = T>) -> Option<wgpu::BindGroup> {
        let values: Vec<T> = values.collect();
        if values.is_empty() {
            return None;
        }
        let written = self.write(bytes_of(&values));
        let layout = &self.gpu.pipelines.instances;
        Some(bind(&self.gpu.device, layout, &[(0, written.binding())]))
    }

    /// `None` when the texture is gone, which a scene that was painted before can still name.
    fn atlas_texture(&self, id: AtlasTextureId) -> Option<wgpu::BindGroup> {
        let texture = self.atlas.get_texture_info(id)?;
        let pipelines = &self.gpu.pipelines;
        let resources = [
            (0, wgpu::BindingResource::TextureView(&texture.view)),
            (1, wgpu::BindingResource::Sampler(&pipelines.sampler)),
        ];
        Some(bind(&self.gpu.device, &pipelines.picture, &resources))
    }

    /// What the window would show, without showing it.
    #[cfg(feature = "test-support")]
    pub fn render_to_image(
        &mut self,
        scene: &Scene,
        size: Size<DevicePixels>,
        opaque: bool,
    ) -> Result<image::RgbaImage> {
        self.render(scene, size, opaque)?;
        self.read_back()
    }

    #[cfg(feature = "test-support")]
    fn read_back(&self) -> Result<image::RgbaImage> {
        let frame = self.last_frame.texture().context("nothing was drawn")?;
        let [width, height] = frame.size;
        let row = (width * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT as usize);
        let device = &self.gpu.device;
        let copy = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (row * height) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            frame.texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &copy,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row as u32),
                    rows_per_image: None,
                },
            },
            super::device::extent(frame.size),
        );
        self.gpu.queue.submit([encoder.finish()]);
        let (sender, receiver) = std::sync::mpsc::channel();
        copy.slice(..)
            .map_async(wgpu::MapMode::Read, move |result| {
                sender.send(result).ok();
            });
        device.poll(wgpu::PollType::wait_indefinitely())?;
        receiver.recv()??;
        let mapped = copy.slice(..).get_mapped_range()?;
        let pixels = mapped
            .chunks(row)
            .flat_map(|row| &row[..width * 4])
            .copied();
        image::RgbaImage::from_raw(width as u32, height as u32, pixels.collect())
            .context("the picture has the wrong size")
    }
}

/// The bytes of values for a shader, which have no padding of Rust's own.
fn bytes_of<T>(values: &[T]) -> &[u8] {
    // SAFETY: GPUI's primitives consist of numbers and name their padding.
    unsafe { std::slice::from_raw_parts(values.as_ptr().cast(), size_of_val(values)) }
}

#[cfg(feature = "test-support")]
pub(crate) struct HeadlessRenderer(Renderer);

#[cfg(feature = "test-support")]
impl HeadlessRenderer {
    pub fn new() -> Result<Self> {
        Renderer::new(Device::headless()?, None, None).map(Self)
    }
}

#[cfg(feature = "test-support")]
impl gpui::PlatformHeadlessRenderer for HeadlessRenderer {
    fn render_scene_to_image(
        &mut self,
        scene: &Scene,
        size: Size<DevicePixels>,
    ) -> Result<image::RgbaImage> {
        self.0.render_to_image(scene, size, true)
    }

    fn render_scene(&mut self, scene: &Scene, size: Size<DevicePixels>) -> Result<()> {
        self.0.render(scene, size, true)
    }

    fn sprite_atlas(&self) -> Arc<dyn PlatformAtlas> {
        self.0.sprite_atlas()
    }
}

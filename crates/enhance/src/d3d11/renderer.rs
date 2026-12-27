// Derived from gpui_renderer_d3d11 0.3.0 (src/directx_renderer.rs), Copyright Zed Industries, Inc.,
// licensed under Apache-2.0. Changed to draw scenes into layers: a scene can be drawn into any
// texture at an offset, and frames with effect markers go through the compositor.

use super::{
    atlas::DirectXAtlas,
    canvas::Compiler,
    device::{Device, Texture},
    pipelines::{Globals, bytes_of, write_buffer},
    window::{LastFrame, Surface},
};
use crate::{compositor::Compositor, shift};
use anyhow::{Context as _, Result};
use gpui::{
    AtlasTextureId, DevicePixels, PaintedPath, PlatformAtlas, PrimitiveBatch, Scene, Size,
    quad_depth, quad_depth_scale,
};
use std::{
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};
use windows::Win32::{Foundation::HWND, Graphics::Direct3D11::*};

pub(crate) struct Renderer {
    pub(super) gpu: Rc<Device>,
    /// `None` for a headless renderer, and while the graphics device is lost.
    surface: Option<Surface>,
    window: Option<HWND>,
    atlas: Arc<DirectXAtlas>,
    /// `None` only while it draws.
    compositor: Option<Compositor>,
    last_frame: Rc<LastFrame>,
    /// Since when the graphics device is lost, or since the last try to replace it.
    lost: Option<Instant>,
}

/// A device made sooner after the loss can leave windows blank.
const RECOVER_AFTER: Duration = Duration::from_millis(350);

impl Renderer {
    /// Draws over what GPUI's own renderer shows in the window.
    pub fn for_window(window: HWND) -> Result<Self> {
        Self::new(Some(window))
    }

    fn new(window: Option<HWND>) -> Result<Self> {
        let gpu = Device::shared()?;
        let atlas = Arc::new(DirectXAtlas::new(&gpu.device, &gpu.context));
        Ok(Self {
            surface: window
                .map(|window| Surface::new(&gpu.device, window))
                .transpose()?,
            window,
            atlas,
            compositor: Some(Compositor::new(Compiler::new(&gpu.device)?)),
            last_frame: LastFrame::new(window),
            lost: None,
            gpu,
        })
    }

    pub fn sprite_atlas(&self) -> Arc<dyn PlatformAtlas> {
        self.atlas.clone()
    }

    /// Shows `scene` in the window. Returns `true` if the graphics device was lost: then the scene
    /// names pictures that are gone, and GPUI has to paint everything again.
    pub fn draw(&mut self, scene: &Scene, opaque: bool) -> bool {
        if self.lost.is_none() && !self.gpu.is_lost() {
            if let Err(error) = self.present(scene, opaque)
                && !self.gpu.is_lost()
            {
                log::error!("failed to render: {error:#}");
            }
            return self.gpu.is_lost();
        }
        let since = *self.lost.get_or_insert_with(Instant::now);
        if since.elapsed() >= RECOVER_AFTER
            && let Err(error) = self.recover()
        {
            log::error!("the graphics device is lost: {error:#}");
            self.lost = Some(Instant::now());
        }
        true
    }

    fn present(&mut self, scene: &Scene, opaque: bool) -> Result<()> {
        let surface = self.surface.as_ref().context("the renderer is headless")?;
        let Some(size) = surface.client_size()? else {
            return Ok(());
        };
        self.render(scene, size, opaque)?;
        let frame = self.last_frame.texture().context("nothing was drawn")?;
        let surface = self.surface.as_mut().context("the renderer is headless")?;
        surface.present(&self.gpu, &frame)
    }

    fn recover(&mut self) -> Result<()> {
        // A window has room for one surface like this.
        self.surface = None;
        self.last_frame.clear();
        self.gpu = Device::shared()?;
        self.atlas
            .handle_device_lost(&self.gpu.device, &self.gpu.context);
        self.compositor = Some(Compositor::new(Compiler::new(&self.gpu.device)?));
        if let Some(window) = self.window {
            self.surface = Some(Surface::new(&self.gpu.device, window)?);
        }
        self.lost = None;
        Ok(())
    }

    /// Draws `scene` into the texture of the last frame.
    fn render(&mut self, scene: &Scene, size: Size<DevicePixels>, opaque: bool) -> Result<()> {
        let sides = [size.width.0, size.height.0].map(|side| side.max(1) as usize);
        let texture = match self.last_frame.texture() {
            Some(texture) if texture.size == sides => texture,
            _ => self.gpu.texture(sides)?,
        };
        let alpha = if opaque { 1. } else { 0. };
        match crate::scene_tree::split(scene) {
            None => self.draw_scene(scene, &texture, [0.; 2], Some(alpha))?,
            Some(items) => {
                let mut compositor = self.compositor.take().context("drawing within a frame")?;
                let result = compositor.draw(self, &items, &texture, size, alpha);
                self.compositor = Some(compositor);
                result?;
            }
        }
        self.last_frame.set(self.gpu.clone(), texture);
        Ok(())
    }

    pub(super) fn draw_scene(
        &self,
        scene: &Scene,
        texture: &Texture,
        origin: [f32; 2],
        clear_alpha: Option<f32>,
    ) -> Result<()> {
        let gpu = self.gpu.clone();
        let context = &gpu.context;
        let depth = texture.depth(&gpu.device)?;
        let pipelines = &mut *gpu.pipelines.borrow_mut();
        let depth_scale = quad_depth_scale(scene.quads.len());
        let [width, height] = texture.size.map(|side| side as f32);
        let globals = Globals {
            gamma_ratios: pipelines.text.gamma_ratios,
            viewport_size: [width, height],
            grayscale_enhanced_contrast: pipelines.text.contrast,
            subpixel_enhanced_contrast: 0.,
            is_bgr: 0,
            depth_scale,
            _pad: [0; 2],
        };
        write_buffer(context, &pipelines.globals, bytes_of(&globals))?;
        let viewport = |[near, far]: [f32; 2]| {
            let viewport = D3D11_VIEWPORT {
                TopLeftX: 0.,
                TopLeftY: 0.,
                Width: width,
                Height: height,
                MinDepth: near,
                MaxDepth: far,
            };
            // SAFETY: Sets plain values.
            unsafe { context.RSSetViewports(Some(&[viewport])) };
        };
        let buffers = [
            Some(pipelines.globals.clone()),
            Some(pipelines.batch.clone()),
        ];
        // SAFETY: Sets live objects of the context's device to the slots that GPUI's shaders name.
        unsafe {
            if let Some(alpha) = clear_alpha {
                context.ClearRenderTargetView(&texture.target, &[0., 0., 0., alpha]);
            }
            context.ClearDepthStencilView(depth, D3D11_CLEAR_DEPTH.0, 0., 0);
            context.OMSetRenderTargets(Some(&[Some(texture.target.clone())]), depth);
            context.RSSetState(&pipelines.rasterizer);
            context.VSSetConstantBuffers(0, Some(&buffers));
            context.PSSetConstantBuffers(0, Some(&buffers));
            context.PSSetSamplers(0, Some(std::slice::from_ref(&pipelines.sampler)));
        }

        let device = &gpu.device;
        let quads = scene.quads.iter().map(|it| shift::quad(it, origin));
        pipelines.quads.instances.write(device, context, quads)?;
        let shadows = scene.shadows.iter().map(|it| shift::shadow(it, origin));
        pipelines
            .shadows
            .instances
            .write(device, context, shadows)?;
        let underlines = scene
            .underlines
            .iter()
            .map(|it| shift::underline(it, origin));
        let buffer = &mut pipelines.underlines.instances;
        buffer.write(device, context, underlines)?;
        let sprites = scene.monochrome_sprites.iter();
        let buffer = &mut pipelines.monochrome_sprites.instances;
        let shifted = sprites.map(|it| shift::monochrome_sprite(it, origin));
        buffer.write(device, context, shifted)?;
        let sprites = scene.polychrome_sprites.iter();
        let buffer = &mut pipelines.polychrome_sprites.instances;
        let shifted = sprites.map(|it| shift::polychrome_sprite(it, origin));
        buffer.write(device, context, shifted)?;
        if !scene.paths.is_empty() {
            let paths = shift::paths(scene, origin);
            let buffer = &mut pipelines.path_tiles.instances;
            buffer.write(device, context, paths.tiles.into_iter())?;
            let curves = paths.curves.into_iter();
            pipelines.path_curves.write(device, context, curves)?;
            let paints = paths.paints.into_iter();
            pipelines.path_paints.write(device, context, paints)?;
            let views = [
                pipelines.path_curves.view.clone(),
                pipelines.path_paints.view.clone(),
            ];
            // SAFETY: As above.
            unsafe {
                context.VSSetShaderResources(2, Some(&views));
                context.PSSetShaderResources(2, Some(&views));
            }
        }

        let pipelines = &*pipelines;
        let batch_buffer = &pipelines.batch;
        if !scene.quads.is_empty() {
            viewport([0., 1.]);
            // SAFETY: As above.
            unsafe {
                context.OMSetBlendState(&pipelines.blending.off, None, u32::MAX);
                context.OMSetDepthStencilState(&pipelines.depth_write, 0);
            }
            // The shader counts back from the last quad, so that what is in front comes first and
            // hides the rest.
            pipelines.quads.draw_with(
                &pipelines.opaque_quads,
                context,
                batch_buffer,
                scene.quads.len() - 1,
                scene.quads.len(),
            )?;
        }
        // SAFETY: As above.
        unsafe {
            context.OMSetBlendState(&pipelines.blending.straight, None, u32::MAX);
            context.OMSetDepthStencilState(&pipelines.depth_test, 0);
        }
        let (mut quads_drawn, mut tiles_drawn) = (0, 0);
        for batch in scene.batches() {
            // Quads have a depth each, everything else that of the quads around it.
            viewport(if matches!(batch, PrimitiveBatch::Quads(_)) {
                [0., 1.]
            } else {
                [quad_depth(quads_drawn, depth_scale); 2]
            });
            match batch {
                PrimitiveBatch::Shadows(range) => {
                    let pipeline = &pipelines.shadows;
                    pipeline.draw(context, batch_buffer, range.start, range.len())?;
                }
                PrimitiveBatch::Quads(range) => {
                    quads_drawn += range.len() as u32;
                    let pipeline = &pipelines.quads;
                    pipeline.draw(context, batch_buffer, range.start, range.len())?;
                }
                PrimitiveBatch::Paths(range) => {
                    let paths = scene.paths[range].iter();
                    let tiles = paths.map(PaintedPath::tile_count).sum::<usize>();
                    let pipeline = &pipelines.path_tiles;
                    pipeline.draw(context, batch_buffer, tiles_drawn, tiles)?;
                    tiles_drawn += tiles;
                }
                PrimitiveBatch::Underlines(range) => {
                    let pipeline = &pipelines.underlines;
                    pipeline.draw(context, batch_buffer, range.start, range.len())?;
                }
                PrimitiveBatch::MonochromeSprites { texture_id, range } => {
                    if self.show_atlas(texture_id) {
                        let pipeline = &pipelines.monochrome_sprites;
                        pipeline.draw(context, batch_buffer, range.start, range.len())?;
                    }
                }
                PrimitiveBatch::PolychromeSprites { texture_id, range } => {
                    if self.show_atlas(texture_id) {
                        let pipeline = &pipelines.polychrome_sprites;
                        pipeline.draw(context, batch_buffer, range.start, range.len())?;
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

    /// Lets the next sprites read a texture of the atlas. `false` when it is gone, which a scene
    /// that was painted before can still name.
    fn show_atlas(&self, texture: AtlasTextureId) -> bool {
        let Some(view) = self.atlas.get_texture_view(texture) else {
            return false;
        };
        // SAFETY: Sets a live texture of the context's device.
        unsafe {
            self.gpu.context.VSSetShaderResources(0, Some(&view));
            self.gpu.context.PSSetShaderResources(0, Some(&view));
        }
        true
    }

    /// What the window would show, without showing it.
    #[cfg(feature = "test-support")]
    pub fn render_to_image(&mut self, scene: &Scene, opaque: bool) -> Result<image::RgbaImage> {
        let surface = self.surface.as_ref().context("the renderer is headless")?;
        let size = surface.client_size()?.context("the window has no size")?;
        self.render(scene, size, opaque)?;
        self.read_back()
    }

    #[cfg(feature = "test-support")]
    fn read_back(&self) -> Result<image::RgbaImage> {
        let frame = self.last_frame.texture().context("nothing was drawn")?;
        let context = &self.gpu.context;
        let mut description = D3D11_TEXTURE2D_DESC::default();
        let mut copy = None;
        let [width, height] = frame.size;
        let mut pixels = Vec::with_capacity(width * height * 4);
        // SAFETY: The copy has the size and format of the frame, and each row is read within the
        // memory that is mapped for it.
        unsafe {
            frame.texture.GetDesc(&mut description);
            description.Usage = D3D11_USAGE_STAGING;
            description.BindFlags = 0;
            description.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
            self.gpu
                .device
                .CreateTexture2D(&description, None, Some(&mut copy))?;
            let copy = copy.context("allocating a copy to read")?;
            context.CopyResource(&copy, &frame.texture);
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            context.Map(&copy, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
            for row in 0..height {
                let start = mapped
                    .pData
                    .cast::<u8>()
                    .add(row * mapped.RowPitch as usize);
                let row = std::slice::from_raw_parts(start.cast::<[u8; 4]>(), width);
                pixels.extend(row.iter().flat_map(|&[b, g, r, a]| [r, g, b, a]));
            }
            context.Unmap(&copy, 0);
        }
        image::RgbaImage::from_raw(width as u32, height as u32, pixels)
            .context("the picture has the wrong size")
    }
}

#[cfg(feature = "test-support")]
pub(crate) struct HeadlessRenderer(Renderer);

#[cfg(feature = "test-support")]
impl HeadlessRenderer {
    pub fn new() -> Result<Self> {
        Renderer::new(None).map(Self)
    }
}

#[cfg(feature = "test-support")]
impl gpui::PlatformHeadlessRenderer for HeadlessRenderer {
    fn render_scene_to_image(
        &mut self,
        scene: &Scene,
        size: Size<DevicePixels>,
    ) -> Result<image::RgbaImage> {
        self.render_scene(scene, size)?;
        self.0.read_back()
    }

    fn render_scene(&mut self, scene: &Scene, size: Size<DevicePixels>) -> Result<()> {
        self.0.render(scene, size, true)?;
        // SAFETY: Sends off what was drawn, as presenting does.
        unsafe { self.0.gpu.context.Flush() };
        Ok(())
    }

    fn sprite_atlas(&self) -> Arc<dyn PlatformAtlas> {
        self.0.sprite_atlas()
    }
}

#[cfg(all(test, feature = "test-support"))]
mod tests {
    use super::*;
    use gpui::{
        AtlasKey, Bounds, ContentMask, Corners, ImageId, Point, PolychromeSprite, Quad,
        RenderImageParams, ScaledPixels, rgb, size,
    };
    use std::borrow::Cow;

    /// A red picture of 8 by 8 on blue.
    fn scene(renderer: &Renderer) -> Scene {
        let key = AtlasKey::Image(RenderImageParams {
            image_id: ImageId(1),
            frame_index: 0,
        });
        let side = size(DevicePixels(8), DevicePixels(8));
        let red = || Ok(Some((side, Cow::Owned([0, 0, 255, 255].repeat(64)))));
        let tile = renderer
            .sprite_atlas()
            .get_or_insert_with(key, &mut { red })
            .unwrap()
            .unwrap();
        let area = |side: f32| Bounds {
            origin: Point::default(),
            size: size(ScaledPixels::from(side), ScaledPixels::from(side)),
        };
        let content_mask = ContentMask { bounds: area(16.) };
        let mut scene = Scene::default();
        scene.insert_primitive(Quad {
            bounds: area(16.),
            content_mask,
            background: rgb(0x0000ff).into(),
            ..Default::default()
        });
        scene.insert_primitive(PolychromeSprite {
            order: 0,
            pad: 0,
            grayscale: false.into(),
            opacity: 1.,
            bounds: area(8.),
            content_mask,
            corner_radii: Corners::default(),
            tile,
        });
        scene.finish();
        scene
    }

    #[test]
    fn pictures_are_uploaded_again_after_the_device_was_lost() {
        let mut renderer = Renderer::new(None).unwrap();
        let side = size(DevicePixels(16), DevicePixels(16));
        let colors = |renderer: &mut Renderer, scene: &Scene| {
            renderer.render(scene, side, true).unwrap();
            let image = renderer.read_back().unwrap();
            [(4, 4), (12, 12)].map(|(x, y)| image.get_pixel(x, y).0)
        };
        let (red, blue) = ([255, 0, 0, 255], [0, 0, 255, 255]);
        let old = scene(&renderer);
        assert_eq!(colors(&mut renderer, &old), [red, blue]);
        renderer.sprite_atlas().take_glyphs_invalidated();

        renderer.recover().unwrap();
        // GPUI forgets its glyphs then, and a scene from before draws without its pictures.
        assert!(renderer.sprite_atlas().take_glyphs_invalidated());
        assert_eq!(colors(&mut renderer, &old), [blue, blue]);
        let new = scene(&renderer);
        assert_eq!(colors(&mut renderer, &new), [red, blue]);
    }
}

//! Wraps GPUI's platform so that its windows draw effects.

mod delegate;
#[cfg(target_os = "macos")]
mod glyphs;

use gpui::{
    AnyWindowHandle, Application, Bounds, DevicePixels, Font, FontId, GlyphId, Hsla, Pixels,
    Platform, PlatformAtlas, PlatformTextSystem, PlatformWindow, Point, RenderGlyphParams,
    RenderImage, Scene, Size, WindowParams,
};
use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle,
};
use std::{
    borrow::Cow,
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
};

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
use crate::backend::Renderer;

/// GPUI's platform for this system, with windows that draw effects where there is a renderer for
/// them. Pass it to [`Application::with_platform`].
pub fn platform() -> Rc<dyn Platform> {
    #[cfg(target_os = "linux")]
    let inner = crate::backend::platform();
    #[cfg(not(target_os = "linux"))]
    let inner = gpui_platform::current_platform(false);
    let text = EffectsTextSystem::new(inner.text_system());
    TEXT_SYSTEM.set(Some(text.clone()));
    if cfg!(any(
        target_os = "macos",
        target_os = "windows",
        target_os = "linux"
    )) {
        Rc::new(EffectsPlatform { inner, text })
    } else {
        inner
    }
}

/// Use in place of `gpui_platform::application()` or `gpui_kit::application()`.
pub fn application() -> Application {
    Application::with_platform(platform())
}

pub(crate) struct EffectsPlatform {
    inner: Rc<dyn Platform>,
    text: Arc<EffectsTextSystem>,
}

/// Lets [`without_font_smoothing`] choose how glyphs are drawn.
pub(crate) struct EffectsTextSystem {
    inner: Arc<dyn PlatformTextSystem>,
    #[cfg(target_os = "macos")]
    added: glyphs::AddedFonts,
}

thread_local! {
    static SMOOTHS_FONTS: Cell<bool> = const { Cell::new(true) };
    static TEXT_SYSTEM: RefCell<Option<Arc<EffectsTextSystem>>> = const { RefCell::new(None) };
}

impl EffectsTextSystem {
    fn new(inner: Arc<dyn PlatformTextSystem>) -> Arc<Self> {
        Arc::new(Self {
            inner,
            #[cfg(target_os = "macos")]
            added: Default::default(),
        })
    }

    fn add(&self, fonts: Vec<Cow<'static, [u8]>>) -> anyhow::Result<()> {
        #[cfg(target_os = "macos")]
        fonts.iter().for_each(|file| self.added.add(file));
        self.inner.add_fonts(fonts)
    }

    fn find(&self, font: &Font) -> anyhow::Result<FontId> {
        #[cfg(target_os = "windows")]
        let font = &with_kerning(font);
        let id = self.inner.font_id(font);
        #[cfg(target_os = "linux")]
        let id = id.or_else(|error| self.find_substitute(font).ok_or(error));
        let id = id?;
        #[cfg(target_os = "macos")]
        self.added.found(font, id);
        Ok(id)
    }

    /// For a font that isn't installed, the first of its fallbacks that is. GPUI looks only for letters
    /// there that the font lacks.
    #[cfg(target_os = "linux")]
    fn find_substitute(&self, font: &Font) -> Option<FontId> {
        let families = font.fallbacks.as_ref()?.fallback_list();
        families.iter().find_map(|family| {
            let family = family.clone().into();
            self.inner
                .font_id(&Font {
                    family,
                    ..font.clone()
                })
                .ok()
        })
    }

    fn dilation(&self, color: Hsla) -> u8 {
        if SMOOTHS_FONTS.get() {
            self.inner.glyph_dilation_for_color(color)
        } else {
            UNSMOOTHED
        }
    }

    fn rasterize(
        &self,
        params: &RenderGlyphParams,
        bounds: Bounds<DevicePixels>,
    ) -> anyhow::Result<(Size<DevicePixels>, Vec<u8>)> {
        if params.dilation != UNSMOOTHED || params.is_emoji {
            return self.inner.rasterize_glyph(params, bounds);
        }
        #[cfg(target_os = "macos")]
        return match self.added.draw(params, bounds) {
            Some(drawn) => Ok(drawn),
            None => glyphs::draw_averaged(&*self.inner, params, bounds),
        };
        // Elsewhere nothing is smoothed.
        #[cfg(not(target_os = "macos"))]
        self.inner.rasterize_glyph(params, bounds)
    }
}

/// GPUI leaves it to DirectWrite whether pairs such as "Yo" move together, and that only does it when
/// asked. Browsers always do, and so does macOS.
#[cfg(target_os = "windows")]
fn with_kerning(font: &Font) -> Font {
    let mut font = font.clone();
    if !font.features.0.iter().any(|(tag, _)| tag == "kern") {
        Arc::make_mut(&mut font.features.0).push(("kern".into(), 1));
    }
    font
}

/// Marks glyphs to draw without smoothing. GPUI's own levels are 0 to 4, and even 0 is smoothed.
const UNSMOOTHED: u8 = u8::MAX;

/// Paints text in `paint` like CSS `-webkit-font-smoothing: antialiased`. On macOS GPUI otherwise
/// thickens glyphs the lighter their color is, as the system does.
pub fn without_font_smoothing<R>(paint: impl FnOnce() -> R) -> R {
    let before = SMOOTHS_FONTS.replace(false);
    let result = paint();
    SMOOTHS_FONTS.set(before);
    result
}

/// How much of each device pixel a glyph covers, from [`glyph_mask`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GlyphMask {
    /// The top left pixel, from the glyph's origin on the baseline.
    pub origin: [i32; 2],
    /// Width and height in pixels.
    pub size: [usize; 2],
    /// Rows from the top, 0 to 255.
    pub coverage: Vec<u8>,
}

/// Draws a glyph into memory, for effects that need its shape. `scale` is the number of device
/// pixels per pixel. `None` for glyphs that can't be drawn, and in apps that don't run on
/// [`platform`] from this crate.
pub fn glyph_mask(font: FontId, glyph: GlyphId, size: Pixels, scale: f32) -> Option<GlyphMask> {
    let (origin, size, coverage) = rasterize(font, glyph, size, scale, false)?;
    (coverage.len() == size[0] * size[1]).then_some(GlyphMask {
        origin,
        size,
        coverage,
    })
}

/// An emoji as a picture `size` pixels high, and where its top left pixel is from the origin on the
/// baseline. `None` in the same cases as [`glyph_mask`].
pub fn emoji_image(
    font: FontId,
    glyph: GlyphId,
    size: Pixels,
) -> Option<([i32; 2], Arc<RenderImage>)> {
    let (origin, [width, height], bytes) = rasterize(font, glyph, size, 1., true)?;
    // GPUI's pictures and emoji have the same byte order, whatever this type calls it.
    let buffer = image::RgbaImage::from_raw(width as u32, height as u32, bytes)?;
    Some((
        origin,
        Arc::new(RenderImage::new([image::Frame::new(buffer)])),
    ))
}

fn rasterize(
    font_id: FontId,
    glyph_id: GlyphId,
    font_size: Pixels,
    scale_factor: f32,
    is_emoji: bool,
) -> Option<([i32; 2], [usize; 2], Vec<u8>)> {
    let text = TEXT_SYSTEM.with_borrow(Clone::clone)?;
    let params = RenderGlyphParams {
        font_id,
        glyph_id,
        font_size,
        subpixel_variant: Point::default(),
        scale_factor,
        is_emoji,
        subpixel_rendering: false,
        dilation: UNSMOOTHED,
    };
    let bounds = text.inner.glyph_raster_bounds(&params).ok()?;
    let origin = [bounds.origin.x.0, bounds.origin.y.0];
    if bounds.size.width.0 <= 0 || bounds.size.height.0 <= 0 {
        // A space.
        return Some((origin, [0, 0], Vec::new()));
    }
    let (size, bytes) = text.rasterize(&params, bounds).ok()?;
    let size = [size.width.0, size.height.0].map(|side| side.max(0) as usize);
    Some((origin, size, bytes))
}

pub(crate) struct EffectsWindow {
    inner: Box<dyn PlatformWindow>,
    #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
    renderer: RefCell<Renderer>,
    #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
    id: gpui::WindowId,
    /// Whether GPUI has to paint everything again, because the graphics card lost its pictures.
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    lost: Rc<Cell<bool>>,
}

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
impl Drop for EffectsWindow {
    fn drop(&mut self) {
        // It draws on what belongs to the window.
        #[cfg(target_os = "linux")]
        self.renderer.get_mut().close();
        crate::marker::window_closed(self.id);
    }
}

impl EffectsPlatform {
    fn open_effects_window(
        &self,
        handle: AnyWindowHandle,
        options: WindowParams,
    ) -> anyhow::Result<Box<dyn PlatformWindow>> {
        let inner = self.inner.open_window(handle, options)?;
        #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
        {
            #[cfg(target_os = "macos")]
            let renderer = Renderer::for_window_layer(metal_layer(&*inner)?)?;
            #[cfg(target_os = "windows")]
            let renderer = Renderer::for_window(crate::backend::handle(&*inner)?)?;
            #[cfg(target_os = "linux")]
            let renderer = match Renderer::for_window(&*inner) {
                Ok(renderer) => renderer,
                Err(error) => {
                    log::warn!("this window draws without effects: {error:#}");
                    return Ok(inner);
                }
            };
            crate::marker::renderer_installed();
            Ok(Box::new(EffectsWindow {
                inner,
                renderer: RefCell::new(renderer),
                id: handle.window_id(),
                #[cfg(any(target_os = "windows", target_os = "linux"))]
                lost: Rc::default(),
            }))
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
        Ok(inner)
    }
}

/// The layer GPUI's own renderer would draw to.
#[cfg(target_os = "macos")]
pub(crate) fn metal_layer(
    window: &(impl HasWindowHandle + ?Sized),
) -> anyhow::Result<objc2::rc::Retained<objc2_quartz_core::CAMetalLayer>> {
    use anyhow::Context as _;
    use raw_window_handle::RawWindowHandle;

    let RawWindowHandle::AppKit(handle) = HasWindowHandle::window_handle(window)
        .map_err(|error| anyhow::anyhow!("getting the window's view: {error}"))?
        .as_raw()
    else {
        anyhow::bail!("the window has no AppKit view");
    };
    // SAFETY: The handle holds a live view of the window we just opened, on the main thread.
    let view = unsafe { handle.ns_view.cast::<objc2_app_kit::NSView>().as_ref() };
    view.layer()
        .context("the window's view has no layer")?
        .downcast()
        .map_err(|_| anyhow::anyhow!("the window's layer is not a Metal layer"))
}

#[cfg(target_os = "macos")]
impl EffectsWindow {
    fn draw_with_effects(&self, scene: &Scene) {
        if !scene.native_views.is_empty() {
            log::error!("platform views inside GPUI are not supported by the effects renderer");
        }
        self.renderer.borrow_mut().draw(scene);
        // GPUI's window normally learns in its own `draw` that a frame was presented, and stops
        // its display link after a tick without one. Asking for the next tick is the public way
        // to keep the link running; it stops one tick after the last frame.
        self.inner.schedule_frame();
    }

    fn effects_atlas(&self) -> Arc<dyn PlatformAtlas> {
        self.renderer.borrow().sprite_atlas().clone()
    }

    #[cfg(feature = "test-support")]
    fn effects_image(&self, scene: &Scene) -> anyhow::Result<image::RgbaImage> {
        self.renderer.borrow_mut().render_to_image(scene)
    }
}

#[cfg(target_os = "windows")]
impl EffectsWindow {
    fn is_opaque(&self) -> bool {
        self.inner.background_appearance() == gpui::WindowBackgroundAppearance::Opaque
    }

    fn draw_with_effects(&self, scene: &Scene) {
        let opaque = self.is_opaque();
        self.lost
            .set(self.renderer.borrow_mut().draw(scene, opaque));
    }

    fn effects_atlas(&self) -> Arc<dyn PlatformAtlas> {
        self.renderer.borrow().sprite_atlas()
    }

    fn request_frames(&self, mut callback: Box<dyn FnMut(gpui::RequestFrameOptions)>) {
        let lost = self.lost.clone();
        self.inner.on_request_frame(Box::new(move |mut options| {
            crate::backend::free_released();
            options.force_render |= lost.take();
            callback(options);
        }));
    }

    #[cfg(feature = "test-support")]
    fn effects_image(&self, scene: &Scene) -> anyhow::Result<image::RgbaImage> {
        let opaque = self.is_opaque();
        self.renderer.borrow_mut().render_to_image(scene, opaque)
    }
}

#[cfg(target_os = "linux")]
impl EffectsWindow {
    fn is_opaque(&self) -> bool {
        // A frame that the app draws itself has a shadow and round corners.
        self.inner.background_appearance() == gpui::WindowBackgroundAppearance::Opaque
            && self.inner.window_decorations() == gpui::Decorations::Server
    }

    fn draw_with_effects(&self, scene: &Scene) {
        let (size, scale) = (self.inner.content_size(), self.inner.scale_factor());
        let opaque = self.is_opaque();
        let mut renderer = self.renderer.borrow_mut();
        self.lost.set(renderer.draw(scene, size, scale, opaque));
        if renderer.waits_for_window() {
            // Nothing to see, but it brings out the frame that was just drawn, and Wayland tells GPUI
            // only after a frame of its own when to draw the next one.
            self.inner.draw(&Scene::default());
        }
    }

    fn effects_atlas(&self) -> Arc<dyn PlatformAtlas> {
        self.renderer.borrow().sprite_atlas()
    }

    fn request_frames(&self, mut callback: Box<dyn FnMut(gpui::RequestFrameOptions)>) {
        let (lost, uncovered) = (self.lost.clone(), self.renderer.borrow().uncovered());
        self.inner.on_request_frame(Box::new(move |mut options| {
            options.force_render |= lost.take();
            options.require_presentation |= uncovered();
            callback(options);
        }));
    }

    #[cfg(feature = "test-support")]
    fn effects_image(&self, scene: &Scene) -> anyhow::Result<image::RgbaImage> {
        let (size, scale) = (self.inner.content_size(), self.inner.scale_factor());
        let size = crate::backend::device_size(size, scale);
        let opaque = self.is_opaque();
        self.renderer
            .borrow_mut()
            .render_to_image(scene, size, opaque)
    }
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
impl EffectsWindow {
    fn request_frames(&self, callback: Box<dyn FnMut(gpui::RequestFrameOptions)>) {
        self.inner.on_request_frame(callback);
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
impl EffectsWindow {
    fn draw_with_effects(&self, scene: &Scene) {
        self.inner.draw(scene);
    }

    fn effects_atlas(&self) -> Arc<dyn PlatformAtlas> {
        self.inner.sprite_atlas()
    }

    #[cfg(feature = "test-support")]
    fn effects_image(&self, scene: &Scene) -> anyhow::Result<image::RgbaImage> {
        self.inner.render_to_image(scene)
    }
}

impl HasWindowHandle for EffectsWindow {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        HasWindowHandle::window_handle(&*self.inner)
    }
}

impl HasDisplayHandle for EffectsWindow {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        HasDisplayHandle::display_handle(&*self.inner)
    }
}

/// A renderer for [`gpui::HeadlessAppContext`] that draws effects where there is one, and GPUI's
/// own elsewhere.
#[cfg(feature = "test-support")]
pub fn headless_renderer() -> anyhow::Result<Option<Box<dyn gpui::PlatformHeadlessRenderer>>> {
    #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
    {
        crate::marker::renderer_installed();
        Ok(Some(Box::new(crate::backend::HeadlessRenderer::new()?)))
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    gpui_platform::current_headless_renderer()
}

/// A headless app with real text and effects, for screenshots. It works on any thread, unlike
/// GPUI's macOS platform.
#[cfg(feature = "test-support")]
pub fn headless_app(assets: Arc<dyn gpui::AssetSource>) -> gpui::HeadlessAppContext {
    gpui::HeadlessAppContext::with_platform(headless_text(), assets, headless_renderer)
}

/// How many bytes of graphics memory this process uses, on macOS and Windows.
#[cfg(feature = "test-support")]
pub fn graphics_memory() -> Option<u64> {
    #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
    return crate::backend::memory();
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    None
}

/// The text of [`headless_app`], for GPUI's other test contexts.
#[cfg(feature = "test-support")]
pub fn headless_text() -> Arc<dyn PlatformTextSystem> {
    #[cfg(target_os = "macos")]
    let text: Arc<dyn PlatformTextSystem> = Arc::new(gpui_platform_apple::AppleTextSystem::new());
    #[cfg(not(target_os = "macos"))]
    // On Windows a headless platform has no text system.
    let text = gpui_platform::current_platform(cfg!(not(target_os = "windows"))).text_system();
    let text = EffectsTextSystem::new(text);
    TEXT_SYSTEM.set(Some(text.clone()));
    text
}

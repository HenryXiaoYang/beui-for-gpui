//! Wraps GPUI's platform so that its windows draw effects.

mod delegate;

use gpui::{
    AnyWindowHandle, Application, Hsla, Platform, PlatformAtlas, PlatformTextSystem,
    PlatformWindow, Scene, WindowParams,
};
use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle,
};
use std::{cell::Cell, rc::Rc, sync::Arc};

#[cfg(target_os = "macos")]
use crate::metal::MetalRenderer;
#[cfg(target_os = "macos")]
use std::cell::RefCell;

/// GPUI's platform for this system, with windows that draw effects where there is a renderer for
/// them. Pass it to [`Application::with_platform`].
pub fn platform() -> Rc<dyn Platform> {
    let inner = gpui_platform::current_platform(false);
    if cfg!(target_os = "macos") {
        Rc::new(EffectsPlatform { inner })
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
}

/// Lets [`without_font_smoothing`] choose how glyphs are drawn.
pub(crate) struct EffectsTextSystem(Arc<dyn PlatformTextSystem>);

thread_local! {
    static SMOOTHS_FONTS: Cell<bool> = const { Cell::new(true) };
}

impl EffectsTextSystem {
    fn dilation(&self, color: Hsla) -> u8 {
        if SMOOTHS_FONTS.get() {
            self.0.glyph_dilation_for_color(color)
        } else {
            0
        }
    }
}

/// Paints text in `paint` like CSS `-webkit-font-smoothing: antialiased`. On macOS GPUI otherwise
/// thickens glyphs the lighter their color is, as the system does.
pub fn without_font_smoothing<R>(paint: impl FnOnce() -> R) -> R {
    let before = SMOOTHS_FONTS.replace(false);
    let result = paint();
    SMOOTHS_FONTS.set(before);
    result
}

pub(crate) struct EffectsWindow {
    inner: Box<dyn PlatformWindow>,
    #[cfg(target_os = "macos")]
    renderer: RefCell<MetalRenderer>,
}

impl EffectsPlatform {
    fn open_effects_window(
        &self,
        handle: AnyWindowHandle,
        options: WindowParams,
    ) -> anyhow::Result<Box<dyn PlatformWindow>> {
        let inner = self.inner.open_window(handle, options)?;
        #[cfg(target_os = "macos")]
        {
            let renderer = RefCell::new(MetalRenderer::for_window_layer(metal_layer(&*inner)?)?);
            crate::marker::renderer_installed();
            Ok(Box::new(EffectsWindow { inner, renderer }))
        }
        #[cfg(not(target_os = "macos"))]
        Ok(inner)
    }
}

/// The layer GPUI's own renderer would draw to.
#[cfg(target_os = "macos")]
fn metal_layer(
    window: &dyn PlatformWindow,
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

#[cfg(not(target_os = "macos"))]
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
    #[cfg(target_os = "macos")]
    {
        crate::marker::renderer_installed();
        Ok(Some(Box::new(crate::metal::MetalHeadlessRenderer::new()?)))
    }
    #[cfg(not(target_os = "macos"))]
    gpui_platform::current_headless_renderer()
}

/// A headless app with real text and effects, for screenshots. It works on any thread, unlike
/// GPUI's macOS platform.
#[cfg(feature = "test-support")]
pub fn headless_app(assets: Arc<dyn gpui::AssetSource>) -> gpui::HeadlessAppContext {
    #[cfg(target_os = "macos")]
    let text: Arc<dyn PlatformTextSystem> = Arc::new(gpui_platform_apple::AppleTextSystem::new());
    #[cfg(not(target_os = "macos"))]
    let text = gpui_platform::current_platform(true).text_system();
    gpui::HeadlessAppContext::with_platform(
        Arc::new(EffectsTextSystem(text)),
        assets,
        headless_renderer,
    )
}

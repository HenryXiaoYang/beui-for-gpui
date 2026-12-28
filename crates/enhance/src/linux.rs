//! The effects renderer for Linux, which draws with wgpu as GPUI does there.

mod atlas;
mod canvas;
mod device;
mod pipelines;
mod renderer;
mod window;

pub(crate) use canvas::{Compiler, Pipeline, texture_size};
pub(crate) use device::Texture;
#[cfg(feature = "test-support")]
pub(crate) use device::memory;
#[cfg(feature = "test-support")]
pub(crate) use renderer::HeadlessRenderer;
pub(crate) use renderer::Renderer;
#[cfg(feature = "test-support")]
pub(crate) use window::device_size;
pub(crate) use window::last_picture;

/// GPUI's own choice between Wayland and X11, but X11 in WSL. Windows makes a window of its own out of
/// every surface there, so the one with the effects would lie on GPUI's and take its clicks.
pub(crate) fn platform() -> std::rc::Rc<dyn gpui::Platform> {
    let is_set = |name| std::env::var_os(name).is_some_and(|value| !value.is_empty());
    let in_wsl = std::path::Path::new("/mnt/wslg").exists();
    if in_wsl && is_set("DISPLAY") && std::env::var_os("GPUI_HEADLESS").is_none() {
        gpui_platform_linux::linux_platform(gpui::WindowingModes::X11)
    } else {
        gpui_platform::current_platform(false)
    }
}

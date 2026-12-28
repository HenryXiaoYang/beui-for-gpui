//! The effects renderer for Windows.

#[expect(
    clippy::needless_late_init,
    reason = "kept as in GPUI, to compare with later versions"
)]
mod atlas;
mod canvas;
mod device;
mod pipelines;
mod renderer;
mod window;

pub use canvas::{CompiledShader, add_compiled_shaders};
pub(crate) use canvas::{Compiler, Pipeline, texture_size};
#[cfg(feature = "test-support")]
pub(crate) use device::memory;
pub(crate) use device::{Texture, free_released};
#[cfg(feature = "test-support")]
pub(crate) use renderer::HeadlessRenderer;
pub(crate) use renderer::Renderer;
pub(crate) use window::{handle, last_picture};

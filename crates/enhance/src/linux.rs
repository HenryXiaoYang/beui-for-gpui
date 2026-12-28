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

//! The effects renderer for Windows.

mod atlas;
mod canvas;
mod compile;
mod device;
mod pipelines;
mod renderer;
mod window;

pub(crate) use canvas::{Compiler, Pipeline, texture_size};
pub(crate) use device::Texture;
#[cfg(feature = "test-support")]
pub(crate) use renderer::HeadlessRenderer;
pub(crate) use renderer::Renderer;
pub(crate) use window::{handle, last_picture};

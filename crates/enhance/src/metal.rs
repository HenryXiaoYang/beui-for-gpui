#[expect(
    clippy::needless_late_init,
    reason = "kept as in GPUI, to compare with later versions"
)]
mod atlas;
mod last_frame;
mod layout;
#[cfg_attr(
    feature = "test-support",
    expect(
        clippy::chunks_exact_to_as_chunks,
        reason = "kept as in GPUI, to compare with later versions"
    )
)]
mod renderer;

pub(crate) use last_frame::last_picture;
#[cfg(feature = "test-support")]
pub(crate) use renderer::MetalHeadlessRenderer as HeadlessRenderer;
pub use renderer::prepare_shaders;
pub(crate) use renderer::{Compiler, MetalRenderer as Renderer, Pipeline, texture_size};

pub(crate) type Texture =
    objc2::rc::Retained<objc2::runtime::ProtocolObject<dyn objc2_metal::MTLTexture>>;

/// Of all renderers of this process.
#[cfg(feature = "test-support")]
pub(crate) fn memory() -> Option<u64> {
    use objc2_metal::MTLDevice as _;
    let device = objc2_metal::MTLCreateSystemDefaultDevice()?;
    Some(device.currentAllocatedSize() as u64)
}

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
mod wgsl;

pub(crate) use last_frame::last_picture;
#[cfg(feature = "test-support")]
pub(crate) use renderer::MetalHeadlessRenderer;
pub(crate) use renderer::MetalRenderer;

pub(crate) type Texture =
    objc2::rc::Retained<objc2::runtime::ProtocolObject<dyn objc2_metal::MTLTexture>>;

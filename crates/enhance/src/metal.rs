#[expect(
    clippy::needless_late_init,
    reason = "kept as in GPUI, to compare with later versions"
)]
mod atlas;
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

#[cfg(feature = "test-support")]
pub(crate) use renderer::MetalHeadlessRenderer;
pub(crate) use renderer::MetalRenderer;

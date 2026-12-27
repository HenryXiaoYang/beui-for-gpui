//! Layer effects for unmodified GPUI.
//!
//! GPUI paints flat primitives and has no way to transform, blur, mask or blend an element as a
//! whole. This crate adds that without patching GPUI. [`effect`] paints invisible marker sprites
//! around its child through GPUI's public API, and [`platform`] wraps the real platform so that a
//! renderer which understands the markers draws the finished scene.
//!
//! On the stock platform, and on systems without an effects renderer yet, the markers draw as
//! fully transparent sprites: the app works and only the effects are missing.

#![warn(missing_docs)]
// Most of it is there for the renderer.
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

#[cfg(target_os = "macos")]
mod compositor;
mod effect;
mod marker;
#[cfg(target_os = "macos")]
mod metal;
mod platform;
mod scene_tree;
mod shader;
#[cfg(target_os = "macos")]
mod shaders;
mod snapshot;
mod transform;

#[cfg(target_os = "macos")]
use metal as backend;

pub use effect::{BlendMode, Effect, Filter, displaced, effect};
pub use marker::effects_available;
pub use platform::{
    GlyphMask, application, emoji_image, glyph_mask, platform, without_font_smoothing,
};
#[cfg(feature = "test-support")]
pub use platform::{headless_app, headless_renderer, headless_text};
pub use shader::{ShaderElement, shader};
pub use snapshot::{Snapshot, snapshot};
pub use transform::Transform;

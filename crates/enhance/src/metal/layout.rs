// Derived from gpui_platform_apple 0.3.0 (src/metal_renderer.rs), Copyright Zed Industries, Inc.,
// licensed under Apache-2.0. The build script turns this file into the shaders' header, so it holds
// only the types they share.

use gpui::{Bounds, ContentMask, ScaledPixels};

/// Vertex buffer slots bound once per render pass and shared by every
/// pipeline. Each primitive's own slots start after these.
#[repr(C)]
pub(super) enum GlobalInputIndex {
    ViewportSize = 0,
    DepthScale = 1,
}

#[repr(C)]
pub(super) enum ShadowInputIndex {
    Shadows = 2,
}

#[repr(C)]
pub(super) enum QuadInputIndex {
    Quads = 2,
    QuadCount = 3,
}

#[repr(C)]
pub(super) enum UnderlineInputIndex {
    Underlines = 2,
}

#[repr(C)]
pub(super) enum SpriteInputIndex {
    Sprites = 2,
    AtlasTextureSize = 3,
    AtlasTexture = 4,
}

#[repr(C)]
pub(super) enum SurfaceInputIndex {
    Surfaces = 2,
    TextureSize = 3,
    YTexture = 4,
    CbCrTexture = 5,
}

#[repr(C)]
pub(super) enum PathTileInputIndex {
    Tiles = 2,
    Curves = 3,
    Paints = 4,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct SurfaceBounds {
    pub bounds: Bounds<ScaledPixels>,
    pub content_mask: ContentMask<ScaledPixels>,
}

//! Moves primitives from the space of the scene to that of a texture, whose top left corner is at
//! `origin` in the scene.

use gpui::{
    Bounds, ContentMask, MonochromeSprite, PathCurve, PathPaint, PathTile, PolychromeSprite, Quad,
    ScaledPixels, Scene, Shadow, Underline,
};

type Origin = [f32; 2];

pub(crate) fn bounds(mut bounds: Bounds<ScaledPixels>, [x, y]: Origin) -> Bounds<ScaledPixels> {
    bounds.origin.x -= ScaledPixels::from(x);
    bounds.origin.y -= ScaledPixels::from(y);
    bounds
}

pub(crate) fn mask(mask: ContentMask<ScaledPixels>, origin: Origin) -> ContentMask<ScaledPixels> {
    ContentMask {
        bounds: bounds(mask.bounds, origin),
    }
}

#[derive(Default)]
pub(crate) struct Paths {
    pub paints: Vec<PathPaint>,
    pub curves: Vec<PathCurve>,
    pub tiles: Vec<PathTile>,
}

pub(crate) fn paths(scene: &Scene, origin: Origin) -> Paths {
    let mut paths = Paths::default();
    for path in &scene.paths {
        path.append_to(&mut paths.paints, &mut paths.curves, &mut paths.tiles);
    }
    if origin == [0.; 2] {
        return paths;
    }
    let [x, y] = origin;
    for paint in &mut paths.paints {
        paint.bounds = bounds(paint.bounds, origin);
        paint.content_mask = mask(paint.content_mask, origin);
    }
    for point in paths.curves.iter_mut().flat_map(|c| [&mut c.p0, &mut c.p1]) {
        point.x -= x;
        point.y -= y;
    }
    for tile in &mut paths.tiles {
        for point in [
            &mut tile.top_left,
            &mut tile.bottom_right,
            &mut tile.reference,
            &mut tile.curves_top_left,
            &mut tile.curves_bottom_right,
        ] {
            point.x -= x;
            point.y -= y;
        }
    }
    paths
}

pub(crate) fn quad(quad: &Quad, origin: Origin) -> Quad {
    Quad {
        bounds: bounds(quad.bounds, origin),
        content_mask: mask(quad.content_mask, origin),
        ..*quad
    }
}

pub(crate) fn shadow(shadow: &Shadow, origin: Origin) -> Shadow {
    Shadow {
        bounds: bounds(shadow.bounds, origin),
        content_mask: mask(shadow.content_mask, origin),
        shape_bounds: bounds(shadow.shape_bounds, origin),
        ..*shadow
    }
}

pub(crate) fn underline(underline: &Underline, origin: Origin) -> Underline {
    Underline {
        bounds: bounds(underline.bounds, origin),
        content_mask: mask(underline.content_mask, origin),
        ..*underline
    }
}

pub(crate) fn monochrome_sprite(sprite: &MonochromeSprite, origin: Origin) -> MonochromeSprite {
    // The sprite's matrix maps window to window positions, so moving both by `origin` changes its
    // translation.
    let [x, y] = origin;
    let [[a, b], [c, d]] = sprite.transformation.rotation_scale;
    let mut transformation = sprite.transformation;
    transformation.translation[0] += a * x + b * y - x;
    transformation.translation[1] += c * x + d * y - y;
    MonochromeSprite {
        bounds: bounds(sprite.bounds, origin),
        content_mask: mask(sprite.content_mask, origin),
        transformation,
        ..*sprite
    }
}

pub(crate) fn polychrome_sprite(sprite: &PolychromeSprite, origin: Origin) -> PolychromeSprite {
    PolychromeSprite {
        bounds: bounds(sprite.bounds, origin),
        content_mask: mask(sprite.content_mask, origin),
        ..*sprite
    }
}

//! Markers carry effect parameters through GPUI's scene.
//!
//! A marker is a 1x1 transparent image painted over the whole content mask. Two properties make a
//! pair of them bracket exactly what is painted between them:
//!
//! - The marker overlaps everything its content can touch, and GPUI draws overlapping primitives
//!   in paint order, so content sorts after `begin` and before `end`.
//! - It is a polychrome sprite, a kind later quads, paths and glyphs may not share a draw order
//!   with, so "after" is strict.
//!
//! Parameters stay in a side table keyed by the marker's image, because GPUI replays the sprites
//! of cached views without running their paint code again.

use crate::{effect::LayerParams, shader::ShaderParams, snapshot::Picture};
use gpui::{
    AtlasTextureId, AtlasTextureKind, AtlasTile, Bounds, Corners, DevicePixels, ImageId,
    RenderImage, TileId, Window, WindowId, point, px, size,
};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    rc::{Rc, Weak},
    sync::Arc,
};

#[derive(Clone)]
pub(crate) enum Marker {
    Layer(Rc<LayerParams>),
    /// Begins the content whose alpha masks the enclosing layer.
    Mask,
    End,
    Shader(Rc<ShaderParams>),
    /// Weak, because a marker lives on until the window's next frame with markers.
    Picture(Weak<Picture>),
}

struct Slot {
    image: Arc<RenderImage>,
    /// `None` while the slot is free.
    live: Option<(WindowId, Marker)>,
}

#[derive(Default)]
struct Registry {
    slots: Vec<Slot>,
    free: Vec<u32>,
    by_image: HashMap<ImageId, u32>,
}

thread_local! {
    static REGISTRY: RefCell<Registry> = RefCell::default();
    static RENDERER_INSTALLED: Cell<bool> = const { Cell::new(false) };
}

/// The texture index of marker tiles, which no atlas allocates.
const MARKER_TEXTURE: u32 = u32::MAX;

/// Whether windows opened on this thread draw effects.
pub fn effects_available() -> bool {
    RENDERER_INSTALLED.get()
}

pub(crate) fn renderer_installed() {
    RENDERER_INSTALLED.set(true);
}

/// Paints `marker` at the current place in the paint order. Returns `false` when everything is
/// clipped away, in which case the caller's content is too.
pub(crate) fn paint(window: &mut Window, marker: Marker) -> bool {
    let mask = window.content_mask().bounds;
    if mask.is_empty() {
        return false;
    }
    let window_id = window.window_handle().window_id();
    let image = REGISTRY.with_borrow_mut(|registry| {
        let index = registry.free.pop().unwrap_or_else(|| {
            let index = registry.slots.len() as u32;
            let pixel = image::RgbaImage::new(1, 1);
            let image = Arc::new(RenderImage::new(vec![image::Frame::new(pixel)]));
            registry.by_image.insert(image.id, index);
            registry.slots.push(Slot { image, live: None });
            index
        });
        let slot = &mut registry.slots[index as usize];
        slot.live = Some((window_id, marker));
        slot.image.clone()
    });
    // GPUI rounds the edges of a picture, but shows every pixel that a mask touches.
    let area = mask.dilate(px(1.));
    if let Err(error) = window.paint_image(area, area, Corners::default(), image, 0, false) {
        log::error!("painting an effect marker: {error:#}");
        return false;
    }
    true
}

/// The tile an effects atlas returns for a marker's image, without uploading anything.
pub(crate) fn tile_for_image(image: ImageId) -> Option<AtlasTile> {
    REGISTRY.with_borrow(|registry| {
        registry.by_image.get(&image).map(|&index| AtlasTile {
            texture_id: AtlasTextureId {
                index: MARKER_TEXTURE,
                kind: AtlasTextureKind::Polychrome,
            },
            tile_id: TileId(index),
            padding: 0,
            bounds: Bounds {
                origin: point(DevicePixels(0), DevicePixels(0)),
                size: size(DevicePixels(1), DevicePixels(1)),
            },
        })
    })
}

pub(crate) fn from_tile(tile: &AtlasTile) -> Option<Marker> {
    if tile.texture_id.index != MARKER_TEXTURE {
        return None;
    }
    REGISTRY.with_borrow(|registry| {
        let slot = registry.slots.get(tile.tile_id.0 as usize)?;
        slot.live.as_ref().map(|(_, marker)| marker.clone())
    })
}

/// Frees the slots of `window` that the scene being drawn no longer references. GPUI only ever
/// replays primitives from the scene it last handed over, so those slots are unreachable.
pub(crate) fn collect_garbage(used: &HashSet<u32>) {
    REGISTRY.with_borrow_mut(|registry| {
        let Registry { slots, free, .. } = registry;
        let windows: HashSet<WindowId> = used
            .iter()
            .filter_map(|&index| Some(slots[index as usize].live.as_ref()?.0))
            .collect();
        for (index, slot) in slots.iter_mut().enumerate() {
            let index = index as u32;
            if let Some((window, _)) = &slot.live
                && windows.contains(window)
                && !used.contains(&index)
            {
                slot.live = None;
                free.push(index);
            }
        }
    });
}

/// Frees every slot of a window. While it is open its own frames do that.
pub(crate) fn window_closed(window: WindowId) {
    REGISTRY.with_borrow_mut(|Registry { slots, free, .. }| {
        for (index, slot) in slots.iter_mut().enumerate() {
            if slot.live.take_if(|(of, _)| *of == window).is_some() {
                free.push(index as u32);
            }
        }
    });
}

pub(crate) fn is_marker_texture(texture: AtlasTextureId) -> bool {
    texture.index == MARKER_TEXTURE
}

#[cfg(all(
    test,
    any(target_os = "macos", target_os = "windows", target_os = "linux"),
    feature = "test-support"
))]
mod tests {
    use super::*;
    use crate::{Transform, effect};
    use gpui::{Context, IntoElement, ParentElement as _, Render, div, prelude::*};

    struct Moved;

    impl Render for Moved {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let moved = effect(div().size_full()).transform(Transform::new().translate(1., 0.));
            div().size_full().child(moved)
        }
    }

    fn live(window: WindowId) -> usize {
        REGISTRY.with_borrow(|registry| {
            let live = registry.slots.iter().filter_map(|slot| slot.live.as_ref());
            live.filter(|(of, _)| *of == window).count()
        })
    }

    #[test]
    fn a_closed_window_leaves_no_markers() {
        let mut cx = crate::headless_app(Arc::new(()));
        let mut open = || {
            let bounds = size(gpui::px(100.), gpui::px(100.));
            let window = cx.open_window(bounds, |_, cx| cx.new(|_| Moved)).unwrap();
            cx.run_until_parked();
            window.window_id()
        };
        let [closed, other] = [open(), open()];
        let kept = live(other);
        assert!(live(closed) > 0 && kept > 0);
        window_closed(closed);
        assert_eq!((live(closed), live(other)), (0, kept));
    }
}

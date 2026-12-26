//! Parts of the cabin that are drawn flat and then put in place in 3D.

use super::camera::{Camera, around};
use crate::{Transform, prelude::*};
use gpui::{
    Bounds, BoxShadow, Corners, Div, Element, GlobalElementId, InspectorElementId, LayoutId,
    Position, RenderImage, Size, Style, canvas,
};
use std::{panic::Location, sync::Arc};

/// `[x, y, width, height]` in the cabin laid out flat.
pub(super) type Rect = [f32; 4];

/// How far shadows go past what casts them.
pub(super) const REACH: f32 = 16.;

/// Something in a plane. A cabin has thousands, so all but texts are painted without an element of
/// their own.
pub(super) enum Item {
    /// The part of a picture that shows, and where all of it would be.
    Picture(Rect, Rect, Arc<RenderImage>),
    /// The shadow of a box with round corners.
    Shadow(Rect, f32, BoxShadow),
    Element(Rect, AnyElement),
}

impl Item {
    fn rect(&self) -> Rect {
        match self {
            Self::Picture(rect, ..) | Self::Shadow(rect, ..) | Self::Element(rect, _) => *rect,
        }
    }
}

/// A part of the cabin's floor, or something that stands on it.
pub(super) struct Plane {
    pub rect: Rect,
    /// How it is lifted off the floor.
    pub local: Transform,
    pub blur: f32,
    pub items: Vec<Item>,
}

impl Plane {
    pub fn floor(rect: Rect, items: Vec<Item>) -> Self {
        Self {
            rect,
            local: Transform::new(),
            blur: 0.,
            items,
        }
    }

    /// Draws it in the stage. An effect loses what is outside of what scrolls or of the window
    /// before it moves the rest, so a plane wider than that `room` is cut at some of the `seams`.
    pub fn place(self, camera: &Camera, room: f32, seams: &[f32], stage: Div) -> Div {
        let [x, y, w, h] = self.rect;
        let matrix = camera.matrix().then(self.local);
        let mut items = self.items;
        let pieces = pieces(x, x + w, seams, room);
        let last = pieces.len() - 1;
        let pieces = pieces.into_iter().enumerate().map(|(i, [from, to])| {
            let items = if i == last {
                std::mem::take(&mut items)
            } else {
                let here = |item: &mut Item| {
                    let [x, _, w, _] = item.rect();
                    x + w / 2. < to
                };
                items.extract_if(.., here).collect()
            };
            Placed {
                size: size(px(to - from), px(h)),
                matrix: matrix.translate(from, y),
                blur: self.blur,
                child: Some(drawn([from, y], items).into_any_element()),
            }
        });
        stage.children(pieces)
    }
}

/// Cuts what goes from `from` to `to` into pieces that are no longer than `room`.
fn pieces(mut from: f32, to: f32, seams: &[f32], room: f32) -> Vec<[f32; 2]> {
    let mut pieces = Vec::new();
    let room = room.max(32.);
    while to - from > room {
        let fits = |seam: &&f32| **seam > from && **seam <= from + room;
        let end = seams.iter().rfind(fits).copied().unwrap_or(from + room);
        pieces.push([from, end]);
        from = end;
    }
    pieces.push([from, to]);
    pieces
}

/// The items in their order, from `origin`.
fn drawn([left, top]: [f32; 2], items: Vec<Item>) -> Div {
    let paint = |items: Vec<Item>| {
        let paint = move |bounds: Bounds<Pixels>, window: &mut Window| {
            let at = |[x, y, w, h]: Rect| {
                let corner = bounds.origin + point(px(x - left), px(y - top));
                Bounds::new(corner, size(px(w), px(h)))
            };
            for item in items {
                match item {
                    Item::Picture(shown, whole, image) => {
                        let (shown, whole) = (at(shown), at(whole));
                        // As with GPUI's own `img`, one that can't be painted is left out.
                        window
                            .paint_image(shown, whole, Corners::default(), image, 0, false)
                            .ok();
                    }
                    Item::Shadow(rect, radius, shadow) => {
                        window.paint_drop_shadows(at(rect), Corners::all(px(radius)), &[shadow]);
                    }
                    Item::Element(..) => {}
                }
            }
        };
        canvas(
            |_, _, _| {},
            move |bounds, _, window, _| paint(bounds, window),
        )
        .cover()
    };
    let mut all = div().relative().size_full();
    let mut run = Vec::new();
    for item in items {
        match item {
            Item::Element([x, y, w, h], element) => {
                if !run.is_empty() {
                    all = all.child(paint(std::mem::take(&mut run)));
                }
                all = all.child(
                    div()
                        .absolute()
                        .left(px(x - left))
                        .top(px(y - top))
                        .w(px(w))
                        .h(px(h))
                        .child(element),
                );
            }
            item => run.push(item),
        }
    }
    if run.is_empty() {
        all
    } else {
        all.child(paint(run))
    }
}

/// Covers the stage, and draws `child` where `matrix` puts it.
struct Placed {
    size: Size<Pixels>,
    matrix: Transform,
    blur: f32,
    child: Option<AnyElement>,
}

/// Moves `at` so that something `length` long and its shadows are between `from` and `to`, if they
/// fit.
fn within(at: f32, length: f32, from: f32, to: f32) -> f32 {
    let spare = ((to - from - length) / 2.).clamp(0., REACH);
    let (from, to) = (from + spare, to - spare);
    if at < from {
        from.ceil()
    } else if at + length > to {
        (to - length).floor().max(from.ceil())
    } else {
        at
    }
}

impl Element for Placed {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style {
            position: Position::Absolute,
            ..Style::default()
        };
        style.inset = gpui::Edges::all(px(0.).into());
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        stage: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        /// How far shadows and glows reach.
        const AROUND: f32 = 48.;
        let Some(child) = self.child.take() else {
            return;
        };
        let (w, h) = (f32::from(self.size.width), f32::from(self.size.height));
        let mask = window.content_mask().bounds - stage.origin;
        let seen = |(x, y)| <[f32; 2]>::from(self.matrix.apply(x, y).unwrap_or_default());
        let shown = around([(0., 0.), (w, 0.), (w, h), (0., h)].map(seen));
        if !shown.dilate(px(AROUND)).intersects(&mask) {
            return;
        }
        // It is laid out where it will be seen, and inside of what scrolls or the window.
        let [x, y] = seen((w / 2., h / 2.));
        let (from, to) = (
            mask.origin.map(f32::from),
            mask.bottom_right().map(f32::from),
        );
        let left = within((x - w / 2.).round(), w, from.x, to.x);
        let top = within((y - h / 2.).round(), h, from.y, to.y);
        let transform = Transform::new().translate(-left, -top).then(self.matrix);
        let mut child = effect(child)
            .origin(0., 0.)
            .blur(self.blur)
            .transform(transform)
            .into_any_element();
        let origin = stage.origin + point(px(left), px(top));
        child.prepaint_as_root(origin, self.size.map(Into::into), window, cx);
        self.child = Some(child);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(child) = &mut self.child {
            child.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_planes_are_cut_between_the_seats() {
        let seams = [30., 90., 150.];
        assert_eq!(pieces(0., 200., &seams, 500.), [[0., 200.]]);
        assert_eq!(pieces(0., 200., &seams, 110.), [[0., 90.], [90., 200.]]);
        assert_eq!(
            pieces(0., 100., &[], 40.),
            [[0., 40.], [40., 80.], [80., 100.]]
        );
        assert_eq!(pieces(0., 20., &seams, 0.), [[0., 20.]]);
    }

    #[test]
    fn a_plane_at_an_edge_is_laid_out_inside_it() {
        assert_eq!(within(20., 50., 0., 100.), 20.);
        assert_eq!(within(-10.5, 50., -2.5, 100.), 14.);
        assert_eq!(within(80., 50., 0., 100.5), 34.);
        assert_eq!(within(80., 90., 0., 100.), 5.);
        assert_eq!(within(80., 500., 0., 100.), 0.);
    }
}

//! `motion`'s `layout`: a box that glides to its new size and place whenever its layout changes.

use crate::{
    Transform, effect,
    motion::{Animatable as _, Ease, Transition, animated_from},
};
use gpui::{
    AnyElement, App, Bounds, ContentMask, Element, ElementId, Entity, GlobalElementId,
    InspectorElementId, LayoutId, Pixels, Point, Size, Window, canvas, point, prelude::*, px, size,
};

/// `motion`'s layout transition for elements that have none of their own.
const APART: Transition = Transition::tween(0.45, Ease(0.4, 0., 0.1, 1.));

/// The box a moving element shows itself in, and how it got there.
#[derive(Default)]
struct Trip {
    /// Boxes are `x, y, width, height` in the window.
    from: [f32; 4],
    to: [f32; 4],
    at: [f32; 4],
    count: usize,
    view: Size<Pixels>,
    /// Whether the content makes its own way, and where from. Only the first two edges matter.
    apart: bool,
    content_from: [f32; 4],
    content_at: [f32; 4],
}

impl Trip {
    /// Sets off from where the box is now, at rest, as `motion` does. The first layout and one
    /// that a resized window caused are simply where it is.
    fn head(&mut self, to: [f32; 4], view: Size<Pixels>, apart: bool) {
        if self.view != view {
            *self = Self {
                from: to,
                to,
                at: to,
                count: 0,
                view,
                apart: false,
                content_from: to,
                content_at: to,
            };
        } else if self.to != to {
            self.from = self.at;
            self.content_from = self.content_at;
            self.to = to;
            self.count += 1;
            self.apart = apart;
        }
    }
}

/// `content` in a box whose surface stretches from the old box to the new one, while `content`
/// keeps its own size and stays in the box's top left corner, cut off at its edges.
///
/// `surface` draws the empty box in place of `content`'s own background and border, and is given
/// its size and the transform to show it with.
pub(crate) fn morph(
    id: impl Into<ElementId>,
    transition: Transition,
    content: impl IntoElement,
    surface: impl FnOnce(Size<Pixels>, Transform) -> AnyElement + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Morph {
    Morph {
        trip: window.use_keyed_state(id, cx, |_, _| Trip::default()),
        transition,
        border: 0.,
        apart: false,
        content: content.into_any_element(),
        surface: Some(Box::new(surface)),
    }
}

pub(crate) struct Morph {
    trip: Entity<Trip>,
    transition: Transition,
    border: f32,
    apart: bool,
    content: AnyElement,
    surface: Option<Surface>,
}

impl Morph {
    /// The width of the border, which `content` is cut off inside of.
    pub fn border(mut self, width: f32) -> Self {
        self.border = width;
        self
    }

    /// Says whether a transform is moving the box too. When its layout changes during that,
    /// `motion` doesn't tie the content to the box, and it follows on a curve of its own.
    pub fn apart(mut self, apart: bool) -> Self {
        self.apart = apart;
        self
    }
}

type Surface = Box<dyn FnOnce(Size<Pixels>, Transform) -> AnyElement>;

/// How to show something laid out in `bounds` in the box `at` instead.
pub(crate) fn project(bounds: Bounds<Pixels>, at: Bounds<Pixels>) -> Transform {
    let offset = at.center() - bounds.center();
    let ratio = |at: Pixels, own: Pixels| if own > px(0.) { at / own } else { 1. };
    Transform::new()
        .translate(offset.x.into(), offset.y.into())
        .scale_xy(
            ratio(at.size.width, bounds.size.width),
            ratio(at.size.height, bounds.size.height),
        )
}

impl Element for Morph {
    type RequestLayoutState = ();
    type PrepaintState = Option<Placed>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.content.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let view = window.viewport_size();
        let to = [
            bounds.origin.x,
            bounds.origin.y,
            bounds.size.width,
            bounds.size.height,
        ]
        .map(f32::from);
        let (count, from, content_from) = self.trip.update(cx, |trip, _| {
            trip.head(to, view, self.apart);
            (
                trip.count,
                trip.from,
                trip.apart.then_some(trip.content_from),
            )
        });
        // `motion` runs these from 0 to 1000, which decides when the spring has settled. A new id
        // for each trip starts it at rest.
        let mut progress = |name, transition| {
            window.with_id(("morph", self.trip.entity_id()), |window| {
                animated_from((name, count), 0., 1000., transition, window, cx) / 1000.
            })
        };
        let at = match count {
            0 => to,
            _ => from.between(&to, progress("trip", self.transition)),
        };
        let content_at = match content_from {
            Some(from) => from.between(&to, progress("content", APART)),
            None => at,
        };
        self.trip.update(cx, |trip, _| {
            trip.at = at;
            trip.content_at = content_at;
        });
        let [x, y, width, height] = at;
        // A spring that overshoots must not turn the box inside out.
        let at = Bounds::new(
            point(px(x), px(y)),
            size(px(width.max(0.)), px(height.max(0.))),
        );
        let mut surface = self.surface.take()?(bounds.size, project(bounds, at));
        surface.prepaint_as_root(bounds.origin, bounds.size.map(Into::into), window, cx);
        // The border is stretched with the surface.
        let border = |at: Pixels, own: Pixels| px(self.border) * (at / own.max(px(1.)));
        let (x, y) = (
            border(at.size.width, bounds.size.width),
            border(at.size.height, bounds.size.height),
        );
        let inside = Bounds::new(
            at.origin + point(x, y),
            size(at.size.width - x * 2., at.size.height - y * 2.),
        );
        let shift = point(px(content_at[0]), px(content_at[1])) - bounds.origin;
        let offset = window.element_offset() + shift;
        let mask = Some(ContentMask { bounds: inside });
        let mut content = std::mem::replace(&mut self.content, gpui::Empty.into_any_element());
        let resting = at == bounds && shift == Point::default();
        if resting {
            window.with_content_mask(mask, |window| content.prepaint(window, cx));
        } else {
            // A mask would cut views before they are blurred, and the panel cuts them after.
            let clipped = canvas(
                move |_, window, cx| {
                    window.with_content_mask(mask, |window| {
                        window.with_absolute_element_offset(offset, |window| {
                            content.prepaint(window, cx)
                        })
                    });
                    content
                },
                |_, mut content, window, cx| content.paint(window, cx),
            )
            .size_full();
            content = effect(clipped).clip().into_any_element();
            content.prepaint_as_root(inside.origin, inside.size.map(Into::into), window, cx);
        }
        Some(Placed {
            surface,
            content,
            mask: mask.filter(|_| resting),
        })
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        placed: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(placed) = placed {
            placed.surface.paint(window, cx);
            window.with_content_mask(placed.mask.take(), |window| {
                placed.content.paint(window, cx)
            });
        }
    }
}

pub(crate) struct Placed {
    surface: AnyElement,
    content: AnyElement,
    mask: Option<ContentMask<Pixels>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trip_sets_off_from_where_the_last_was_interrupted() {
        let view = size(px(100.), px(100.));
        let mut trip = Trip::default();
        trip.head([0., 60., 10., 40.], view, false);
        assert_eq!((trip.count, trip.at), (0, [0., 60., 10., 40.]));
        trip.head([0., 20., 10., 80.], view, false);
        assert_eq!((trip.count, trip.from), (1, [0., 60., 10., 40.]));
        trip.at = [0., 40., 10., 60.];
        trip.head([0., 60., 10., 40.], view, false);
        assert_eq!((trip.count, trip.from), (2, [0., 40., 10., 60.]));
        trip.head([0., 160., 10., 40.], size(px(100.), px(200.)), false);
        assert_eq!((trip.count, trip.at), (0, [0., 160., 10., 40.]));
    }

    #[test]
    fn projecting_maps_one_box_onto_the_other() {
        let boxed = |x, y, w, h| Bounds::new(point(px(x), px(y)), size(px(w), px(h)));
        let (own, at) = (boxed(10., 100., 40., 80.), boxed(20., 60., 20., 120.));
        let transform = project(own, at);
        let center = own.center();
        let shown = |x: Pixels, y: Pixels| {
            let (x, y) = transform
                .apply((x - center.x).into(), (y - center.y).into())
                .expect("a flat transform");
            point(center.x + px(x), center.y + px(y))
        };
        assert_eq!(shown(own.left(), own.top()), at.origin);
        assert_eq!(shown(own.right(), own.bottom()), at.bottom_right());
    }
}

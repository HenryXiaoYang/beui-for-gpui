//! `motion`'s `layout="position"` for the items of a list, and `popLayout` for those that leave.
//! They glide when the list changes, and not when it scrolls or the window is resized. For what moves by
//! rules of its own there is [`shifted`].

// Each component uses only some of this.
#![cfg_attr(not(feature = "all"), allow(dead_code))]

use crate::{Transform, prelude::*};
use gpui::{
    Bounds, Element, Entity, GlobalElementId, InspectorElementId, LayoutId, Point, Position, Style,
};
use std::{collections::HashMap, panic::Location};

/// Where the items are in their list. Keep it in keyed state.
#[derive(Default)]
pub(crate) struct Places {
    list: Bounds<Pixels>,
    /// The window was resized since the last frame, which nothing glides for.
    resized: bool,
    items: HashMap<SharedString, Place>,
}

#[derive(Clone, Copy)]
struct Place {
    from: [f32; 2],
    home: [f32; 2],
    at: [f32; 2],
    width: Pixels,
    trips: usize,
    seen: bool,
}

impl Places {
    /// Goes first in the list, before its items.
    pub(crate) fn probe(this: &Entity<Self>) -> impl IntoElement + use<> {
        let this = this.clone();
        gpui::canvas(
            move |bounds, _, cx| this.update(cx, |this, _| this.begin(bounds)),
            |_, _, _, _| {},
        )
        .cover()
    }

    fn begin(&mut self, list: Bounds<Pixels>) {
        let before = std::mem::replace(&mut self.list, list);
        self.resized = before.size.width != list.size.width;
        self.items.retain(|_, item| std::mem::take(&mut item.seen));
        // A list that is centred moves as it grows, which its items glide along with. One that
        // only moves was scrolled.
        if before.size.height != list.size.height {
            let by = list.origin - before.origin;
            for item in self.items.values_mut() {
                for place in [&mut item.from, &mut item.home, &mut item.at] {
                    place[0] -= f32::from(by.x);
                    place[1] -= f32::from(by.y);
                }
            }
        }
    }

    /// Which trip a item is on, now that the layout puts it at `home`.
    fn settle(&mut self, key: &SharedString, home: [f32; 2], width: Pixels) -> usize {
        let resized = self.resized;
        let item = self.items.entry(key.clone()).or_insert(Place {
            from: home,
            home,
            at: home,
            width,
            trips: 0,
            seen: true,
        });
        let moved = (0..2).any(|axis| (item.home[axis] - home[axis]).abs() >= 0.5);
        if moved && resized {
            (item.from, item.at) = (home, home);
        } else if moved {
            item.from = item.at;
            item.trips += 1;
        }
        (item.home, item.width, item.seen) = (home, width, true);
        item.trips
    }

    fn travel(&mut self, key: &SharedString, t: f32) -> [f32; 2] {
        let Some(item) = self.items.get_mut(key) else {
            return [0.; 2];
        };
        item.at = [0, 1].map(|axis| item.from[axis] + (item.home[axis] - item.from[axis]) * t);
        item.at
    }
}

/// The whole pixels that GPUI draws the box `at` on, given as x, y, width and height in the window,
/// and the transform around its top left corner that brings it from there to `at`.
///
/// GPUI rounds every picture and box to whole pixels, so one that moves or grows slowly shakes.
/// A picture needs the box's `aspect_ratio` too, or GPUI makes it as high as its file says.
pub(crate) fn exactly(at: [f32; 4], window: &Window) -> ([f32; 4], Transform) {
    let scale = window.scale_factor();
    let [x, y, width, height] = at;
    let round = |edge: f32| (edge * scale).round() / scale;
    let (left, top) = (round(x), round(y));
    // The longer side follows from the shorter one. That keeps the proportions so close that a
    // picture which fits `at` isn't rounded again inside.
    let (across, down) = if width < height {
        let across = round(width);
        (
            across,
            round(across * height / width.max(f32::MIN_POSITIVE)),
        )
    } else {
        let down = round(height);
        (round(down * width / height.max(f32::MIN_POSITIVE)), down)
    };
    let grown = |to: f32, from: f32| if from > 0. { to / from } else { 1. };
    let rest = Transform::new()
        .translate(x - left, y - top)
        .scale_xy(grown(width, across), grown(height, down));
    ([left, top, across, down], rest)
}

/// Shows `child` away from where the layout puts it, by what `offset` makes of that place. The pointer
/// finds it there too, unlike what a [`Transform`](crate::Transform) moves.
pub(crate) fn shifted(
    child: impl IntoElement,
    offset: impl Fn(Bounds<Pixels>, &mut Window, &mut App) -> Point<Pixels> + 'static,
) -> impl IntoElement {
    Shifted {
        child: child.into_any_element(),
        offset,
    }
}

struct Shifted<F> {
    child: AnyElement,
    offset: F,
}

impl<F> Element for Shifted<F>
where
    F: Fn(Bounds<Pixels>, &mut Window, &mut App) -> Point<Pixels> + 'static,
{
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
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let offset = (self.offset)(bounds, window, cx);
        window.with_element_offset(offset, |window| self.child.prepaint(window, cx));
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
        self.child.paint(window, cx);
    }
}

/// An item that glides to where the layout puts it. New ones are there at once. One that isn't
/// `present` takes no room and stays where it was while it leaves.
pub(crate) fn placed(
    child: impl IntoElement,
    places: &Entity<Places>,
    key: SharedString,
    present: bool,
) -> Placed {
    Placed {
        child: child.into_any_element(),
        places: places.clone(),
        key,
        present,
    }
}

pub(crate) struct Placed {
    child: AnyElement,
    places: Entity<Places>,
    key: SharedString,
    present: bool,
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
        if self.present {
            return (self.child.request_layout(window, cx), ());
        }
        let style = Style {
            position: Position::Absolute,
            ..Style::default()
        };
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let origin = self.places.read(cx).list.origin;
        if !self.present {
            let place = self.places.update(cx, |places, _| {
                let place = places.items.get_mut(&self.key)?;
                place.seen = true;
                Some(*place)
            });
            if let Some(Place { at, width, .. }) = place {
                let at = origin + point(px(at[0]), px(at[1]));
                let space = size(width.into(), gpui::AvailableSpace::MaxContent);
                self.child.prepaint_as_root(at, space, window, cx);
            }
            return;
        }
        let home = bounds.origin - origin;
        let home = [home.x, home.y].map(f32::from);
        let trip = self.places.update(cx, |places, _| {
            places.settle(&self.key, home, bounds.size.width)
        });
        let transition = if motion::reduced_motion(cx) {
            Transition::NONE
        } else {
            motion::SPRING_LAYOUT_FROM_REST
        };
        let start = if trip == 0 { 1. } else { 0. };
        let t = window.with_id(self.key.clone(), |window| {
            animated_from(("trip", trip), start, 1., transition, window, cx)
        });
        let at = self
            .places
            .update(cx, |places, _| places.travel(&self.key, t));
        let off = point(px(at[0] - home[0]), px(at[1] - home[1]));
        window.with_element_offset(off, |window| self.child.prepaint(window, cx));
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
        if self.present || self.places.read(cx).items.contains_key(&self.key) {
            self.child.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::window;
    use gpui::TestAppContext;

    fn list(y: f32, width: f32, height: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(0.), px(y)), size(px(width), px(height)))
    }

    #[test]
    fn items_glide_when_the_list_changes_and_not_when_the_window_does() {
        let (mut places, key) = (Places::default(), SharedString::from("docs"));
        places.begin(list(0., 300., 32.));
        assert_eq!(places.settle(&key, [100., 0.], px(50.)), 0);
        // The page scrolls, which places in the list don't show.
        places.begin(list(-40., 300., 32.));
        assert_eq!(places.settle(&key, [100., 0.], px(50.)), 0);
        places.begin(list(-40., 300., 32.));
        assert_eq!(places.settle(&key, [60., 0.], px(50.)), 1);
        assert_eq!(places.travel(&key, 0.5), [80., 0.]);
        // Interrupted, it goes on from where it is.
        assert_eq!(places.settle(&key, [20., 0.], px(50.)), 2);
        assert_eq!(places.travel(&key, 0.), [80., 0.]);
        // A narrower window wraps it.
        places.begin(list(-40., 200., 32.));
        assert_eq!(places.settle(&key, [0., 36.], px(50.)), 2);
        assert_eq!(places.travel(&key, 0.5), [0., 36.]);
        // Two lists later without it, it is forgotten.
        places.begin(list(-40., 200., 32.));
        places.begin(list(-40., 200., 32.));
        assert!(places.items.is_empty());
    }

    #[test]
    fn items_glide_along_with_a_list_that_grows_in_the_middle_of_the_window() {
        let (mut places, key) = (Places::default(), SharedString::from("mon"));
        places.begin(list(60., 300., 200.));
        assert_eq!(places.settle(&key, [0., 40.], px(300.)), 0);
        places.begin(list(40., 300., 240.));
        assert_eq!(places.settle(&key, [0., 80.], px(300.)), 1);
        // In the window it was at 100, and will be at 120.
        assert_eq!(places.travel(&key, 0.), [0., 60.]);
        assert_eq!(places.travel(&key, 1.), [0., 80.]);
    }

    #[gpui::test]
    fn a_box_between_pixels_is_drawn_on_whole_ones_and_brought_back(cx: &mut TestAppContext) {
        let cx = window(None, |_, _| gpui::Empty, cx);
        cx.update(|window, _| {
            let close = |a: f32, b: f32| assert!((a - b).abs() < 1e-3, "{a} {b}");
            for step in 0..40 {
                let nudge = step as f32 * 0.07;
                let at = [10. + nudge, 20. - nudge, 100. + nudge, 50. - nudge];
                let ([x, y, width, height], rest) = exactly(at, window);
                for edge in [x, y, x + width, y + height] {
                    let edge = edge * window.scale_factor();
                    close(edge, edge.round());
                }
                let far = rest.apply(width, height).unwrap();
                close(x + rest.apply(0., 0.).unwrap().0, at[0]);
                close(x + far.0, at[0] + at[2]);
                close(y + far.1, at[1] + at[3]);
                // What a picture that fits leaves free on each side.
                let (short, long) = (width.min(height), width.max(height));
                let free = (long - short * at[2].max(at[3]) / at[2].min(at[3])) / 2.;
                assert!(free.abs() * window.scale_factor() <= 0.251, "{free}");
            }
            let whole = [10., 20., 100., 50.];
            assert_eq!(exactly(whole, window), (whole, Transform::new()));
            assert_eq!(exactly([1.2, 0., 0., 0.], window).0[2..], [0., 0.]);
        });
    }
}

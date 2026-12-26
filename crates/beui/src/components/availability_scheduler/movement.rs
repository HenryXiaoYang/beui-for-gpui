//! `motion`'s `layout="position"` for rows, and `popLayout` for those that leave.

use crate::{Effect, prelude::*};
use gpui::{
    Bounds, Element, Entity, GlobalElementId, InspectorElementId, LayoutId, Position, Style,
};
use std::{collections::HashMap, panic::Location};

/// Where rows are in their list.
#[derive(Default)]
pub(super) struct Places {
    list: Bounds<Pixels>,
    /// The window was resized since the last frame, which nothing glides for.
    resized: bool,
    rows: HashMap<SharedString, Place>,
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
    /// Goes first in the list, before its rows.
    pub fn probe(this: &Entity<Self>) -> impl IntoElement + use<> {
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
        self.rows.retain(|_, row| std::mem::take(&mut row.seen));
        // A list that is centred moves as it grows, which its rows glide along with. One that
        // only moves was scrolled.
        if before.size.height != list.size.height {
            let by = list.origin - before.origin;
            for row in self.rows.values_mut() {
                for place in [&mut row.from, &mut row.home, &mut row.at] {
                    place[0] -= f32::from(by.x);
                    place[1] -= f32::from(by.y);
                }
            }
        }
    }

    /// Which trip a row is on, now that the layout puts it at `home`.
    fn settle(&mut self, key: &SharedString, home: [f32; 2], width: Pixels) -> usize {
        let resized = self.resized;
        let row = self.rows.entry(key.clone()).or_insert(Place {
            from: home,
            home,
            at: home,
            width,
            trips: 0,
            seen: true,
        });
        let moved = (0..2).any(|axis| (row.home[axis] - home[axis]).abs() >= 0.5);
        if moved && resized {
            (row.from, row.at) = (home, home);
        } else if moved {
            row.from = row.at;
            row.trips += 1;
        }
        (row.home, row.width, row.seen) = (home, width, true);
        row.trips
    }

    fn travel(&mut self, key: &SharedString, t: f32) -> [f32; 2] {
        let Some(row) = self.rows.get_mut(key) else {
            return [0.; 2];
        };
        row.at = [0, 1].map(|axis| row.from[axis] + (row.home[axis] - row.from[axis]) * t);
        row.at
    }
}

/// A row that glides to where the layout puts it, or stays where it was while it leaves.
pub(super) fn placed(
    child: Effect,
    places: &Entity<Places>,
    key: SharedString,
    present: bool,
    reduce: bool,
) -> Placed {
    Placed {
        child: div()
            .id(key.clone())
            .max_w_full()
            .min_w_0()
            .child(child)
            .into_any_element(),
        places: places.clone(),
        key,
        present,
        reduce,
    }
}

pub(super) struct Placed {
    child: AnyElement,
    places: Entity<Places>,
    key: SharedString,
    present: bool,
    reduce: bool,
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
                let place = places.rows.get_mut(&self.key)?;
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
        let transition = if self.reduce {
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
        if self.present || self.places.read(cx).rows.contains_key(&self.key) {
            self.child.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(y: f32, height: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(0.), px(y)), size(px(300.), px(height)))
    }

    #[test]
    fn rows_glide_along_with_a_list_that_grows_in_the_middle_of_the_window() {
        let (mut places, key) = (Places::default(), SharedString::from("mon"));
        places.begin(list(100., 200.));
        assert_eq!(places.settle(&key, [0., 40.], px(300.)), 0);
        // The page scrolls.
        places.begin(list(60., 200.));
        assert_eq!(places.settle(&key, [0., 40.], px(300.)), 0);
        places.begin(list(40., 240.));
        assert_eq!(places.settle(&key, [0., 80.], px(300.)), 1);
        // In the window it was at 100, and will be at 120.
        assert_eq!(places.travel(&key, 0.), [0., 60.]);
        assert_eq!(places.travel(&key, 1.), [0., 80.]);
    }
}

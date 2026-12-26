//! `motion`'s `layout="position"` for rows.

use crate::prelude::*;
use gpui::{Bounds, Element, Entity, GlobalElementId, InspectorElementId, LayoutId};
use std::{collections::HashMap, panic::Location};

/// How far down the rows are in their list.
#[derive(Default)]
pub(super) struct Places {
    top: f32,
    rows: HashMap<SharedString, Place>,
}

struct Place {
    from: f32,
    home: f32,
    at: f32,
    trips: usize,
    seen: bool,
}

impl Places {
    /// Goes first in the list, before its rows.
    pub fn probe(this: &Entity<Self>) -> impl IntoElement + use<> {
        let this = this.clone();
        gpui::canvas(
            move |bounds, _, cx| this.update(cx, |this, _| this.begin(bounds.top().into())),
            |_, _, _, _| {},
        )
        .cover()
    }

    fn begin(&mut self, top: f32) {
        self.top = top;
        self.rows.retain(|_, row| std::mem::take(&mut row.seen));
    }

    /// Which trip a row is on, now that the layout puts it at `home`.
    fn settle(&mut self, key: &SharedString, home: f32) -> usize {
        let row = self.rows.entry(key.clone()).or_insert(Place {
            from: home,
            home,
            at: home,
            trips: 0,
            seen: true,
        });
        if (row.home - home).abs() >= 0.5 {
            row.from = row.at;
            row.trips += 1;
        }
        (row.home, row.seen) = (home, true);
        row.trips
    }

    fn travel(&mut self, key: &SharedString, t: f32) -> f32 {
        let Some(row) = self.rows.get_mut(key) else {
            return 0.;
        };
        row.at = row.from + (row.home - row.from) * t;
        row.at
    }
}

/// A row that glides to where the layout puts it. New ones are there at once.
pub(super) struct Placed {
    pub child: AnyElement,
    pub places: Entity<Places>,
    pub key: SharedString,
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
        let home = f32::from(bounds.top()) - self.places.read(cx).top;
        let trip = self
            .places
            .update(cx, |places, _| places.settle(&self.key, home));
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
        window.with_element_offset(point(px(0.), px(at - home)), |window| {
            self.child.prepaint(window, cx)
        });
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_glide_when_the_tree_changes_and_not_when_it_scrolls() {
        let (mut places, key) = (Places::default(), SharedString::from("a"));
        places.begin(10.);
        assert_eq!(places.settle(&key, 40.), 0);
        places.begin(-50.);
        assert_eq!(places.settle(&key, 40.), 0);
        places.begin(-50.);
        assert_eq!(places.settle(&key, 80.), 1);
        assert_eq!(places.travel(&key, 0.5), 60.);
        assert_eq!(places.settle(&key, 20.), 2);
        assert_eq!(places.travel(&key, 0.), 60.);
    }
}

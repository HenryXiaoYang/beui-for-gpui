//! `motion`'s `layout="position"` for steps that wrap, and `popLayout` for those that leave.

use crate::{Effect, prelude::*};
use gpui::{
    Bounds, Element, Entity, GlobalElementId, InspectorElementId, LayoutId, Position, Style,
};
use std::{collections::HashMap, panic::Location};

/// Where the steps are in their list.
#[derive(Default)]
pub(super) struct Places {
    list: Bounds<Pixels>,
    /// The window was resized since the last frame, which nothing glides for.
    resized: bool,
    steps: HashMap<SharedString, Place>,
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
    /// Goes first in the list, before its steps.
    pub fn probe(this: &Entity<Self>) -> impl IntoElement + use<> {
        let this = this.clone();
        gpui::canvas(
            move |bounds, _, cx| this.update(cx, |this, _| this.begin(bounds)),
            |_, _, _, _| {},
        )
        .cover()
    }

    fn begin(&mut self, list: Bounds<Pixels>) {
        self.resized = self.list.size.width != list.size.width;
        self.list = list;
        self.steps.retain(|_, step| std::mem::take(&mut step.seen));
    }

    /// Which trip a step is on, now that the layout puts it at `home`.
    fn settle(&mut self, key: &SharedString, home: [f32; 2], width: Pixels) -> usize {
        let resized = self.resized;
        let step = self.steps.entry(key.clone()).or_insert(Place {
            from: home,
            home,
            at: home,
            width,
            trips: 0,
            seen: true,
        });
        let moved = (0..2).any(|axis| (step.home[axis] - home[axis]).abs() >= 0.5);
        if moved && resized {
            (step.from, step.at) = (home, home);
        } else if moved {
            step.from = step.at;
            step.trips += 1;
        }
        (step.home, step.width, step.seen) = (home, width, true);
        step.trips
    }

    fn travel(&mut self, key: &SharedString, t: f32) -> [f32; 2] {
        let Some(step) = self.steps.get_mut(key) else {
            return [0.; 2];
        };
        step.at = [0, 1].map(|axis| step.from[axis] + (step.home[axis] - step.from[axis]) * t);
        step.at
    }
}

/// A step that glides to where the layout puts it, or stays where it was while it leaves.
pub(super) fn placed(
    child: Effect,
    places: &Entity<Places>,
    key: SharedString,
    present: bool,
    reduce: bool,
) -> Placed {
    Placed {
        child: div().max_w_full().min_w_0().child(child).into_any_element(),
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
                let place = places.steps.get_mut(&self.key)?;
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
        if self.present || self.places.read(cx).steps.contains_key(&self.key) {
            self.child.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(y: f32, width: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(0.), px(y)), size(px(width), px(32.)))
    }

    #[test]
    fn steps_glide_when_the_path_changes_and_not_when_the_window_does() {
        let (mut places, key) = (Places::default(), SharedString::from("docs"));
        places.begin(list(0., 300.));
        assert_eq!(places.settle(&key, [100., 0.], px(50.)), 0);
        // The page scrolls, which places in the list don't show.
        places.begin(list(-40., 300.));
        assert_eq!(places.settle(&key, [100., 0.], px(50.)), 0);
        places.begin(list(-40., 300.));
        assert_eq!(places.settle(&key, [60., 0.], px(50.)), 1);
        assert_eq!(places.travel(&key, 0.5), [80., 0.]);
        // A narrower window wraps it.
        places.begin(list(-40., 200.));
        assert_eq!(places.settle(&key, [0., 36.], px(50.)), 1);
        assert_eq!(places.travel(&key, 0.5), [0., 36.]);
        // Two lists later without it, it is forgotten.
        places.begin(list(-40., 200.));
        places.begin(list(-40., 200.));
        assert!(places.steps.is_empty());
    }
}

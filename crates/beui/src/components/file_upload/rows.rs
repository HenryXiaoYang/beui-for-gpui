//! `motion`'s `layout` for the items of a list.

use crate::{Effect, Transform, motion::Animatable as _, prelude::*};
use gpui::{Bounds, Element, Entity, GlobalElementId, InspectorElementId, LayoutId, Point};
use std::{collections::HashMap, panic::Location};

/// Where the rows of a list are drawn.
#[derive(Default)]
pub(super) struct Rows {
    root: Option<Bounds<Pixels>>,
    /// The component is as wide as its rows, rather than as wide as there is room.
    hugs: bool,
    rows: HashMap<SharedString, Row>,
}

/// Boxes are `x, y, width, height` in the window.
#[derive(Clone, Copy)]
struct Row {
    from: [f32; 4],
    to: [f32; 4],
    at: [f32; 4],
    leg: usize,
    seen: bool,
}

impl Rows {
    /// For a component that is as wide as its rows, as an avatar group is.
    #[allow(dead_code)]
    pub fn hugging() -> Self {
        Self {
            hugs: true,
            ..Self::default()
        }
    }

    /// Goes first in the component, before its rows.
    pub fn probe(this: &Entity<Self>) -> impl IntoElement + use<> {
        let this = this.clone();
        gpui::canvas(
            move |bounds, _, cx| this.update(cx, |this, _| this.begin(bounds)),
            |_, _, _, _| {},
        )
        .cover()
    }

    fn begin(&mut self, root: Bounds<Pixels>) {
        let before = self.root.replace(root).unwrap_or(root);
        self.rows.retain(|_, row| std::mem::take(&mut row.seen));
        if before.size.width != root.size.width && !self.hugs {
            // `motion` doesn't animate what resizing a window does.
            self.rows.clear();
        } else if before.size == root.size {
            // Scrolling takes the rows along.
            let by = root.origin - before.origin;
            for row in self.rows.values_mut() {
                for place in [&mut row.from, &mut row.to, &mut row.at] {
                    place[0] += f32::from(by.x);
                    place[1] += f32::from(by.y);
                }
            }
        }
    }

    /// The trip a row is on, now that the layout puts it at `to`.
    fn head(&mut self, key: &SharedString, to: [f32; 4]) -> usize {
        let row = self.rows.entry(key.clone()).or_insert(Row {
            from: to,
            to,
            at: to,
            leg: 0,
            seen: true,
        });
        row.seen = true;
        if row.to.distance(&to) >= 0.5 {
            row.from = row.at;
            row.leg += 1;
        }
        row.to = to;
        row.leg
    }

    fn travel(&mut self, key: &SharedString, progress: f32) -> [f32; 4] {
        let Some(row) = self.rows.get_mut(key) else {
            return [0.; 4];
        };
        row.at = row.from.between(&row.to, progress);
        row.at
    }
}

/// Shows a box that the layout puts at `from` in the place and size of `to`.
pub(super) fn between(from: [f32; 4], to: [f32; 4]) -> Shift {
    if from[2] <= 0. || from[3] <= 0. {
        return Shift::default();
    }
    let center = |edge: usize| to[edge] + to[edge + 2] / 2. - from[edge] - from[edge + 2] / 2.;
    Shift {
        by: [center(0), center(1)],
        scale: [to[2] / from[2], to[3] / from[3]],
    }
}

/// A move, and a scale around the middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Shift {
    by: [f32; 2],
    scale: [f32; 2],
}

impl Default for Shift {
    fn default() -> Self {
        Self::new(0., 1.)
    }
}

impl Shift {
    pub fn new(y: f32, scale: f32) -> Self {
        Self {
            by: [0., y],
            scale: [scale; 2],
        }
    }

    /// Both, with `self` around `inner`.
    fn around(self, inner: Self) -> Self {
        Self {
            by: [0, 1].map(|axis| self.by[axis] + self.scale[axis] * inner.by[axis]),
            scale: [0, 1].map(|axis| self.scale[axis] * inner.scale[axis]),
        }
    }

    pub fn transform(self) -> Transform {
        Transform::new()
            .translate(self.by[0], self.by[1])
            .scale_xy(self.scale[0], self.scale[1])
    }
}

pub(super) fn edges(bounds: Bounds<Pixels>) -> [f32; 4] {
    let Bounds { origin, size } = bounds;
    [origin.x, origin.y, size.width, size.height].map(f32::from)
}

/// A row that glides from where it was to where the layout puts it, and is squeezed into the size
/// it had, all at once with `own`.
pub(super) struct Gliding {
    child: Option<Effect>,
    rows: Option<Entity<Rows>>,
    key: SharedString,
    transition: Transition,
    own: Shift,
    /// How far the layout is moved, in whole device pixels.
    offset: Point<Pixels>,
    /// Whether `own` waits while the row glides.
    or: bool,
}

/// `rows` is `None` to stand still.
pub(super) fn gliding(
    child: Effect,
    rows: Option<Entity<Rows>>,
    key: &SharedString,
    transition: Transition,
    own: Shift,
) -> Gliding {
    Gliding {
        child: Some(child),
        rows,
        key: key.clone(),
        transition,
        own,
        offset: Point::default(),
        or: false,
    }
}

impl Gliding {
    /// Drops the row's own transform while it glides, which `motion` does with one that is written
    /// as a CSS string.
    pub fn or_own(mut self) -> Self {
        self.or = true;
        self
    }
}

impl Element for Gliding {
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
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        match &mut self.child {
            Some(child) => child.request_layout(id, inspector, window, cx),
            None => (window.request_layout(Default::default(), None, cx), ()),
        }
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let mut shift = self.own;
        if let Some(rows) = &self.rows {
            let to = edges(bounds);
            let leg = rows.update(cx, |rows, _| rows.head(&self.key, to));
            let progress = if leg == 0 {
                1.
            } else {
                // `motion` runs these from 0 to 1000, which decides when a spring has settled.
                let id = ("leg", leg);
                window.with_id(self.key.clone(), |window| {
                    animated_from(id, 0., 1000., self.transition, window, cx) / 1000.
                })
            };
            let at = rows.update(cx, |rows, _| rows.travel(&self.key, progress));
            if at != to {
                let glide = between(to, at);
                shift = if self.or {
                    glide
                } else {
                    glide.around(self.own)
                };
            }
        }
        // The row really moves, so that tooltips and the pointer find it. Only what is left of a
        // pixel, and the scale, are for show.
        let scale = window.scale_factor();
        let whole = shift.by.map(|by| (by * scale).round() / scale);
        shift.by = [0, 1].map(|axis| shift.by[axis] - whole[axis]);
        self.offset = point(px(whole[0]), px(whole[1]));
        self.child = self
            .child
            .take()
            .map(|child| child.transform(shift.transform()));
        if let Some(child) = &mut self.child {
            window.with_element_offset(self.offset, |window| {
                child.prepaint(id, inspector, bounds + self.offset, &mut (), window, cx)
            });
        }
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(child) = &mut self.child {
            child.paint(
                id,
                inspector,
                bounds + self.offset,
                &mut (),
                &mut (),
                window,
                cx,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root(y: f32, height: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(0.), px(y)), size(px(100.), px(height)))
    }

    #[test]
    fn rows_glide_when_the_list_changes_and_not_when_it_scrolls() {
        let (mut rows, key) = (Rows::default(), SharedString::from("a"));
        rows.begin(root(0., 100.));
        assert_eq!(rows.head(&key, [0., 50., 100., 20.]), 0);
        rows.begin(root(-30., 100.));
        assert_eq!(rows.head(&key, [0., 20., 100., 20.]), 0);
        // A row above it goes, in a list that is centred in the window.
        rows.begin(root(-15., 70.));
        assert_eq!(rows.head(&key, [0., 5., 100., 20.]), 1);
        assert_eq!(rows.travel(&key, 0.5), [0., 12.5, 100., 20.]);
        // Interrupted, it sets off from where it is.
        rows.begin(root(-15., 60.));
        assert_eq!(rows.head(&key, [0., -5., 100., 20.]), 2);
        assert_eq!(rows.travel(&key, 0.), [0., 12.5, 100., 20.]);
    }

    #[test]
    fn rows_that_are_gone_are_forgotten() {
        let (mut rows, key) = (Rows::default(), SharedString::from("a"));
        rows.begin(root(0., 100.));
        rows.head(&key, [0., 50., 100., 20.]);
        rows.begin(root(0., 80.));
        rows.begin(root(0., 80.));
        assert_eq!(rows.head(&key, [0., 0., 100., 20.]), 0);
    }
}

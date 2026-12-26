//! Lays the toasts of a stack out, and moves them when the stack changes around them.

use super::{ENTER_TIME, State, toast::ToastId};
use crate::prelude::*;
use gpui::{
    AvailableSpace, Bounds, Element, Entity, GlobalElementId, InspectorElementId, LayoutId,
    MouseDownEvent, Point, Size, Style,
};
use std::{collections::HashMap, panic::Location};

pub(super) struct Row {
    pub id: ToastId,
    /// It has left the column, and stays where it was while it fades.
    pub leaving: bool,
    /// How far it has been dragged.
    pub slide: [f32; 2],
    pub element: AnyElement,
}

/// Where the toasts were in the last frame.
#[derive(Default)]
pub(super) struct Places {
    origin: Point<Pixels>,
    toasts: HashMap<ToastId, Place>,
    /// What is in the column and how large it is. Only a change of this moves toasts smoothly:
    /// scrolling and resizing the window don't.
    arrangement: Vec<(ToastId, bool, Size<Pixels>)>,
    window: Size<Pixels>,
}

#[derive(Clone, Copy, Default)]
struct Place {
    at: Point<Pixels>,
    /// How far from there it was drawn as its last move began, and when that was.
    moving: Option<(Point<Pixels>, f64)>,
    /// Where it left the column, from the column's top left corner.
    pinned: Option<Point<Pixels>>,
}

impl Place {
    fn offset(&self, now: f64) -> Option<Point<Pixels>> {
        let (from, since) = self.moving?;
        let t = (now - since) as f32 / ENTER_TIME;
        (t < 1.).then(|| from * (1. - Ease::OUT.at(t)))
    }
}

impl Places {
    /// Takes in where the toasts are now, and returns where to draw them and whether any moves.
    fn update(
        &mut self,
        origin: Point<Pixels>,
        window: Size<Pixels>,
        rows: &[(ToastId, bool, Size<Pixels>)],
        column: &[Point<Pixels>],
        animate: bool,
        now: f64,
    ) -> (Vec<Point<Pixels>>, bool) {
        let rearranged = self.arrangement != rows && self.window == window && animate;
        let mut toasts = HashMap::new();
        let mut moving = false;
        let drawn = rows
            .iter()
            .zip(column)
            .map(|((id, leaving, _), at)| {
                let last = self.toasts.get(id).copied();
                let pinned = leaving.then(|| match last {
                    Some(last) => last.pinned.unwrap_or(last.at - self.origin),
                    None => *at,
                });
                let mut place = Place {
                    at: origin + pinned.unwrap_or(*at),
                    moving: last.and_then(|last| last.moving),
                    pinned,
                };
                if let Some(last) = last.filter(|last| rearranged && last.at != place.at) {
                    let seen = last.at + last.offset(now).unwrap_or_default();
                    place.moving = Some((seen - place.at, now));
                }
                toasts.insert(id.clone(), place);
                let offset = place.offset(now);
                moving |= offset.is_some();
                place.at + offset.unwrap_or_default()
            })
            .collect();
        *self = Self {
            origin,
            toasts,
            arrangement: rows.to_vec(),
            window,
        };
        (drawn, moving)
    }
}

/// Where the toasts of a column go in it, and how high it is. The newest is first and at the
/// anchored edge. Those that are leaving take no room.
fn arrange(
    rows: &[(ToastId, bool, Size<Pixels>)],
    width: Pixels,
    gap: Pixels,
    from_bottom: bool,
    along: f32,
) -> (Vec<Point<Pixels>>, Pixels) {
    let mut end = px(0.);
    let mut starts = Vec::with_capacity(rows.len());
    for (_, leaving, size) in rows {
        starts.push(end);
        if !leaving {
            end += size.height + gap;
        }
    }
    let height = (end - gap).max(px(0.));
    let places = rows
        .iter()
        .zip(starts)
        .map(|((_, _, size), start)| {
            let y = if from_bottom {
                height - start - size.height
            } else {
                start
            };
            point((width - size.width) * along, y)
        })
        .collect();
    (places, height)
}

pub(super) struct Rows {
    pub rows: Vec<Row>,
    pub state: Entity<State>,
    pub width: Pixels,
    pub gap: Pixels,
    pub from_bottom: bool,
    pub along: f32,
}

type Arranged = (Vec<(ToastId, bool, Size<Pixels>)>, Vec<Point<Pixels>>);

impl Element for Rows {
    type RequestLayoutState = Arranged;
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
    ) -> (LayoutId, Arranged) {
        let space = size(
            AvailableSpace::Definite(self.width),
            AvailableSpace::MaxContent,
        );
        let rows: Vec<_> = self
            .rows
            .iter_mut()
            .map(|row| {
                let size = row.element.layout_as_root(space, window, cx);
                (row.id.clone(), row.leaving, size)
            })
            .collect();
        let (places, height) = arrange(&rows, self.width, self.gap, self.from_bottom, self.along);
        let style = Style {
            size: size(self.width.into(), height.into()),
            flex_shrink: 0.,
            ..Style::default()
        };
        (window.request_layout(style, [], cx), (rows, places))
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (rows, column): &mut Arranged,
        window: &mut Window,
        cx: &mut App,
    ) {
        let (now, animate) = (motion::now(cx), !motion::reduced_motion(cx));
        let viewport = window.viewport_size();
        let (places, moving) = self.state.update(cx, |state, _| {
            state
                .places
                .update(bounds.origin, viewport, rows, column, animate, now)
        });
        if moving {
            window.request_animation_frame();
        }
        for (row, at) in self.rows.iter_mut().zip(places) {
            let [x, y] = row.slide;
            row.element
                .prepaint_at(at + point(px(x), px(y)), window, cx);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (rows, _): &mut Arranged,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        for row in &mut self.rows {
            row.element.paint(window, cx);
        }
        if self.state.read(cx).tapped {
            // A tap anywhere else closes what a tap opened.
            let (state, rows) = (self.state.clone(), std::mem::take(rows));
            window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
                state.update(cx, |state, cx| {
                    let inside = rows.iter().any(|(id, _, size)| {
                        state.places.toasts.get(id).is_some_and(|place| {
                            Bounds::new(place.at, *size).contains(&event.position)
                        })
                    });
                    if phase.capture() && !inside {
                        state.tapped = false;
                        cx.notify();
                    }
                });
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &'static str, leaving: bool) -> (ToastId, bool, Size<Pixels>) {
        (id.into(), leaving, size(px(100.), px(36.)))
    }

    #[test]
    fn the_first_toast_is_at_the_anchored_edge() {
        let rows = [row("b", false), row("gone", true), row("a", false)];
        let (places, height) = arrange(&rows, px(360.), px(8.), true, 0.5);
        assert_eq!(height, px(80.));
        assert_eq!(places[0], point(px(130.), px(44.)));
        assert_eq!(places[2], point(px(130.), px(0.)));
        let (places, _) = arrange(&rows, px(360.), px(8.), false, 1.);
        assert_eq!(places[0], point(px(260.), px(0.)));
        assert_eq!(places[2], point(px(260.), px(44.)));
        assert_eq!(arrange(&[], px(360.), px(8.), true, 0.).1, px(0.));
    }

    /// The last toast of a stack leaves: the column shrinks to nothing at the bottom, and the
    /// toast slides there from where it was, as in Chrome.
    #[test]
    fn a_leaving_toast_moves_with_the_columns_corner() {
        let window = size(px(640.), px(480.));
        let mut places = Places::default();
        let mut step = |leaving, top: f32, now| {
            let rows = [row("a", leaving)];
            let origin = point(px(140.), px(top));
            let (drawn, _) = places.update(origin, window, &rows, &[Point::default()], true, now);
            drawn[0].y
        };
        assert_eq!(step(false, 420., 0.), px(420.));
        assert_eq!(step(true, 456., 1.), px(420.));
        let middle = step(true, 456., 1.016);
        assert!(middle > px(430.) && middle < px(440.), "{middle:?}");
        assert_eq!(step(true, 456., 1.3), px(456.));
    }

    #[test]
    fn scrolling_does_not_animate() {
        let window = size(px(640.), px(480.));
        let mut places = Places::default();
        for top in [400., 300.] {
            let origin = point(px(0.), px(top));
            let rows = [row("a", false)];
            let (drawn, moving) =
                places.update(origin, window, &rows, &[Point::default()], true, 0.);
            assert_eq!((drawn[0].y, moving), (px(top), false));
        }
    }
}

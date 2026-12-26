//! `motion`'s `layoutId` for a pill that glides between items of different places and sizes.

// Each component uses only some of this.
#![cfg_attr(not(feature = "all"), allow(dead_code))]

use crate::motion::{Animatable as _, Transition, animated_from, now};
use gpui::{
    AnyElement, App, Bounds, Canvas, ContentMask, ElementId, Entity, IntoElement, ParentElement,
    Pixels, Styled, Window, canvas, point, px, size,
};
use std::{cell::RefCell, rc::Rc};

/// A pill shared by the items of a container. In the active item put [`Glide::target`] where beUI
/// has its `motion` element, and build the container with [`Glide::fill`].
///
/// It is placed in the same frame its target is laid out, so it is right on the first frame, stays
/// on an item that moves or changes size, and glides only when the target's key changes. A change
/// halfway starts from where the pill is, at rest, as `motion`'s layout animations do. While no
/// target is shown there is no pill, and the next one appears in place.
pub(crate) fn glide(
    id: impl Into<ElementId>,
    transition: Transition,
    window: &mut Window,
    cx: &mut App,
) -> Glide {
    Glide {
        state: window.use_keyed_state(id, cx, |_, _| State::default()),
        transition,
        springs: false,
        over: None,
    }
}

pub(crate) struct Glide {
    state: Entity<State>,
    transition: Transition,
    springs: bool,
    over: Option<AnyElement>,
}

#[derive(Default)]
struct State {
    /// The target laid out this frame, in window coordinates.
    target: Option<(ElementId, Bounds<Pixels>)>,
    trip: Option<Trip>,
    springs: Option<Springs>,
}

/// One glide. Boxes are `x, y, width, height` inside the container, so scrolling and window
/// layout don't show as movement. `motion` goes by the page, where a pill whose row is moved by
/// something else leaves the row and comes back. beUI's Tabs try to prevent that with
/// `layoutRoot`, which doesn't work.
struct Trip {
    key: ElementId,
    count: usize,
    from: [f32; 4],
    at: [f32; 4],
}

impl Trip {
    fn new(key: ElementId, at: [f32; 4]) -> Self {
        Self {
            key,
            count: 0,
            from: at,
            at,
        }
    }

    fn retarget(&mut self, key: ElementId) {
        if self.key != key {
            self.key = key;
            self.count += 1;
            self.from = self.at;
        }
    }
}

/// Four values that each follow their target like `useSpring`. Those take over the exact speed of
/// what they interrupt, where [`animated`](crate::motion::animated) goes by the last frame, and set
/// off a frame after their target is set.
struct Springs {
    at: [f32; 4],
    speed: [f32; 4],
    /// Where they are heading, which `target` becomes on the first frame after `since`.
    goal: [f32; 4],
    target: [f32; 4],
    since: f64,
    now: f64,
}

impl Springs {
    fn new(at: [f32; 4], now: f64) -> Self {
        Self {
            at,
            speed: [0.; 4],
            goal: at,
            target: at,
            since: now,
            now,
        }
    }

    /// Moves on to `now`. Returns whether all have arrived.
    fn step(&mut self, target: [f32; 4], transition: Transition, now: f64) -> bool {
        let Transition::Spring {
            stiffness,
            damping,
            mass,
            ..
        } = transition
        else {
            *self = Self::new(target, now);
            return true;
        };
        // A spring that was not drawn for this long has long settled.
        let elapsed = (now - self.now).min(2.) as f32;
        let count = (elapsed / 0.002).ceil();
        for edge in 0..4 {
            let pull =
                |at: f32, speed: f32| (stiffness * (self.goal[edge] - at) - damping * speed) / mass;
            let (mut at, mut speed) = (self.at[edge], self.speed[edge]);
            for _ in 0..count as usize {
                let half = elapsed / count / 2.;
                let middle = speed + pull(at, speed) * half;
                speed += pull(at + speed * half, middle) * half * 2.;
                at += middle * half * 2.;
            }
            if speed.abs() <= 0.01 && (self.goal[edge] - at).abs() <= 0.005 {
                (at, speed) = (self.goal[edge], 0.);
            }
            (self.at[edge], self.speed[edge]) = (at, speed);
        }
        self.now = now;
        if self.target != target {
            self.target = target;
            self.since = now;
        }
        if now > self.since {
            self.goal = target;
        }
        self.at == target && self.speed == [0.; 4]
    }
}

impl Glide {
    /// Moves each edge on its own spring, which keeps its speed when interrupted and also runs when
    /// the target changes size: a `useSpring` per edge instead of a `layoutId`.
    pub(crate) fn springs(mut self) -> Self {
        self.springs = true;
        self
    }

    /// A layer over the items that shows only inside the pill, laid out to fill the container.
    pub(crate) fn over(mut self, layer: impl IntoElement) -> Self {
        self.over = Some(layer.into_any_element());
        self
    }

    /// Goes in the active item, which must be positioned (`relative()`), and stands where the pill
    /// comes to rest: the whole item unless styled otherwise.
    pub(crate) fn target(&self, key: impl Into<ElementId>) -> Canvas<()> {
        let (state, key) = (self.state.clone(), key.into());
        canvas(
            move |bounds, _, cx| state.update(cx, |state, _| state.target = Some((key, bounds))),
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0()
    }

    /// Adds `pill`, which should fill its parent, and `items` over it to `container`, which must
    /// be positioned.
    pub(crate) fn fill<E: ParentElement>(
        self,
        container: E,
        pill: impl IntoElement,
        items: impl IntoIterator<Item = AnyElement>,
    ) -> E {
        let Self {
            state,
            transition,
            springs,
            mut over,
        } = self;
        let mut pill = pill.into_any_element();
        // The pill can only be placed after the items, but has to be painted before them.
        let placed = Rc::new(RefCell::new(None::<AnyElement>));
        let below = placed.clone();
        container
            .child(
                canvas(
                    |_, _, _| {},
                    move |_, _, window, cx| {
                        if let Some(mut pill) = below.take() {
                            pill.paint(window, cx);
                        }
                    },
                )
                .absolute()
                .inset_0(),
            )
            .children(items)
            .child(
                canvas(
                    move |container, window, cx| {
                        let at = advance(&state, container, transition, springs, window, cx)?;
                        pill.prepaint_as_root(at.origin, at.size.map(Into::into), window, cx);
                        placed.replace(Some(pill));
                        if let Some(over) = &mut over {
                            over.prepaint_as_root(
                                container.origin,
                                container.size.map(Into::into),
                                window,
                                cx,
                            );
                        }
                        Some((at, over))
                    },
                    |_, placed, window, cx| {
                        if let Some((at, Some(mut over))) = placed {
                            let mask = ContentMask { bounds: at };
                            window.with_content_mask(Some(mask), |window| over.paint(window, cx));
                        }
                    },
                )
                .absolute()
                .inset_0(),
            )
    }
}

/// Where the pill is now, in window coordinates.
fn advance(
    state: &Entity<State>,
    container: Bounds<Pixels>,
    transition: Transition,
    springs: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<Bounds<Pixels>> {
    let Some((key, bounds)) = state.update(cx, |state, _| state.target.take()) else {
        state.update(cx, |state, _| *state = State::default());
        return None;
    };
    let origin = bounds.origin - container.origin;
    let target = [origin.x, origin.y, bounds.size.width, bounds.size.height].map(f32::from);
    let [x, y, width, height] = if springs {
        let now = now(cx);
        let (at, arrived) = state.update(cx, |state, _| {
            let springs = state
                .springs
                .get_or_insert_with(|| Springs::new(target, now));
            let arrived = springs.step(target, transition, now);
            (springs.at, arrived)
        });
        if !arrived {
            window.request_animation_frame();
        }
        at
    } else {
        let (count, from) = state.update(cx, |state, _| {
            let trip = state
                .trip
                .get_or_insert_with(|| Trip::new(key.clone(), target));
            trip.retarget(key);
            (trip.count, trip.from)
        });
        let at = if count == 0 {
            target
        } else {
            // `motion` runs these from 0 to 1000, which decides when the spring has settled. A new
            // id for each trip starts it at rest.
            let progress = window.with_id(("glide", state.entity_id()), |window| {
                animated_from(("trip", count), 0., 1000., transition, window, cx)
            });
            from.between(&target, progress / 1000.)
        };
        state.update(cx, |state, _| {
            if let Some(trip) = &mut state.trip {
                trip.at = at;
            }
        });
        at
    };
    Some(Bounds::new(
        container.origin + point(px(x), px(y)),
        // A spring that overshoots must not turn the pill inside out.
        size(px(width.max(0.)), px(height.max(0.))),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The positions of a `useSpring({ stiffness: 245, damping: 36, mass: 1.2 })` from its formula.
    #[test]
    fn springs_set_off_a_frame_late_and_keep_their_speed() {
        let transition = Transition::spring(245., 36., 1.2);
        let mut springs = Springs::new([60.; 4], 0.);
        let mut at = Vec::new();
        for frame in 0..=12 {
            // Each new target is set just after its frame was drawn.
            let target = match frame {
                0 => 131.,
                1 => 198.,
                2 | 3 => 60.,
                _ => 198.,
            };
            let now = f64::from(frame) * 0.016;
            if frame > 0 {
                springs.step(springs.target, transition, now);
            }
            at.push(springs.at[0]);
            springs.step([target; 4], transition, now);
        }
        for (frame, expected) in [(1, 60.), (2, 61.58), (6, 79.82), (12, 134.77)] {
            assert!(
                (at[frame] - expected).abs() < 0.05,
                "{} at frame {frame}, not {expected}",
                at[frame]
            );
        }
    }

    #[test]
    fn springs_arrive() {
        let transition = Transition::spring(245., 36., 1.2);
        let mut springs = Springs::new([0.; 4], 0.);
        assert!(springs.step([0.; 4], transition, 0.016));
        assert!(!springs.step([50.; 4], transition, 0.032));
        assert!(!springs.step([50.; 4], transition, 0.048));
        assert!(springs.step([50.; 4], transition, 5.));
        assert!(springs.step([9.; 4], Transition::NONE, 5.));
        assert_eq!(springs.at, [9.; 4]);
    }

    #[test]
    fn a_trip_starts_where_the_last_one_was_interrupted() {
        let mut trip = Trip::new("a".into(), [0., 0., 10., 10.]);
        trip.at = [5., 0., 20., 10.];
        trip.retarget("a".into());
        assert_eq!((trip.count, trip.from), (0, [0., 0., 10., 10.]));
        trip.retarget("b".into());
        assert_eq!((trip.count, trip.from), (1, [5., 0., 20., 10.]));
    }
}

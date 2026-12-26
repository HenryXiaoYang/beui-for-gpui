//! beUI's `use-points.ts`, also for bars: many values that move at once, without an entity for each.

use crate::{motion::Animatable as _, prelude::*};
use std::{collections::HashMap, hash::Hash, rc::Rc};

/// [`motion::SPRING_LAYOUT`], solved once a frame for all points. Every coordinate has its own
/// speed, but how far a spring has come follows from two numbers that all of them share.
#[derive(Clone, Copy, Debug)]
struct Decay {
    /// What is left of a distance after the time, and how fast that shrinks.
    distance: (f32, f32),
    /// How far a speed carries in that time, and what is left of it.
    speed: (f32, f32),
}

impl Decay {
    fn after(t: f32) -> Self {
        // Its stiffness and damping, by its mass. It is overdamped, so both roots are real.
        const STIFFNESS: f32 = 360. / 0.6;
        const DAMPING: f32 = 32. / 0.6;
        let half = (DAMPING * DAMPING / 4. - STIFFNESS).sqrt();
        let (slow, fast) = (half - DAMPING / 2., -half - DAMPING / 2.);
        let (a, b) = ((slow * t).exp(), (fast * t).exp());
        let span = slow - fast;
        Self {
            distance: ((slow * b - fast * a) / span, slow * fast * (b - a) / span),
            speed: ((a - b) / span, (slow * a - fast * b) / span),
        }
    }
}

/// One coordinate on its way.
#[derive(Clone, Copy, Debug)]
struct Track {
    from: f32,
    to: f32,
    speed: f32,
}

impl Track {
    fn still(at: f32) -> Self {
        Self {
            from: at,
            to: at,
            speed: 0.,
        }
    }

    /// Where a spring has it, and whether it has arrived, at the distances and speeds where
    /// `motion` stops.
    fn sprung(self, decay: Decay) -> (f32, bool) {
        let distance = self.from - self.to;
        if distance == 0. && self.speed == 0. {
            return (self.to, true);
        }
        let left = distance * decay.distance.0 + self.speed * decay.speed.0;
        let speed = distance * decay.distance.1 + self.speed * decay.speed.1;
        let (rest_speed, rest_distance) = if distance.abs() < 5. {
            (0.01, 0.005)
        } else {
            (2., 0.5)
        };
        if speed.abs() <= rest_speed && left.abs() <= rest_distance {
            (self.to, true)
        } else {
            (self.to + left, false)
        }
    }
}

/// A point on its way. It sets off at `since`, and may have to wait for that.
#[derive(Clone, Copy, Debug)]
struct Trip<const N: usize> {
    tracks: [Track; N],
    since: f64,
}

/// How values get to their targets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Way {
    /// On [`motion::SPRING_LAYOUT`].
    Spring,
    /// On [`motion::SPRING_LAYOUT_FROM_REST`], for what beUI moves with a CSS string.
    SpringFromRest,
    /// In this many seconds, with [`Ease::OUT`].
    Fade(f32),
    /// At once.
    Jump,
}

/// How points move, and where new ones start.
pub(crate) struct Plan<'a, const N: usize> {
    pub way: Way,
    /// Where a new point sets off from. It is at its target by default.
    pub initial: Option<[f32; N]>,
    /// How many seconds the point with this index waits before it sets off.
    pub delay: &'a dyn Fn(usize) -> f32,
}

impl<const N: usize> From<Way> for Plan<'_, N> {
    fn from(way: Way) -> Self {
        Self {
            way,
            initial: None,
            delay: &|_| 0.,
        }
    }
}

impl<const N: usize> Trip<N> {
    fn still(at: [f32; N]) -> Self {
        Self {
            tracks: at.map(Track::still),
            since: 0.,
        }
    }

    fn target(&self) -> [f32; N] {
        self.tracks.map(|track| track.to)
    }

    fn at(&self, way: Way, now: f64) -> ([f32; N], bool) {
        let t = ((now - self.since) as f32).max(0.);
        let mut arrived = true;
        let mut arrive = |(at, there): (f32, bool)| {
            arrived &= there;
            at
        };
        let at = match way {
            Way::Spring => {
                let decay = Decay::after(t);
                self.tracks.map(|track| arrive(track.sprung(decay)))
            }
            Way::SpringFromRest if t < 1. => {
                let left = Decay::after(t).distance.0;
                self.tracks.map(|track| {
                    let at = track.to + (track.from - track.to) * left;
                    arrive((at, track.from == track.to))
                })
            }
            Way::Fade(duration) if t < duration => {
                let progress = Ease::OUT.at(t / duration);
                self.tracks.map(|track| {
                    let there = track.from == track.to;
                    arrive((track.from.between(&track.to, progress), there))
                })
            }
            Way::SpringFromRest | Way::Fade(_) | Way::Jump => self.target(),
        };
        (at, arrived)
    }

    fn turned(&self, to: [f32; N], way: Way, now: f64, delay: f32) -> Self {
        /// `motion` takes for the speed how far a value came in the last frame.
        const FRAME: f64 = 0.016;
        let (current, _) = self.at(way, now);
        let (before, _) = self.at(way, now - FRAME);
        let tracks = std::array::from_fn(|axis| {
            let from = current[axis];
            let sprung = way == Way::Spring && from != self.tracks[axis].to;
            Track {
                from,
                to: to[axis],
                speed: if sprung {
                    (from - before[axis]) / FRAME as f32
                } else {
                    0.
                },
            }
        });
        Self {
            tracks,
            since: now + f64::from(delay),
        }
    }
}

struct State<K, const N: usize> {
    keys: Rc<[K]>,
    trips: Vec<Option<Trip<N>>>,
    moving: bool,
}

/// `targets`, one for each of `keys`, moved as `plan` says whenever they change.
pub(crate) fn animated_points<'a, K: Clone + Eq + Hash + 'static, const N: usize>(
    id: impl Into<ElementId>,
    keys: &Rc<[K]>,
    targets: &[Option<[f32; N]>],
    plan: impl Into<Plan<'a, N>>,
    window: &mut Window,
    cx: &mut App,
) -> Vec<Option<[f32; N]>> {
    let now = motion::now(cx);
    let state = window.use_keyed_state(id, cx, |_, _| State {
        keys: keys.clone(),
        trips: Vec::new(),
        moving: false,
    });
    let plan = plan.into();
    let (points, moving) = state.update(cx, |state, _| state.step(keys, targets, &plan, now));
    if moving {
        window.request_animation_frame();
    }
    points
}

/// Whether `width` isn't what it was in the last frame. The data didn't change then, so nothing
/// should seem to move.
pub(crate) fn resized(width: f32, window: &mut Window, cx: &mut App) -> bool {
    let last = window.use_keyed_state("last-width", cx, |_, _| width);
    last.update(cx, |last, _| std::mem::replace(last, width) != width)
}

impl<K: Clone + Eq + Hash, const N: usize> State<K, N> {
    fn step(
        &mut self,
        keys: &Rc<[K]>,
        targets: &[Option<[f32; N]>],
        plan: &Plan<N>,
        now: f64,
    ) -> (Vec<Option<[f32; N]>>, bool) {
        if !Rc::ptr_eq(&self.keys, keys) {
            if self.keys != *keys {
                let old = self.keys.iter().zip(&self.trips);
                let old: HashMap<_, _> = old.collect();
                let trips = keys
                    .iter()
                    .map(|key| old.get(key).copied().copied().flatten());
                self.trips = trips.collect();
            }
            self.keys = keys.clone();
        }
        let way = plan.way;
        self.trips.resize(targets.len(), None);
        for (index, (trip, target)) in self.trips.iter_mut().zip(targets).enumerate() {
            let turns = match (&trip, target) {
                (Some(trip), Some(target)) => trip.target() != *target,
                (None, None) => false,
                _ => true,
            };
            if way == Way::Jump || turns {
                *trip = target.map(|target| match trip.or(plan.initial.map(Trip::still)) {
                    Some(trip) if way != Way::Jump => {
                        self.moving = true;
                        trip.turned(target, way, now, (plan.delay)(index))
                    }
                    _ => Trip::still(target),
                });
            }
        }
        if !self.moving || way == Way::Jump {
            self.moving = false;
            return (targets.to_vec(), false);
        }
        let mut arrived = true;
        let points = self.trips.iter().map(|trip| {
            trip.map(|trip| {
                let (at, there) = trip.at(way, now);
                arrived &= there;
                at
            })
        });
        let points = points.collect();
        self.moving = !arrived;
        (points, self.moving)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(keys: &[&'static str], at: &[f32]) -> State<&'static str, 1> {
        State {
            keys: keys.into(),
            trips: at.iter().map(|y| Some(Trip::still([*y]))).collect(),
            moving: false,
        }
    }

    #[test]
    fn points_spring_by_key() {
        let mut state = state(&["a", "b"], &[0., 100.]);
        let keys: Rc<[_]> = ["b", "c"].into();
        let mut step = |targets: [Option<[f32; 1]>; 2], now| {
            let (points, moving) = state.step(&keys, &targets, &Way::Spring.into(), now);
            (
                points.iter().map(|at| at.map(|[y]| y)).collect::<Vec<_>>(),
                moving,
            )
        };
        // The one that stays starts where it was, and the new one is there.
        let down = [Some([0.]), Some([50.])];
        assert_eq!(step(down, 1.), (vec![Some(100.), Some(50.)], true));
        let y = step(down, 1.05).0[0].unwrap();
        assert!(y > 20. && y < 80., "{y}");
        // Turned around, it carries on for a while.
        let back = [Some([100.]), None];
        step(back, 1.05);
        let points = step(back, 1.06).0;
        assert!(points[0].unwrap() < y && points[1].is_none());
        assert_eq!(step(back, 3.), (vec![Some(100.), None], false));
    }

    #[test]
    fn a_jump_leaves_nothing_moving() {
        let mut state = state(&["a"], &[0.]);
        let keys: Rc<[_]> = ["a"].into();
        let mut step = |y, way, now| {
            let plan = Plan {
                way,
                initial: None,
                delay: &|_| 0.5,
            };
            let (points, moving) = state.step(&keys, &[Some([y])], &plan, now);
            (points[0].unwrap()[0], moving)
        };
        assert_eq!(step(10., Way::Jump, 1.), (10., false));
        // It waits before it sets off.
        assert_eq!(step(30., Way::Spring, 2.), (10., true));
        assert_eq!(step(30., Way::Spring, 2.4), (10., true));
        assert!(step(30., Way::Spring, 2.6).0 > 11.);
        assert_eq!(step(30., Way::Jump, 2.62), (30., false));
        assert_eq!(step(30., Way::Spring, 2.64), (30., false));
        // A fade takes its time and ends.
        assert_eq!(step(0., Way::Fade(0.2), 3.), (30., true));
        let y = step(0., Way::Fade(0.2), 3.6).0;
        assert!(y > 0. && y < 30., "{y}");
        assert_eq!(step(0., Way::Fade(0.2), 3.7), (0., false));
    }

    #[test]
    fn new_points_can_come_from_somewhere() {
        let mut state = state(&[], &[]);
        let plan = Plan {
            way: Way::SpringFromRest,
            initial: Some([0.]),
            delay: &|_| 0.,
        };
        let mut step = |now| state.step(&["a"].into(), &[Some([8.])], &plan, now);
        assert_eq!(step(0.), (vec![Some([0.])], true));
        let (points, _) = step(0.1);
        assert!(points[0].unwrap()[0] > 4.);
        assert_eq!(step(1.), (vec![Some([8.])], false));
    }
}

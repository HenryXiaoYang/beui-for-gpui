//! Values that move over time, with the springs and curves beUI uses.
//!
//! Everything here is called while rendering and keeps its state by element id, so ids must be
//! unique among siblings, as for any GPUI element state.

use crate::color::mix;
use gpui::{App, ElementId, Hsla, Pixels, Window, px};
use smallvec::SmallVec;
use std::f32::consts::PI;

/// A cubic Bézier easing curve, as in CSS `cubic-bezier()`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ease(pub f32, pub f32, pub f32, pub f32);

impl Ease {
    pub const LINEAR: Self = Self(0., 0., 1., 1.);
    /// beUI's own curves, from its `lib/ease.ts`.
    pub const OUT: Self = Self(0.16, 1., 0.3, 1.);
    /// Accelerates, for things that fall.
    pub const IN: Self = Self(0.55, 0., 1., 0.45);
    pub const IN_OUT: Self = Self(0.77, 0., 0.175, 1.);
    pub const DRAWER: Self = Self(0.32, 0.72, 0., 1.);
    /// The curves CSS and the `motion` package call `ease-in`, `ease-out` and `ease-in-out`.
    pub const CSS_EASE: Self = Self(0.25, 0.1, 0.25, 1.);
    pub const CSS_IN: Self = Self(0.42, 0., 1., 1.);
    pub const CSS_OUT: Self = Self(0., 0., 0.58, 1.);
    pub const CSS_IN_OUT: Self = Self(0.42, 0., 0.58, 1.);
    /// What Tailwind's `transition-*` classes use.
    pub const TAILWIND: Self = Self(0.4, 0., 0.2, 1.);

    pub fn at(self, x: f32) -> f32 {
        // As often as `motion` does, whose rounding shows in numbers that count up.
        self.solve(x, 11)
    }

    /// As the browser works it out, for CSS and for things as large as a window.
    pub fn exact(self, x: f32) -> f32 {
        self.solve(x, 24)
    }

    fn solve(self, x: f32, steps: usize) -> f32 {
        let Self(x1, y1, x2, y2) = self;
        if x <= 0. || x >= 1. || self == Self::LINEAR {
            return x.clamp(0., 1.);
        }
        let curve = |a: f32, b: f32, t: f32| {
            let u = 1. - t;
            3. * u * u * t * a + 3. * u * t * t * b + t * t * t
        };
        let (mut low, mut high) = (0., 1.);
        for _ in 0..steps {
            let middle = (low + high) / 2.;
            if curve(x1, x2, middle) < x {
                low = middle;
            } else {
                high = middle;
            }
        }
        curve(y1, y2, (low + high) / 2.)
    }
}

/// How a value travels to a new target.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Transition {
    Spring {
        stiffness: f32,
        damping: f32,
        mass: f32,
        delay: f32,
        /// When the spring stops even if it is still moving. Only springs made by time have one,
        /// and `motion` lets those ignore the speed of what they interrupt.
        cutoff: Option<f32>,
    },
    Tween {
        duration: f32,
        ease: Ease,
        delay: f32,
        /// Whether it is a CSS transition, which takes less time when it is reversed halfway.
        css: bool,
    },
}

/// Press feedback on buttons and other tappable surfaces.
pub const SPRING_PRESS: Transition = Transition::spring(500., 30., 0.6);
/// Playful pops: badges, checkmarks and counts that land with a small overshoot.
pub const SPRING_BOUNCE: Transition = Transition::spring(480., 24., 0.7);
/// Content swaps: label and icon slots trading places inside a control.
pub const SPRING_SWAP: Transition = Transition::spring(460., 30., 0.55);
/// Overlay panel entrances: modals and sheets summoned by pointer.
pub const SPRING_PANEL: Transition = Transition::spring(420., 40., 0.5);
/// Shared-layout glides: pills, indicators and panels morphing between positions.
pub const SPRING_LAYOUT: Transition = Transition::spring(360., 32., 0.6);
/// [`SPRING_LAYOUT`] as `motion` plays it for `layout`, `layoutId` and CSS strings such as
/// `"rotate(..)"`: from rest, even when it interrupts another trip. It has settled to a millionth
/// after the second.
pub const SPRING_LAYOUT_FROM_REST: Transition = Transition::Spring {
    stiffness: 360.,
    damping: 32.,
    mass: 0.6,
    delay: 0.,
    cutoff: Some(1.),
};
/// Cursor-follow physics for decorative mouse tracking.
pub const SPRING_MOUSE: Transition = Transition::spring(200., 15., 0.3);
/// Dragged handles and fills: critically damped, so they never rebound off an end.
pub const SPRING_GLIDE: Transition = Transition::spring(700., 50., 0.5);

/// Shared-surface morphs: a trigger growing into its panel and back.
pub fn spring_morph() -> Transition {
    Transition::spring_for(0.5, 0.22)
}

impl Transition {
    /// A spring by its physics, as `{ type: "spring", stiffness, damping, mass }` in `motion`.
    pub const fn spring(stiffness: f32, damping: f32, mass: f32) -> Self {
        Self::Spring {
            stiffness,
            damping,
            mass,
            delay: 0.,
            cutoff: None,
        }
    }

    /// A spring by how long it seems to take, as `{ visualDuration, bounce }` in `motion`.
    pub fn spring_visual(duration: f32, bounce: f32) -> Self {
        let natural = 2. * PI / (duration * 1.2);
        let ratio = (1. - bounce).clamp(0.05, 1.);
        Self::Spring {
            stiffness: natural * natural,
            damping: 2. * ratio * natural,
            mass: 1.,
            delay: 0.,
            // Long enough for whatever is left to be too little to see.
            cutoff: Some(12. / (ratio * natural)),
        }
    }

    /// A spring by its feel, as `{ type: "spring", duration, bounce }` in `motion`. `motion`
    /// searches for the frequency at which the spring's envelope decays to 0.1% at `duration`.
    pub fn spring_for(duration: f32, bounce: f32) -> Self {
        const SAFE_MIN: f32 = 0.001;
        let duration = duration.clamp(0.01, 10.);
        let ratio = (1. - bounce).clamp(0.05, 1.);
        let mut frequency = 5. / duration;
        for _ in 0..11 {
            let (envelope, derivative) = if ratio < 1. {
                let decay = frequency * ratio;
                let delta = decay * duration;
                let angular = frequency * (1. - ratio * ratio).sqrt();
                let envelope = SAFE_MIN - decay / angular * (-delta).exp();
                let d = delta;
                let e = ratio * ratio * frequency * frequency * duration;
                let f = (-delta).exp();
                let g = frequency * frequency * (1. - ratio * ratio).sqrt();
                let sign = if -envelope + SAFE_MIN > 0. { -1. } else { 1. };
                (envelope, sign * ((d - e) * f) / g)
            } else {
                let a = (-frequency * duration).exp();
                let b = frequency * duration + 1.;
                (-SAFE_MIN + a * b, a * (-frequency * duration * duration))
            };
            frequency -= envelope / derivative;
        }
        if !frequency.is_finite() {
            return Self::spring(100., 10., 1.);
        }
        Self::Spring {
            stiffness: frequency * frequency,
            damping: 2. * ratio * frequency,
            mass: 1.,
            delay: 0.,
            cutoff: Some(duration),
        }
    }

    /// `duration` in seconds.
    pub const fn tween(duration: f32, ease: Ease) -> Self {
        Self::Tween {
            duration,
            ease,
            delay: 0.,
            css: false,
        }
    }

    /// A CSS transition, such as Tailwind's `transition-* duration-*`. `duration` in seconds.
    pub const fn css(duration: f32, ease: Ease) -> Self {
        Self::Tween {
            duration,
            ease,
            delay: 0.,
            css: true,
        }
    }

    /// Jumps to the target.
    pub const NONE: Self = Self::tween(0., Ease::LINEAR);

    /// Tailwind's `transition-colors` and friends, which last 150ms unless a `duration-*` class
    /// says otherwise.
    pub const CSS: Self = Self::css(0.15, Ease::TAILWIND);

    pub const fn delay(self, seconds: f32) -> Self {
        match self {
            Self::Spring {
                stiffness,
                damping,
                mass,
                cutoff,
                ..
            } => Self::Spring {
                stiffness,
                damping,
                mass,
                delay: seconds,
                cutoff,
            },
            Self::Tween {
                duration,
                ease,
                css,
                ..
            } => Self::Tween {
                duration,
                ease,
                delay: seconds,
                css,
            },
        }
    }
}

/// A value [`animated`] can move.
pub trait Animatable: Clone + PartialEq + 'static {
    /// The value `t` of the way to `to`. Springs overshoot, so `t` can leave 0 to 1.
    fn between(&self, to: &Self, t: f32) -> Self;

    /// The same for a CSS transition, where browsers mix some colors differently.
    fn between_css(&self, to: &Self, t: f32) -> Self {
        self.between(to, t)
    }

    /// How far away `to` is, in units where 1 is clearly visible. Decides when a spring stops.
    fn distance(&self, to: &Self) -> f32;
}

impl Animatable for f32 {
    fn between(&self, to: &Self, t: f32) -> Self {
        self + (to - self) * t
    }

    fn distance(&self, to: &Self) -> f32 {
        (to - self).abs()
    }
}

impl Animatable for Pixels {
    fn between(&self, to: &Self, t: f32) -> Self {
        px(f32::from(*self).between(&f32::from(*to), t))
    }

    fn distance(&self, to: &Self) -> f32 {
        f32::from(*to - *self).abs()
    }
}

/// Mixes in Oklab, as CSS transitions between beUI's colors do.
impl Animatable for Hsla {
    fn between(&self, to: &Self, t: f32) -> Self {
        mix(*self, *to, t.clamp(0., 1.))
    }

    fn between_css(&self, to: &Self, t: f32) -> Self {
        crate::color::transition(*self, *to, t.clamp(0., 1.))
    }

    fn distance(&self, _: &Self) -> f32 {
        1.
    }
}

impl<const N: usize> Animatable for [f32; N] {
    fn between(&self, to: &Self, t: f32) -> Self {
        std::array::from_fn(|i| self[i].between(&to[i], t))
    }

    fn distance(&self, to: &Self) -> f32 {
        self.iter()
            .zip(to)
            .map(|(a, b)| (a - b).abs())
            .fold(0., f32::max)
    }
}

/// One trip from `from` to `to`, starting `since` seconds on the app's clock.
struct Trip<T> {
    from: T,
    to: T,
    since: f32,
    transition: Transition,
    /// Progress per second carried over from the trip this one interrupted.
    velocity: f32,
    /// What a CSS transition would have to go back to for the way back to be shortened, and how
    /// much of a full trip this one is: the specification's reversing-adjusted start value and
    /// reversing shortening factor.
    home: T,
    factor: f32,
    /// Whether it only stops when no difference is left, as `useSpring` does.
    fine: bool,
}

impl<T: Clone> Trip<T> {
    fn at_rest(at: T) -> Self {
        Self {
            from: at.clone(),
            to: at.clone(),
            since: 0.,
            transition: Transition::NONE,
            velocity: 0.,
            home: at,
            factor: 1.,
            fine: false,
        }
    }
}

impl<T: Animatable> Trip<T> {
    fn value(&self, progress: f32) -> T {
        if matches!(self.transition, Transition::Tween { css: true, .. }) {
            self.from.between_css(&self.to, progress)
        } else {
            self.from.between(&self.to, progress)
        }
    }

    /// Progress towards the target and its speed, and whether it has arrived.
    fn at(&self, now: f32) -> (f32, f32, bool) {
        let elapsed = now - self.since;
        match self.transition {
            Transition::Tween {
                duration,
                ease,
                delay,
                css,
            } => {
                let elapsed = elapsed - delay;
                if elapsed >= duration {
                    return (1., 0., true);
                }
                let progress = elapsed / duration;
                let eased = if css {
                    ease.exact(progress)
                } else {
                    ease.at(progress)
                };
                (eased, 0., false)
            }
            Transition::Spring {
                stiffness,
                damping,
                mass,
                delay,
                cutoff,
            } => {
                let t = (elapsed - delay).max(0.);
                if cutoff.is_some_and(|cutoff| t >= cutoff) {
                    return (1., 0., true);
                }
                let (progress, speed) = spring(stiffness, damping, mass, self.velocity, t);
                let distance = self.from.distance(&self.to);
                // `motion` stops springs at these speeds and distances, with the finer pair for
                // trips shorter than 5 units.
                let (rest_speed, rest_distance) = if self.fine {
                    (0.01, 0.001)
                } else if distance < 5. {
                    (0.01, 0.005)
                } else {
                    (2., 0.5)
                };
                let settled = cutoff.is_none()
                    && elapsed >= delay
                    && t > 0.
                    && speed.abs() * distance <= rest_speed
                    && (1. - progress).abs() * distance <= rest_distance;
                (progress, speed, settled)
            }
        }
    }
}

/// Position and speed at `t` of a damped spring that goes from 0 to 1.
fn spring(stiffness: f32, damping: f32, mass: f32, velocity: f32, t: f32) -> (f32, f32) {
    let natural = (stiffness / mass).sqrt();
    let ratio = damping / (2. * (stiffness * mass).sqrt());
    if ratio < 1. - 1e-4 {
        let decay = ratio * natural;
        let angular = natural * (1. - ratio * ratio).sqrt();
        let (sin, cos) = (angular * t).sin_cos();
        let envelope = (-decay * t).exp();
        // The displacement from the target starts at -1.
        let b = (velocity - decay) / angular;
        let x = envelope * (-cos + b * sin);
        let v = envelope * (angular * (sin + b * cos) - decay * (-cos + b * sin));
        (1. + x, v)
    } else if ratio > 1. + 1e-4 {
        let root = natural * (ratio * ratio - 1.).sqrt();
        let (slow, fast) = (-ratio * natural + root, -ratio * natural - root);
        let a = (velocity + fast) / (slow - fast);
        let b = -1. - a;
        let (slow_term, fast_term) = (a * (slow * t).exp(), b * (fast * t).exp());
        (
            1. + slow_term + fast_term,
            slow * slow_term + fast * fast_term,
        )
    } else {
        let envelope = (-natural * t).exp();
        let b = velocity - natural;
        (
            1. + envelope * (-1. + b * t),
            envelope * (b - natural * (-1. + b * t)),
        )
    }
}

/// Seconds on a clock shared by the whole app, which tests can drive.
pub fn now(cx: &App) -> f64 {
    let now = cx.background_executor().now();
    let start = START.get().unwrap_or_else(|| {
        START.set(Some(now));
        now
    });
    now.saturating_duration_since(start).as_secs_f64()
}

thread_local! {
    static START: std::cell::Cell<Option<gpui_scheduler::Instant>> = const { std::cell::Cell::new(None) };
}

/// Has [`now`] count from this moment, before anything has moved.
pub(crate) fn restart_clock() {
    START.set(None);
}

/// Whether to replace movement with plain fades, from the system's accessibility setting.
pub fn reduced_motion(cx: &App) -> bool {
    cx.reduce_motion()
}

/// `target`, reached with `transition` whenever it changes. Interrupted springs keep their speed.
/// Starts at `target`; use [`animated_from`] for something that moves as it appears.
pub fn animated<T: Animatable>(
    id: impl Into<ElementId>,
    target: T,
    transition: Transition,
    window: &mut Window,
    cx: &mut App,
) -> T {
    animated_from(id, target.clone(), target, transition, window, cx)
}

/// Like [`animated`], but the first time it is called with this id it starts at `initial`.
pub fn animated_from<T: Animatable>(
    id: impl Into<ElementId>,
    initial: T,
    target: T,
    transition: Transition,
    window: &mut Window,
    cx: &mut App,
) -> T {
    let now = now(cx);
    // beUI's stylesheet turns CSS transitions off then. What `motion` moves is up to the component.
    let (transition, now) = match transition {
        Transition::Tween { css: true, .. } if reduced_motion(cx) => (Transition::NONE, now),
        // `motion` counts from the change itself, CSS from the frame that shows it.
        Transition::Tween { css: true, .. } => (transition, crate::env::frame_time(now, cx)),
        _ => (transition, now),
    };
    let state = window.use_keyed_state(id, cx, |_, _| Animated::new(initial, now));
    // Nothing observes this entity, and the caller is rendering already, so no notification.
    let (value, arrived) = state.update(cx, |state, _| state.step(target, transition, now));
    if !arrived {
        window.request_animation_frame();
    }
    value
}

/// `target`, chased by a spring that is meant for targets that keep moving, such as the pointer:
/// `useSpring`. As there, it sets off a frame after its target moves, and takes over its own exact
/// speed where [`animated`] goes by the last frame.
pub fn follow<T: Animatable>(
    id: impl Into<ElementId>,
    target: T,
    spring: Transition,
    window: &mut Window,
    cx: &mut App,
) -> T {
    let now = now(cx);
    let state = window.use_keyed_state(id, cx, |_, _| Follow::new(target.clone(), now));
    let (value, arrived) = state.update(cx, |state, _| state.step(target, spring, now));
    if !arrived {
        window.request_animation_frame();
    }
    value
}

/// As [`follow`], for a target that an animation moves: the two set off in the same frame, as with
/// `useSpring(useTransform(x))` or `useSpring(useVelocity(x))`.
pub fn follow_moving<T: Animatable>(
    id: impl Into<ElementId>,
    target: T,
    spring: Transition,
    window: &mut Window,
    cx: &mut App,
) -> T {
    let now = now(cx);
    let state = window.use_keyed_state(id, cx, |_, _| Follow::new(target.clone(), now));
    let (value, arrived) = state.update(cx, |state, _| state.animated.step(target, spring, now));
    if !arrived {
        window.request_animation_frame();
    }
    value
}

struct Follow<T> {
    animated: Animated<T>,
    target: T,
    since: f64,
}

impl<T: Animatable> Follow<T> {
    fn new(at: T, now: f64) -> Self {
        let mut animated = Animated::new(at.clone(), now);
        animated.exact = true;
        Self {
            animated,
            target: at,
            since: now,
        }
    }

    fn step(&mut self, target: T, spring: Transition, now: f64) -> (T, bool) {
        let heading = if now > self.since {
            self.target.clone()
        } else {
            self.animated.trip.to.clone()
        };
        let waits = heading != target;
        let (value, arrived) = self.animated.step(heading, spring, now);
        if self.target != target {
            self.target = target;
            self.since = now;
        }
        (value, arrived && !waits)
    }
}

struct Animated<T> {
    /// Times are kept relative to this, because `f32` seconds lose precision in a long session.
    epoch: f64,
    trip: Trip<T>,
    /// Whether springs hand over their exact speed.
    exact: bool,
}

impl<T: Animatable> Animated<T> {
    fn new(at: T, now: f64) -> Self {
        Self {
            epoch: now,
            trip: Trip::at_rest(at),
            exact: false,
        }
    }

    /// What `motion` takes for the speed when a spring takes over from any animation of its own:
    /// how far the value came in the last frame.
    fn speed(&self, clock: f32, progress: f32) -> f32 {
        const FRAME: f32 = 0.016;
        if matches!(self.trip.transition, Transition::Tween { css: true, .. }) {
            return 0.;
        }
        (progress - self.trip.at(clock - FRAME).0) / FRAME
    }

    fn step(&mut self, target: T, transition: Transition, now: f64) -> (T, bool) {
        let clock = (now - self.epoch) as f32;
        let (progress, exact, arrived) = self.trip.at(clock);
        if self.trip.to != target {
            let current = if arrived {
                self.trip.to.clone()
            } else {
                self.trip.value(progress)
            };
            let interrupts =
                !arrived && matches!(transition, Transition::Spring { cutoff: None, .. });
            let speed = match (interrupts, self.exact) {
                (false, _) => 0.,
                (true, false) => self.speed(clock, progress),
                (true, true) => exact,
            };
            let velocity = self.carried_speed(&current, &target, speed);
            let mut transition = transition;
            let (mut home, mut factor) = (current.clone(), 1.);
            if let Transition::Tween {
                duration,
                css: true,
                ..
            } = &mut transition
                && !arrived
                && matches!(self.trip.transition, Transition::Tween { css: true, .. })
                && target == self.trip.home
            {
                factor = progress * self.trip.factor + 1. - self.trip.factor;
                factor = factor.clamp(0., 1.);
                *duration *= factor;
                home = self.trip.to.clone();
            }
            self.epoch = now;
            self.trip = Trip {
                from: current,
                to: target,
                since: 0.,
                transition,
                velocity,
                home,
                factor,
                fine: self.exact,
            };
        }
        let clock = (now - self.epoch) as f32;
        let (progress, _, arrived) = self.trip.at(clock);
        if arrived {
            (self.trip.to.clone(), true)
        } else {
            (self.trip.value(progress), false)
        }
    }

    /// The old trip's speed in the new trip's units. Its sign says whether both go the same way.
    fn carried_speed(&self, current: &T, target: &T, speed: f32) -> f32 {
        let (old, new) = (
            self.trip.from.distance(&self.trip.to),
            current.distance(target),
        );
        if speed == 0. || new <= f32::EPSILON {
            return 0.;
        }
        let ahead = current.between(target, 0.01);
        let same_way = ahead.distance(&self.trip.to) <= current.distance(&self.trip.to);
        let speed = speed * old / new;
        if same_way { speed } else { -speed }
    }
}

/// Seconds since this was first called with `id`, or since `key` last changed. Asks for frames
/// until `run_for` seconds have passed, or for ever if `None`. Drives keyframes and loops.
pub fn elapsed(
    id: impl Into<ElementId>,
    key: impl PartialEq + Clone + 'static,
    run_for: Option<f32>,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let now = now(cx);
    let state = window.use_keyed_state(id, cx, |_, _| (key.clone(), now));
    let start = state.update(cx, |state, _| {
        if state.0 != key {
            *state = (key, now);
        }
        state.1
    });
    let elapsed = (now - start) as f32;
    if run_for.is_none_or(|limit| elapsed < limit) {
        window.request_animation_frame();
    }
    elapsed
}

/// The value at `progress` (0 to 1) through `frames`, spaced by `times` or evenly when it is
/// empty, with `ease` applied to each step: `motion`'s keyframes.
pub fn keyframes<T: Animatable>(frames: &[T], times: &[f32], ease: Ease, progress: f32) -> T {
    assert!(!frames.is_empty(), "keyframes need at least one frame");
    let last = frames.len() - 1;
    let time = |i: usize| {
        times
            .get(i)
            .copied()
            .unwrap_or(i as f32 / last.max(1) as f32)
    };
    let step = (0..last).rev().find(|&i| progress >= time(i)).unwrap_or(0);
    let Some(next) = frames.get(step + 1) else {
        return frames[last].clone();
    };
    let span = (time(step + 1) - time(step)).max(f32::EPSILON);
    let t = ((progress - time(step)) / span).clamp(0., 1.);
    frames[step].between(next, ease.at(t))
}

/// Whether something that is `open` or still leaving should be rendered, and how far in it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Presence {
    /// 0 when gone, 1 when fully there. Springs overshoot 1.
    pub progress: f32,
    /// `false` while leaving: keep drawing it but stop it from taking input.
    pub open: bool,
}

/// How visible the arriving and the leaving one of two elements with the same `layoutId` are, after
/// `progress` of the way between them. The one that leaves only fades once the other is there.
#[cfg_attr(not(feature = "all"), allow(dead_code))]
pub(crate) fn crossfade(progress: f32) -> (f32, f32) {
    let missing = 1. - (progress / 0.5).clamp(0., 1.);
    let leaves = 1. - ((progress - 0.5) / 0.45).clamp(0., 1.);
    ((1. - missing * missing).sqrt(), leaves)
}

/// Keeps content mounted while it animates out, like `AnimatePresence`. `None` means don't render
/// it. Animates in when it first opens, including when that is the first render.
pub fn presence(
    id: impl Into<ElementId>,
    open: bool,
    enter: Transition,
    exit: Transition,
    window: &mut Window,
    cx: &mut App,
) -> Option<Presence> {
    let target = if open { 1. } else { 0. };
    let transition = if open { enter } else { exit };
    let progress = animated_from(id, 0., target, transition, window, cx);
    (open || progress != 0.).then_some(Presence { progress, open })
}

/// One item of a list whose items animate in and out.
#[derive(Clone, Debug, PartialEq)]
pub struct Present<K> {
    pub key: K,
    pub presence: Presence,
    /// It was there on the first render, so `AnimatePresence initial={false}` would not animate it.
    pub initial: bool,
}

/// `keys` plus the removed ones that are still leaving, in their old places: `AnimatePresence`
/// around a list. Keys must be unique.
pub fn presence_list<K: Clone + PartialEq + 'static>(
    id: impl Into<ElementId>,
    keys: &[K],
    enter: Transition,
    exit: Transition,
    window: &mut Window,
    cx: &mut App,
) -> SmallVec<[Present<K>; 8]> {
    struct Item<K> {
        key: K,
        initial: bool,
        animated: Animated<f32>,
    }
    let now = now(cx);
    let state = window.use_keyed_state(id, cx, |_, _| None::<Vec<Item<K>>>);
    let (present, moving) = state.update(cx, |state, _| {
        let initial = state.is_none();
        let old = state.get_or_insert_default();
        let mut merged: Vec<Item<K>> = Vec::with_capacity(keys.len());
        // A leaving item stays behind the neighbour it followed.
        let mut rest = std::mem::take(old).into_iter().peekable();
        for key in keys {
            while let Some(leaving) = rest.next_if(|item| !keys.contains(&item.key)) {
                merged.push(leaving);
            }
            let mut known = None;
            let mut others = Vec::new();
            for item in rest {
                if known.is_none() && item.key == *key {
                    known = Some(item);
                } else {
                    others.push(item);
                }
            }
            rest = others.into_iter().peekable();
            merged.push(known.unwrap_or_else(|| Item {
                key: key.clone(),
                initial,
                animated: Animated::new(0., now),
            }));
        }
        merged.extend(rest);
        let mut present = SmallVec::new();
        let mut moving = false;
        merged.retain_mut(|item| {
            let open = keys.contains(&item.key);
            let (target, transition) = if open { (1., enter) } else { (0., exit) };
            let (progress, arrived) = item.animated.step(target, transition, now);
            moving |= !arrived;
            let keep = open || !arrived;
            if keep {
                present.push(Present {
                    key: item.key.clone(),
                    presence: Presence { progress, open },
                    initial: item.initial,
                });
            }
            keep
        });
        *old = merged;
        (present, moving)
    });
    if moving {
        window.request_animation_frame();
    }
    present
}

/// A sine wave between 0 and 1 with the given period, for idle breathing.
pub fn oscillate(seconds: f32, period: f32) -> f32 {
    0.5 - 0.5 * (2. * PI * seconds / period).cos()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_arrives_shows_before_the_other_goes() {
        let fades = [0., 0.5, 0.95, 1.1].map(crossfade);
        assert_eq!((fades[0], fades[1]), ((0., 1.), (1., 1.)));
        assert_eq!(fades.map(|(_, leaves)| leaves > 0.)[2..], [false, false]);
        assert_eq!(fades[3], (1., 0.));
    }

    fn trip(transition: Transition) -> Animated<f32> {
        let mut animated = Animated::new(0., 0.);
        animated.step(100., transition, 0.);
        animated
    }

    /// Values printed by `motion` 12's own `spring()` generator. See scripts/motion-reference.mjs.
    #[test]
    fn springs_match_the_motion_package() {
        for (transition, samples) in crate::motion_reference::springs() {
            let mut animated = trip(transition);
            for (ms, expected) in samples {
                let (value, _) = animated.step(100., transition, *ms as f64 / 1000.);
                assert!(
                    (value - expected).abs() < 0.02,
                    "{transition:?} at {ms}ms: {value}, motion has {expected}"
                );
            }
        }
    }

    #[test]
    fn eases_match_css() {
        for ease in [Ease::OUT, Ease::IN_OUT, Ease::DRAWER, Ease::TAILWIND] {
            assert_eq!((ease.at(0.), ease.at(1.)), (0., 1.));
        }
        // cubic-bezier(0.25, 0.1, 0.25, 1) at its midpoint, from Chromium.
        assert!((Ease::CSS_EASE.at(0.5) - 0.8024).abs() < 1e-3);
    }

    #[test]
    fn interrupting_a_spring_keeps_position_and_speed() {
        let mut animated = trip(SPRING_BOUNCE);
        let (before, _) = animated.step(100., SPRING_BOUNCE, 0.050);
        // `motion` measures the speed over the last frame.
        let (just_before, _) = animated.step(100., SPRING_BOUNCE, 0.034);
        let speed = (before - just_before) / 0.016;
        let (at, _) = animated.step(-50., SPRING_BOUNCE, 0.050);
        let (after, _) = animated.step(-50., SPRING_BOUNCE, 0.051);
        assert!((at - before).abs() < 0.01, "jumped from {before} to {at}");
        let new_speed = (after - at) / 0.001;
        assert!(
            (new_speed - speed).abs() < speed.abs() * 0.1,
            "speed went from {speed} to {new_speed}"
        );
    }

    #[test]
    fn a_spring_takes_over_the_speed_of_a_tween_but_not_of_css() {
        for (old, moves_on) in [
            (Transition::tween(0.2, Ease::LINEAR), true),
            (Transition::css(0.2, Ease::LINEAR), false),
        ] {
            let mut animated = trip(old);
            let (at, _) = animated.step(0., SPRING_PANEL, 0.1);
            let (after, _) = animated.step(0., SPRING_PANEL, 0.104);
            assert_eq!(after > at, moves_on, "{old:?}: {at} to {after}");
        }
    }

    /// The positions of a `useSpring({ stiffness: 245, damping: 36, mass: 1.2 })` from its formula.
    #[test]
    fn following_sets_off_a_frame_late_and_keeps_its_speed() {
        let spring = Transition::spring(245., 36., 1.2);
        let mut follow = Follow::new(60., 0.);
        let mut target = 60.;
        for frame in 0..=12 {
            let now = f64::from(frame) * 0.016;
            let (at, _) = follow.step(target, spring, now);
            let expected = [(1, 60.), (2, 61.58), (6, 79.82), (12, 134.77)];
            if let Some((_, expected)) = expected.iter().find(|(nth, _)| *nth == frame) {
                assert!(
                    (at - expected).abs() < 0.05,
                    "{at} at frame {frame}, not {expected}"
                );
            }
            // Each new target is set just after its frame was drawn.
            target = match frame {
                0 => 131.,
                1 => 198.,
                2 | 3 => 60.,
                _ => 198.,
            };
            follow.step(target, spring, now);
        }
    }

    #[test]
    fn tweens_wait_for_their_delay_and_stop() {
        let transition = Transition::tween(0.2, Ease::LINEAR).delay(0.1);
        let mut animated = trip(transition);
        assert_eq!(animated.step(100., transition, 0.05), (0., false));
        let (half, _) = animated.step(100., transition, 0.2);
        assert!((half - 50.).abs() < 0.01);
        assert_eq!(animated.step(100., transition, 0.31), (100., true));
    }

    /// The CSS Transitions specification's example, with a linear curve.
    #[test]
    fn a_reversed_css_transition_takes_as_long_as_it_ran() {
        for (transition, back) in [
            (Transition::css(1., Ease::LINEAR), 0.25),
            (Transition::tween(1., Ease::LINEAR), 1.),
        ] {
            let mut animated = trip(transition);
            animated.step(0., transition, 0.25);
            assert!(!animated.step(0., transition, 0.25 + back * 0.9).1);
            assert_eq!(animated.step(0., transition, 0.251 + back), (0., true));
        }
    }

    #[test]
    fn keyframes_hit_their_times() {
        let frames = [0., 10., 0.];
        assert_eq!(keyframes(&frames, &[0., 0.25, 1.], Ease::LINEAR, 0.25), 10.);
        assert_eq!(keyframes(&frames, &[], Ease::LINEAR, 0.75), 5.);
        assert_eq!(keyframes(&frames, &[], Ease::LINEAR, 2.), 0.);
    }
}

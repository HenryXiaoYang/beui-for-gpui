//! Values that move over time, with the springs and curves beUI uses.
//!
//! Everything here is called while rendering and keeps its state by element id, so ids must be
//! unique among siblings, as for any GPUI element state.

use crate::color::mix;
use gpui::{App, ElementId, Hsla, Pixels, Task, Window, px};
use smallvec::SmallVec;
use std::{f32::consts::PI, time::Duration};

/// A cubic Bézier easing curve, as in CSS `cubic-bezier()`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ease(pub f32, pub f32, pub f32, pub f32);

impl Ease {
    /// Moves at the same speed all the way.
    pub const LINEAR: Self = Self(0., 0., 1., 1.);
    /// beUI's curve for most things that arrive: fast at first, then slowly to rest.
    pub const OUT: Self = Self(0.16, 1., 0.3, 1.);
    /// Accelerates, for things that fall.
    pub const IN: Self = Self(0.55, 0., 1., 0.45);
    /// beUI's curve for what starts and ends slowly.
    pub const IN_OUT: Self = Self(0.77, 0., 0.175, 1.);
    /// beUI's curve for sheets that slide in from an edge.
    pub const DRAWER: Self = Self(0.32, 0.72, 0., 1.);
    /// CSS `ease`.
    pub const CSS_EASE: Self = Self(0.25, 0.1, 0.25, 1.);
    /// CSS `ease-in`.
    pub const CSS_IN: Self = Self(0.42, 0., 1., 1.);
    /// CSS `ease-out`. Gentler than [`OUT`](Self::OUT).
    pub const CSS_OUT: Self = Self(0., 0., 0.58, 1.);
    /// CSS `ease-in-out`.
    pub const CSS_IN_OUT: Self = Self(0.42, 0., 0.58, 1.);
    /// What Tailwind's `transition-*` classes use.
    pub const TAILWIND: Self = Self(0.4, 0., 0.2, 1.);

    /// How far the movement is after `x` of its time, both from 0 to 1.
    pub fn at(self, x: f32) -> f32 {
        // As often as `motion` does, whose rounding shows in numbers that count up.
        self.solve(x, 11)
    }

    /// As the browser works it out, for CSS and for things as large as a window.
    pub fn exact(self, x: f32) -> f32 {
        self.solve(x, 24)
    }

    fn played(self, x: f32, css: bool) -> f32 {
        if css { self.exact(x) } else { self.at(x) }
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
    /// Physics: how long it takes depends on the way. Make one with [`Transition::spring`],
    /// [`spring_visual`](Transition::spring_visual) or [`spring_for`](Transition::spring_for).
    Spring {
        /// How hard it pulls towards the target.
        stiffness: f32,
        /// How soon it stops swinging.
        damping: f32,
        /// How heavy the thing it moves is.
        mass: f32,
        /// Seconds before it sets off.
        delay: f32,
        /// When the spring stops even if it is still moving. Only springs made by time have one,
        /// and `motion` lets those ignore the speed of what they interrupt.
        cutoff: Option<f32>,
    },
    /// A curve over a fixed time. Make one with [`Transition::tween`] or [`Transition::css`].
    Tween {
        /// In seconds.
        duration: f32,
        /// Its speed along the way.
        ease: Ease,
        /// Seconds before it sets off.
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
pub const SPRING_LAYOUT_FROM_REST: Transition = SPRING_LAYOUT.from_rest();
/// What `motion` brings something back with that was let go outside of its bounds.
#[cfg_attr(not(feature = "all"), allow(dead_code))]
pub(crate) const SPRING_REBOUND: Transition = Transition::spring(200., 40., 1.);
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

    /// This spring without the speed of what it interrupts: how `motion` plays any spring that moves
    /// an opacity, a filter, a color, a `layout` or another CSS string. Changes nothing else.
    pub const fn from_rest(self) -> Self {
        match self {
            Self::Spring {
                stiffness,
                damping,
                mass,
                delay,
                cutoff: None,
            } => {
                // Long enough for whatever is left to be too little to see.
                let (light, heavy) = (24. * mass / damping, 12. * damping / stiffness);
                Self::Spring {
                    stiffness,
                    damping,
                    mass,
                    delay,
                    cutoff: Some(if light > heavy { light } else { heavy }),
                }
            }
            other => other,
        }
    }

    /// The same, setting off `seconds` after the target has changed. For staggered lists.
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

    /// How far away `to` is, in units where 1 is clearly visible. Decides when a spring stops. A
    /// value that isn't a finite distance away is there at once.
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
            // Unlike `max`, it keeps what isn't a number.
            .fold(0., |far, next| {
                if far.is_nan() || far > next {
                    far
                } else {
                    next
                }
            })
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
                (ease.played(elapsed / duration, css), 0., false)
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
                let (left, speed) = solve([stiffness, damping, mass], -1., self.velocity, t);
                let progress = 1. + left;
                let distance = self.from.distance(&self.to);
                let (rest_speed, rest_distance) =
                    if self.fine { FINE_REST } else { rest(distance) };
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

/// The speed and distance at which `useSpring` lets go.
const FINE_REST: (f32, f32) = (0.01, 0.001);

/// The speed and distance at which `motion` stops a spring that had `distance` to go.
fn rest(distance: f32) -> (f32, f32) {
    if distance < 5. {
        (0.01, 0.005)
    } else {
        (2., 0.5)
    }
}

/// How far past its target something is after `t` seconds on `spring`, and its speed, if it was
/// `left` past it at `velocity`. For state that [`MotionValue`] and [`animated`] don't fit, such as
/// places too large for `f32`.
#[cfg_attr(not(feature = "all"), allow(dead_code))]
pub(crate) fn spring_at(spring: Transition, left: f32, velocity: f32, t: f32) -> (f32, f32) {
    match spring {
        Transition::Spring {
            stiffness,
            damping,
            mass,
            ..
        } => solve([stiffness, damping, mass], left, velocity, t),
        Transition::Tween { .. } => (0., 0.),
    }
}

/// The same by stiffness, damping and mass. Exact for any `t`.
fn solve([stiffness, damping, mass]: [f32; 3], left: f32, velocity: f32, t: f32) -> (f32, f32) {
    let natural = (stiffness / mass).sqrt();
    let ratio = damping / (2. * (stiffness * mass).sqrt());
    if ratio < 1. - 1e-4 {
        let decay = ratio * natural;
        let angular = natural * (1. - ratio * ratio).sqrt();
        let (sin, cos) = (angular * t).sin_cos();
        let envelope = (-decay * t).exp();
        let b = (velocity + decay * left) / angular;
        let x = envelope * (left * cos + b * sin);
        let v = envelope * (angular * (-left * sin + b * cos) - decay * (left * cos + b * sin));
        (x, v)
    } else if ratio > 1. + 1e-4 {
        let root = natural * (ratio * ratio - 1.).sqrt();
        let (slow, fast) = (-ratio * natural + root, -ratio * natural - root);
        let a = (velocity - fast * left) / (slow - fast);
        let b = left - a;
        let (slow_term, fast_term) = (a * (slow * t).exp(), b * (fast * t).exp());
        (slow_term + fast_term, slow * slow_term + fast * fast_term)
    } else {
        let envelope = (-natural * t).exp();
        let b = velocity + natural * left;
        (
            envelope * (left + b * t),
            envelope * (b - natural * (left + b * t)),
        )
    }
}

/// Runs `then` on the first frame after this one. A frame can come without time having passed.
#[cfg_attr(not(feature = "all"), allow(dead_code))]
pub(crate) fn on_later_frame(
    window: &mut Window,
    cx: &App,
    then: impl FnOnce(&mut Window, &mut App) + 'static,
) {
    fn after(since: f64, window: &mut Window, then: impl FnOnce(&mut Window, &mut App) + 'static) {
        window.on_next_frame(move |window, cx| {
            if now(cx) > since {
                then(window, cx);
            } else {
                after(since, window, then);
            }
        });
    }
    after(now(cx), window, then);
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
    follow_or_jump(id, target, false, spring, window, cx)
}

/// As [`follow`], but with `jump` it is there at once, at rest.
pub(crate) fn follow_or_jump<T: Animatable>(
    id: impl Into<ElementId>,
    target: T,
    jump: bool,
    spring: Transition,
    window: &mut Window,
    cx: &mut App,
) -> T {
    let now = now(cx);
    let state = window.use_keyed_state(id, cx, |_, _| Follow::new(target.clone(), now));
    let (value, arrived) = state.update(cx, |state, _| {
        if jump {
            *state = Follow::new(target.clone(), now);
        }
        state.step(target, spring, now)
    });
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
        if !self.target.distance(&target).is_finite() {
            *self = Self::new(target.clone(), now);
            return (target, true);
        }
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
        // An app's share of nothing is NaN, which has no way there, and is never what it was.
        if !self.trip.to.distance(&target).is_finite() {
            self.trip = Trip::at_rest(target.clone());
            return (target, true);
        }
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

/// A number that is set by hand and moved by animations in turn, such as the place of something that
/// is dragged and thrown: `useMotionValue` with `animate`. It knows its speed, which an animation
/// takes over. Keep it in the state of a component, and [`step`](Self::step) it once a frame while
/// it [`is_moving`](Self::is_moving). Times are [`now`].
///
/// ```
/// # use beui::motion::{MotionValue, SPRING_PANEL};
/// let mut x = MotionValue::new(0., 0.);
/// // Dragged for two frames, and let go.
/// x.set(8., 0.016);
/// x.set(16., 0.032);
/// assert!((x.velocity(0.032) - 500.).abs() < 0.1);
/// x.animate(0., SPRING_PANEL, 0.032);
/// // It flies on before it comes back.
/// assert!(x.step(0.036) > 16.);
/// assert_eq!(x.step(3.), 0.);
/// assert!(!x.is_moving());
/// ```
#[derive(Clone, Copy, Debug)]
pub struct MotionValue {
    value: f32,
    updated: f64,
    /// What it was before, and since when. Nothing after a jump.
    before: Option<(f32, f64)>,
    target: Option<f32>,
    run: Option<Run>,
}

/// An animation of a [`MotionValue`].
#[derive(Clone, Copy, Debug)]
struct Run {
    from: f32,
    to: f32,
    velocity: f32,
    since: f64,
    transition: Transition,
    /// The speed and distance at which it stops.
    rest: (f32, f32),
}

impl MotionValue {
    /// At rest at `value`. `now` is [`now(cx)`](now).
    pub fn new(value: f32, now: f64) -> Self {
        Self {
            value,
            updated: now,
            before: None,
            target: Some(value),
            run: None,
        }
    }

    /// Where it was at the last [`step`](Self::step), [`set`](Self::set) or [`jump`](Self::jump).
    pub fn get(&self) -> f32 {
        self.value
    }

    /// Moves it by hand, which ends an animation.
    pub fn set(&mut self, value: f32, now: f64) {
        self.stop();
        self.put(value, now);
    }

    /// Puts it somewhere else, at rest.
    pub fn jump(&mut self, value: f32, now: f64) {
        *self = Self::new(value, now);
    }

    /// Ends an animation where it is. For a moment it still has the speed it had.
    pub fn stop(&mut self) {
        self.run = None;
        self.target = None;
    }

    /// Per second, between the last two times it changed, as `getVelocity()`: 0 if the last one was
    /// more than 30 milliseconds ago.
    pub fn velocity(&self, now: f64) -> f32 {
        const MEMORY: f64 = 0.03;
        match self.before {
            Some((before, since)) if now - self.updated <= MEMORY && self.updated > since => {
                (self.value - before) / (self.updated - since).min(MEMORY) as f32
            }
            _ => 0.,
        }
    }

    /// Where an animation takes it, or took it if it has arrived. `None` once it was set by hand or
    /// stopped.
    pub fn target(&self) -> Option<f32> {
        self.target
    }

    /// Sets off for `to`, with the speed it has now if `transition` is a spring.
    pub fn animate(&mut self, to: f32, transition: Transition, now: f64) -> &mut Self {
        if !(to - self.value).is_finite() {
            self.jump(to, now);
            return self;
        }
        self.target = Some(to);
        self.run = Some(Run {
            from: self.value,
            to,
            velocity: self.velocity(now),
            since: now,
            transition,
            rest: rest((to - self.value).abs()),
        });
        self
    }

    /// Has the animation that was just started set off at another speed, such as that of a flick.
    pub fn with_velocity(&mut self, velocity: f32) -> &mut Self {
        if let Some(run) = &mut self.run {
            run.velocity = velocity;
        }
        self
    }

    /// Has the animation that was just started stop this far from its target, `restDelta`, once it
    /// is also slow enough. By default that depends on the way.
    pub fn rest_delta(&mut self, distance: f32) -> &mut Self {
        if let Some(run) = &mut self.run {
            run.rest.1 = distance;
        }
        self
    }

    /// Has the animation that was just started stop at this speed, `restSpeed`, once it is also
    /// close enough. By default that depends on the way.
    pub fn rest_speed(&mut self, speed: f32) -> &mut Self {
        if let Some(run) = &mut self.run {
            run.rest.0 = speed;
        }
        self
    }

    /// Whether an animation is running. Ask for the next frame while it is.
    pub fn is_moving(&self) -> bool {
        self.run.is_some()
    }

    /// Moves an animation on to `now`, and returns the value.
    pub fn step(&mut self, now: f64) -> f32 {
        if let Some(run) = self.run {
            let (value, _, arrived) = run.at(now);
            self.put(value, now);
            if arrived {
                self.run = None;
            }
        }
        self.value
    }

    /// Moves on to `now` on a spring behind `target`, which may move from frame to frame:
    /// [`follow_moving`] for a value that is kept in a component's own state.
    pub fn follow(&mut self, target: f32, spring: Transition, now: f64) -> f32 {
        let velocity = self.run.map_or(0., |run| run.at(now).1);
        self.step(now);
        if self.target != Some(target) {
            let (speed, distance) = FINE_REST;
            self.animate(target, spring, now)
                .with_velocity(velocity)
                .rest_delta(distance)
                .rest_speed(speed);
        }
        self.value
    }

    fn put(&mut self, value: f32, now: f64) {
        if now > self.updated {
            self.before = Some((self.value, self.updated));
            self.updated = now;
        }
        self.value = value;
    }
}

impl Run {
    /// Where it is, its speed, and whether it has arrived.
    fn at(&self, now: f64) -> (f32, f32, bool) {
        let elapsed = (now - self.since) as f32;
        let (value, velocity, arrived) = match self.transition {
            Transition::Tween {
                duration,
                ease,
                delay,
                css,
            } => {
                let elapsed = elapsed - delay;
                let progress = ease.played(elapsed / duration, css);
                let value = self.from.between(&self.to, progress);
                (value, 0., elapsed >= duration)
            }
            Transition::Spring {
                stiffness,
                damping,
                mass,
                delay,
                cutoff,
            } => {
                let t = (elapsed - delay).max(0.);
                // One with a fixed end always sets off from rest.
                let velocity = if cutoff.is_some() { 0. } else { self.velocity };
                let left = self.from - self.to;
                let (left, speed) = solve([stiffness, damping, mass], left, velocity, t);
                let (rest_speed, rest_distance) = self.rest;
                let arrived = match cutoff {
                    Some(cutoff) => t >= cutoff,
                    None => {
                        elapsed >= delay && speed.abs() <= rest_speed && left.abs() <= rest_distance
                    }
                };
                (self.to + left, speed, arrived)
            }
        };
        if arrived {
            (self.to, 0., true)
        } else {
            (value, velocity, false)
        }
    }
}

/// Seconds since this was first called with `id`, or since `key` last changed. Asks for frames
/// until `run_for` seconds have passed, or for ever if `None`. Drives keyframes. For a loop without
/// an end there is [`elapsed_exact`].
pub fn elapsed(
    id: impl Into<ElementId>,
    key: impl PartialEq + Clone + 'static,
    run_for: Option<f32>,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    elapsed_exact(id, key, run_for, window, cx) as f32
}

/// [`elapsed`] for loops without an end, which stay smooth however long they run. After a day an
/// `f32` moves on in steps of half a frame, so take the time modulo the length of a round before it
/// becomes one:
///
/// ```
/// # use beui::motion::elapsed_exact;
/// # fn spinner(window: &mut gpui::Window, cx: &mut gpui::App) -> f32 {
/// const TURN_SECONDS: f64 = 0.8;
/// let seconds = elapsed_exact("spin", (), None, window, cx);
/// 360. * (seconds / TURN_SECONDS).fract() as f32
/// # }
/// ```
pub fn elapsed_exact(
    id: impl Into<ElementId>,
    key: impl PartialEq + Clone + 'static,
    run_for: Option<f32>,
    window: &mut Window,
    cx: &mut App,
) -> f64 {
    let now = now(cx);
    let state = window.use_keyed_state(id, cx, |_, _| (key.clone(), now));
    let start = state.update(cx, |state, _| {
        // NaN isn't even what it is itself, so it would change in every frame.
        if state.0 != key && key.clone() == key {
            *state = (key, now);
        }
        state.1
    });
    let elapsed = now - start;
    // As `f32`, like what callers compare with the same limit.
    if run_for.is_none_or(|limit| (elapsed as f32) < limit) {
        window.request_animation_frame();
    }
    elapsed
}

/// Whether `seconds` have passed since this was first called with `id`, or since `key` last changed.
/// The view rests until then, and is drawn again.
#[cfg_attr(not(feature = "all"), allow(dead_code))]
pub(crate) fn passed(
    id: &'static str,
    key: impl PartialEq + Clone + 'static,
    seconds: f32,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    // Times add up to a little less than they should.
    let left = seconds - elapsed(id, key, Some(0.), window, cx) - 1e-4;
    if left > 0. {
        let at = now(cx) + f64::from(left);
        window.with_id(id, |window| wake("wake", at, window, cx));
    }
    left <= 0.
}

/// Draws this view again when [`now`] gets to `at`: `request_animation_frame` for a time in which
/// nothing moves. Like that it has to be called in every frame, or it is forgotten.
pub(crate) fn wake(id: impl Into<ElementId>, at: f64, window: &mut Window, cx: &mut App) {
    let at = crate::env::frame_time(at, cx);
    let wait = Duration::from_secs_f64((at - now(cx)).max(0.));
    let view = window.current_view();
    let task = cx.spawn(async move |cx| {
        cx.background_executor().timer(wait).await;
        cx.update(|cx| cx.notify(view));
    });
    let state = window.use_keyed_state(id, cx, |_, _| None::<Task<()>>);
    state.update(cx, |state, _| *state = Some(task));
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
    /// The key that was passed in.
    pub key: K,
    /// How far in it is, and whether it is leaving.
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
    let now = now(cx);
    let state = window.use_keyed_state(id, cx, |_, _| None::<Vec<Item<K>>>);
    let (present, moving) = state.update(cx, |state, _| {
        let initial = state.is_none();
        let items = state.get_or_insert_default();
        let open = items.iter().filter(|item| item.open);
        if !open.map(|item| &item.key).eq(keys) {
            *items = merge(std::mem::take(items), keys, initial, now);
        }
        let mut present = SmallVec::with_capacity(items.len());
        let mut moving = false;
        items.retain_mut(|item| {
            let (target, transition) = if item.open { (1., enter) } else { (0., exit) };
            let (progress, arrived) = item.animated.step(target, transition, now);
            moving |= !arrived;
            let keep = item.open || !arrived;
            if keep {
                present.push(Present {
                    key: item.key.clone(),
                    presence: Presence {
                        progress,
                        open: item.open,
                    },
                    initial: item.initial,
                });
            }
            keep
        });
        (present, moving)
    });
    if moving {
        window.request_animation_frame();
    }
    present
}

/// An item of a [`presence_list`], there or still leaving.
struct Item<K> {
    key: K,
    open: bool,
    initial: bool,
    animated: Animated<f32>,
}

/// Items for `keys`, among which the ones that leave stay behind the neighbour they followed.
fn merge<K: Clone + PartialEq>(
    old: Vec<Item<K>>,
    keys: &[K],
    initial: bool,
    now: f64,
) -> Vec<Item<K>> {
    // Most keep their order, so each is looked for from behind the last one that was found.
    let mut places = vec![None; keys.len()];
    let mut after = 0;
    let stays: Vec<bool> = old
        .iter()
        .enumerate()
        .map(|(at, item)| {
            let found = (after..keys.len())
                .chain(0..after)
                .find(|&key| keys[key] == item.key && places[key].is_none());
            if let Some(key) = found {
                places[key] = Some(at);
                after = key + 1;
            }
            found.is_some()
        })
        .collect();
    let mut merged = Vec::with_capacity(old.len().max(keys.len()));
    let mut old: Vec<Option<Item<K>>> = old.into_iter().map(Some).collect();
    let mut next = 0;
    // Takes the ones that leave from `next` on, up to one that stays and hasn't been taken yet.
    let mut leave = |old: &mut Vec<Option<Item<K>>>, merged: &mut Vec<Item<K>>| {
        while let Some(slot) = old.get_mut(next) {
            match slot.take() {
                Some(item) if stays[next] => {
                    *slot = Some(item);
                    break;
                }
                Some(item) => merged.push(Item {
                    open: false,
                    ..item
                }),
                None => {}
            }
            next += 1;
        }
    };
    for (key, place) in keys.iter().zip(places) {
        leave(&mut old, &mut merged);
        let known = place.and_then(|at| old[at].take());
        merged.push(match known {
            Some(item) => Item { open: true, ..item },
            None => Item {
                key: key.clone(),
                open: true,
                initial,
                animated: Animated::new(0., now),
            },
        });
    }
    leave(&mut old, &mut merged);
    merged
}

/// A sine wave between 0 and 1 with the given period, for idle breathing.
pub fn oscillate(seconds: f32, period: f32) -> f32 {
    0.5 - 0.5 * (2. * PI * seconds / period).cos()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::prelude::*;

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

    /// Speed must be the slope of the distance for every kind of spring.
    #[test]
    fn a_motion_value_sets_off_at_its_speed_and_arrives() {
        for damping in [12., 20., 40.] {
            let physics = Transition::spring(100., damping, 1.);
            let mut value = MotionValue::new(2., 0.);
            value.animate(5., physics, 0.).with_velocity(-30.);
            assert!((value.step(0.0001) - 1.997).abs() < 1e-4);
            let mut now = 0.;
            while value.is_moving() {
                now += 0.016;
                value.step(now);
                assert!(now < 5., "{damping} never arrives");
            }
            assert_eq!((value.get(), value.target()), (5., Some(5.)));
        }
    }

    #[test]
    fn a_motion_value_remembers_its_speed_for_a_moment() {
        let mut value = MotionValue::new(0., 0.);
        assert_eq!(value.velocity(0.), 0.);
        value.set(1., 0.016);
        value.set(3., 0.032);
        assert!((value.velocity(0.032) - 125.).abs() < 0.1);
        assert!((value.velocity(0.048) - 125.).abs() < 0.1);
        assert_eq!(value.velocity(0.1), 0.);
        // Set again where it is, it stands still.
        value.set(3., 0.048);
        assert_eq!((value.velocity(0.048), value.target()), (0., None));
        value.set(9., 0.064);
        value.jump(7., 0.064);
        assert_eq!(value.velocity(0.064), 0.);
    }

    #[test]
    fn a_motion_value_keeps_its_exact_speed_behind_a_moving_target() {
        let physics = Transition::spring(260., 12., 0.6);
        let mut value = MotionValue::new(0., 0.);
        value.follow(10., physics, 0.);
        value.follow(10., physics, 0.05);
        let speed = value.run.unwrap().at(0.05).1;
        value.follow(12., physics, 0.05);
        assert_eq!(value.run.unwrap().at(0.05).1, speed);
        for frame in 0..400 {
            value.follow(12., physics, 0.05 + f64::from(frame) * 0.016);
        }
        assert_eq!((value.get(), value.is_moving()), (12., false));
    }

    #[test]
    fn a_motion_value_can_wait_and_take_any_transition() {
        let mut value = MotionValue::new(0., 0.);
        value.animate(10., Transition::tween(1., Ease::LINEAR).delay(1.), 0.);
        assert_eq!((value.step(1.), value.step(1.5)), (0., 5.));
        assert_eq!((value.step(2.), value.is_moving()), (10., false));
        value.animate(0., Transition::NONE, 2.);
        assert_eq!((value.step(2.), value.is_moving()), (0., false));
        value.animate(0., SPRING_PANEL.delay(1.), 2.);
        value.step(2.5);
        assert!(value.is_moving());
    }

    #[test]
    fn from_rest_forgets_the_speed_of_what_it_interrupts() {
        for spring in [SPRING_SWAP, SPRING_GLIDE] {
            let mut turned = Animated::new(0., 0.);
            turned.step(100., spring, 0.);
            let (from, _) = turned.step(100., spring, 0.05);
            turned.step(0., spring.from_rest(), 0.05);
            let (after, _) = turned.step(0., spring.from_rest(), 0.051);
            assert!(after < from, "{after} {from}");
            // The last step is too small to see.
            let Transition::Spring { cutoff, .. } = spring.from_rest() else {
                unreachable!()
            };
            let end = f64::from(cutoff.unwrap());
            let (before, moving) = turned.step(0., spring.from_rest(), 0.049 + end);
            assert!(before.abs() < 0.01 && !moving, "{before}");
            assert_eq!(turned.step(0., spring.from_rest(), 0.051 + end), (0., true));
        }
    }

    #[test]
    fn what_leaves_stays_behind_its_neighbour() {
        // What was there, with those that were leaving in capitals, the new keys, and the result.
        for (old, keys, expected) in [
            ("", "abc", "abc"),
            ("abc", "", "ABC"),
            ("abcd", "ad", "aBCd"),
            ("abcd", "bd", "AbCd"),
            ("abcd", "da", "daBC"),
            ("abc", "xab", "xabC"),
            ("abc", "xyz", "ABCxyz"),
            ("aBc", "abc", "abc"),
            ("aBCd", "adx", "aBCdx"),
            ("aBcd", "dc", "ABdc"),
        ] {
            let item = |key: char| Item {
                key: key.to_ascii_lowercase(),
                open: key.is_lowercase(),
                initial: true,
                animated: Animated::new(1., 0.),
            };
            let keys: Vec<char> = keys.chars().collect();
            let merged = merge(old.chars().map(item).collect(), &keys, false, 0.);
            for item in &merged {
                let known = old.to_lowercase().contains(item.key);
                assert_eq!(item.initial, known, "it keeps its state");
            }
            let shown = merged.iter().map(|item| match item.open {
                true => item.key,
                false => item.key.to_ascii_uppercase(),
            });
            assert_eq!(shown.collect::<String>(), expected, "{old} to {keys:?}");
        }
    }

    /// A share of nothing is NaN, and an app may show it before there is something to count.
    #[gpui::test]
    fn what_is_no_number_or_endless_rests(cx: &mut gpui::TestAppContext) {
        use crate::testing::{frames, set, window};
        const ODD: [f32; 5] = [1., f32::NAN, f32::INFINITY, f32::NAN, 2.];

        let cx = window(
            None,
            |window, cx| {
                let odd = ODD[cx.global::<crate::testing::Test>().state];
                let fade = Transition::tween(0.2, Ease::OUT);
                let shown = [
                    animated("tween", odd, fade, window, cx),
                    animated("spring", odd, SPRING_PANEL, window, cx),
                    animated("pixels", px(odd), fade, window, cx).into(),
                    animated("array", [odd, 3.], SPRING_PANEL, window, cx)[0],
                    follow("follow", odd, SPRING_PANEL, window, cx),
                    follow_moving("moving", odd, SPRING_PANEL, window, cx),
                ];
                elapsed("elapsed", odd, Some(0.5), window, cx);
                gpui::div().when(
                    shown.iter().all(|shown| shown.total_cmp(&odd).is_eq()),
                    |this| this.debug_selector(|| "there".into()),
                )
            },
            cx,
        );
        for (state, odd) in ODD.iter().enumerate() {
            set(cx, state);
            frames(cx, 200);
            assert_eq!(frames(cx, 5), 0, "{odd}");
            assert!(cx.debug_bounds("there").is_some(), "{odd}");
        }

        let mut value = MotionValue::new(0., 0.);
        for (step, to) in ODD.into_iter().enumerate() {
            let now = step as f64 * 9.;
            value.follow(to, SPRING_PANEL, now);
            value.follow(to, SPRING_PANEL, now + 8.);
            assert_eq!(
                (value.get().total_cmp(&to).is_eq(), value.is_moving()),
                (true, false)
            );
            value.animate(to, SPRING_PANEL, now + 8.).step(now + 16.);
            assert!(!value.is_moving(), "{to}");
        }
    }

    #[gpui::test]
    fn waiting_draws_only_at_the_end(cx: &mut gpui::TestAppContext) {
        use gpui::{Context, IntoElement, Render, div};
        use std::{cell::Cell, rc::Rc};

        struct Waits(Rc<Cell<(usize, usize, bool)>>);

        impl Render for Waits {
            fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let (key, drawn, _) = self.0.get();
                self.0
                    .set((key, drawn + 1, passed("wait", key, 0.5, window, cx)));
                div()
            }
        }

        let seen = Rc::new(Cell::default());
        let waits = Waits(seen.clone());
        let (_, cx) = cx.add_window_view(move |_, _| waits);
        // It starts again with another key, also halfway.
        for (key, frames) in [(1, 31), (2, 10), (3, 31)] {
            seen.set((key, 0, false));
            cx.update(|window, _| window.refresh());
            cx.run_until_parked();
            for frame in 1..=frames {
                assert_eq!(seen.get(), (key, 1, false), "at frame {frame}");
                cx.executor().advance_clock(Duration::from_millis(16));
                assert_eq!(cx.update(|window, cx| window.simulate_next_frame(cx)), 0);
                cx.run_until_parked();
            }
        }
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.run_until_parked();
        assert_eq!(seen.get(), (3, 2, true));
        cx.executor().advance_clock(Duration::from_secs(5));
        cx.run_until_parked();
        assert_eq!(seen.get(), (3, 2, true));
    }

    /// In an app that stays open over a long weekend.
    #[gpui::test]
    fn a_loop_moves_evenly_after_days(cx: &mut gpui::TestAppContext) {
        use crate::testing::{frames, window};
        thread_local!(static SHOWN: std::cell::Cell<f64> = const { std::cell::Cell::new(0.) });

        let page = |window: &mut Window, cx: &mut App| {
            SHOWN.set(elapsed_exact("loop", (), None, window, cx));
            gpui::Empty
        };
        let cx = window(None, page, cx);
        cx.executor()
            .advance_clock(Duration::from_secs(4 * 24 * 3600));
        frames(cx, 1);
        for _ in 0..20 {
            let before = SHOWN.get();
            frames(cx, 1);
            let step = SHOWN.get() - before;
            assert!((step - 0.016).abs() < 1e-6, "{step}");
        }
    }
}

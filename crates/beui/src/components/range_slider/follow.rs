//! `motion`'s `useSpring`: a value that keeps chasing another one.

use crate::prelude::*;

/// Where a damped spring is after `t` seconds, and its speed. For `[stiffness, damping, mass]`
/// that don't bounce.
pub(super) fn spring(
    [stiffness, damping, mass]: [f64; 3],
    [from, to]: [f64; 2],
    velocity: f64,
    t: f64,
) -> (f64, f64) {
    let decay = damping / (2. * mass);
    let root = (decay * decay - stiffness / mass).sqrt();
    let (slow, fast) = (root - decay, -root - decay);
    let distance = from - to;
    let a = (velocity - fast * distance) / (slow - fast);
    let (a, b) = (a * (slow * t).exp(), (distance - a) * (fast * t).exp());
    (to + a + b, slow * a + fast * b)
}

/// Dragged fills and thumbs, which follow without ever rebounding: beUI's `SPRING_GLIDE`.
const GLIDE: [f64; 3] = [700., 50., 0.5];

struct Follower {
    from: f64,
    to: f64,
    velocity: f64,
    since: f64,
    /// The target to take up on the frame after this time.
    next: (f64, f64),
}

impl Follower {
    /// Where it is, and whether it has more to do.
    fn step(&mut self, target: f64, late: bool, physics: [f64; 3], now: f64) -> (f64, bool) {
        let (mut x, mut speed) = spring(
            physics,
            [self.from, self.to],
            self.velocity,
            now - self.since,
        );
        if speed.abs() <= 0.01 && (x - self.to).abs() <= 0.001 {
            (x, speed) = (self.to, 0.);
        }
        let mut goal = target;
        if late {
            goal = if now > self.next.1 {
                self.next.0
            } else {
                self.to
            };
            if self.next.0 != target {
                self.next = (target, now);
            }
        }
        if goal != self.to {
            (self.from, self.to) = (x, goal);
            (self.velocity, self.since) = (speed, now);
        }
        (x, x != self.to || self.to != target)
    }
}

/// `target`, chased by a spring that doesn't bounce. Unlike [`animated`] it keeps the spring's
/// exact speed when the target moves, however often that is. `late` lets it notice the target on
/// the next frame, as `useSpring` does with what React has rendered.
pub(super) fn follow(
    id: &'static str,
    target: f32,
    physics: [f64; 3],
    late: bool,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let now = motion::now(cx);
    let target = f64::from(target);
    let state = window.use_keyed_state(id, cx, |_, _| Follower {
        from: target,
        to: target,
        velocity: 0.,
        since: now,
        next: (target, now),
    });
    let (x, moves) = state.update(cx, |state, _| state.step(target, late, physics, now));
    if moves {
        window.request_animation_frame();
    }
    x as f32
}

/// `percent`, as the fill and thumb of a slider follow it.
pub(super) fn glide(percent: f32, window: &mut Window, cx: &mut App) -> f32 {
    if motion::reduced_motion(cx) {
        percent
    } else {
        follow("glide", percent, GLIDE, true, window, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn springs_start_where_they_are_told() {
        let (x, speed) = spring([500., 40., 0.6], [10., 0.], -30., 0.);
        assert!((x - 10.).abs() < 1e-9 && (speed + 30.).abs() < 1e-9);
        let (x, _) = spring([500., 40., 0.6], [10., 0.], -30., 2.);
        assert!(x.abs() < 1e-6);
    }

    /// Ten moves of a pointer, a frame apart. The end was measured in Chrome.
    #[test]
    fn a_moving_target_is_chased_without_losing_speed() {
        let mut follower = Follower {
            from: 28.,
            to: 28.,
            velocity: 0.,
            since: 0.,
            next: (28., 0.),
        };
        let mut x = 0.;
        for frame in 1..=11 {
            let now = f64::from(frame) * 0.016;
            follower.step(follower.next.0, true, GLIDE, now);
            let target =
                [33., 38., 43., 48., 53., 58., 63., 68., 73., 78., 78.][frame as usize - 1];
            (x, _) = follower.step(target, true, GLIDE, now);
        }
        assert!((60. + 3.44 * x - 249.1).abs() < 0.1, "{x}");
        assert_eq!(follower.step(78., true, GLIDE, 9.), (78., false));
    }
}

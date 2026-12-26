//! A number that is set by hand and by springs in turn, and hands its speed from one to the
//! other: `useMotionValue` with `animate` in the `motion` package.

use crate::motion::Transition;

/// Older movement than this doesn't count towards the speed, in seconds.
const MEMORY: f64 = 0.03;

#[derive(Clone, Debug)]
pub(super) struct MotionValue {
    value: f32,
    updated: f64,
    /// The value of the frame before, and when that was set.
    before: Option<(f32, f64)>,
    spring: Option<Spring>,
}

#[derive(Clone, Debug)]
struct Spring {
    from: f32,
    to: f32,
    velocity: f32,
    started: f64,
    stiffness: f32,
    damping: f32,
    mass: f32,
    rest: Option<f32>,
}

impl MotionValue {
    pub fn new(value: f32, now: f64) -> Self {
        Self {
            value,
            updated: now,
            before: None,
            spring: None,
        }
    }

    pub fn get(&self) -> f32 {
        self.value
    }

    /// Moves it, as a pointer does.
    pub fn set(&mut self, value: f32, now: f64) {
        self.stop();
        self.update(value, now);
    }

    /// Puts it somewhere else, at rest.
    pub fn jump(&mut self, value: f32, now: f64) {
        *self = Self::new(value, now);
    }

    /// Stops where it is. For a moment it still has the speed it had.
    pub fn stop(&mut self) {
        self.spring = None;
    }

    pub fn is_springing(&self) -> bool {
        self.spring.is_some()
    }

    /// Per second.
    pub fn velocity(&self, now: f64) -> f32 {
        match self.before {
            Some((before, at)) if now - self.updated <= MEMORY && self.updated > at => {
                (self.value - before) / (self.updated - at).min(MEMORY) as f32
            }
            _ => 0.,
        }
    }

    /// Springs to `to` from where it is. `transition` must be a spring. It arrives when it is
    /// `rest` away and slow, or as close as `motion` has it by default.
    pub fn spring_to(
        &mut self,
        to: f32,
        velocity: f32,
        transition: Transition,
        rest: Option<f32>,
        now: f64,
    ) {
        let Transition::Spring {
            stiffness,
            damping,
            mass,
            ..
        } = transition
        else {
            return self.jump(to, now);
        };
        self.spring = Some(Spring {
            from: self.value,
            to,
            velocity,
            started: now,
            stiffness,
            damping,
            mass,
            rest,
        });
    }

    /// Moves a spring on to `now`. Returns whether it has just arrived.
    pub fn step(&mut self, now: f64) -> bool {
        let Some(spring) = &self.spring else {
            return false;
        };
        let (value, arrived) = spring.at((now - spring.started).max(0.) as f32);
        self.update(value, now);
        if arrived {
            self.spring = None;
        }
        arrived
    }

    fn update(&mut self, value: f32, now: f64) {
        if now != self.updated {
            self.before = Some((self.value, self.updated));
        }
        self.value = value;
        self.updated = now;
    }
}

impl Spring {
    fn at(&self, t: f32) -> (f32, bool) {
        let natural = (self.stiffness / self.mass).sqrt();
        let ratio = self.damping / (2. * (self.stiffness * self.mass).sqrt());
        let decay = ratio * natural;
        let start = self.from - self.to;
        // Distance from the target is `envelope * (start * c + b * s)`.
        let b = self.velocity + decay * start;
        let envelope = (-decay * t).exp();
        let (distance, speed) = if ratio < 1. {
            let angular = natural * (1. - ratio * ratio).sqrt();
            let (s, c) = (angular * t).sin_cos();
            let distance = envelope * (start * c + b / angular * s);
            let slope = envelope * (b * c - start * angular * s);
            (distance, slope - decay * distance)
        } else if ratio == 1. {
            let distance = envelope * (start + b * t);
            (distance, envelope * b - decay * distance)
        } else {
            let angular = natural * (ratio * ratio - 1.).sqrt();
            let x = angular * t;
            // `envelope` times sinh and cosh, which would overflow on their own.
            let (rise, fall) = ((x - decay * t).exp() / 2., (-x - decay * t).exp() / 2.);
            let (s, c) = (rise - fall, rise + fall);
            let distance = start * c + b / angular * s;
            (distance, b * c + start * angular * s - decay * distance)
        };
        // Where `motion` lets go: closer for short trips.
        let (rest_speed, rest_distance) = if start.abs() < 5. {
            (0.01, 0.005)
        } else {
            (2., 0.5)
        };
        if speed.abs() <= rest_speed && distance.abs() <= self.rest.unwrap_or(rest_distance) {
            (self.to, true)
        } else {
            (self.to + distance, false)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Speed must be the slope of the distance for every kind of spring.
    #[test]
    fn springs_start_with_their_speed_and_arrive() {
        for damping in [12., 20., 40.] {
            let spring = Transition::spring(100., damping, 1.);
            let mut value = MotionValue::new(2., 0.);
            value.spring_to(5., -30., spring, None, 0.);
            value.step(0.0001);
            assert!((value.get() - 1.997).abs() < 1e-4, "{}", value.get());
            let mut now = 0.;
            while value.is_springing() {
                now += 0.016;
                value.step(now);
                assert!(now < 5., "{damping} never arrives");
            }
            assert_eq!(value.get(), 5.);
        }
    }

    #[test]
    fn speed_is_remembered_for_a_moment() {
        let mut value = MotionValue::new(0., 0.);
        value.set(1., 0.016);
        value.set(3., 0.032);
        assert!((value.velocity(0.032) - 125.).abs() < 0.1);
        assert_eq!(value.velocity(0.1), 0.);
        value.jump(7., 0.032);
        assert_eq!(value.velocity(0.032), 0.);
    }
}

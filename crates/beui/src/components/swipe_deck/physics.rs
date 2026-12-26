//! Values that move as `motion`'s do when code starts and stops them: with a speed of their own,
//! which the core's `animated` can't be given.

/// How a spring pulls.
#[derive(Clone, Copy)]
pub(super) struct Physics {
    pub stiffness: f32,
    pub damping: f32,
    pub mass: f32,
    /// The distance and speed at which it counts as settled. By default that depends on the way.
    pub rest: Option<(f32, f32)>,
}

impl Physics {
    pub const fn new(stiffness: f32, damping: f32, mass: f32) -> Self {
        Self {
            stiffness,
            damping,
            mass,
            rest: None,
        }
    }

    /// For [`Chase`], which only settles when no difference is left to see.
    pub const fn fine(self) -> Self {
        Self {
            rest: Some((0.001, 0.01)),
            ..self
        }
    }
}

#[derive(Clone, Copy)]
struct Spring {
    from: f32,
    to: f32,
    velocity: f32,
    since: f64,
    physics: Physics,
}

impl Spring {
    /// Position, speed, and whether it has settled.
    fn at(&self, now: f64) -> (f32, f32, bool) {
        let Physics {
            stiffness,
            damping,
            mass,
            rest,
        } = self.physics;
        let t = (now - self.since) as f32;
        let distance = self.from - self.to;
        let decay = damping / (2. * mass);
        let square = stiffness / mass - decay * decay;
        // Nothing here is damped so exactly that the two cases meet.
        let turn = square.abs().sqrt().max(1e-3);
        let lead = (self.velocity + decay * distance) / turn;
        let (left, speed) = if square > 0. {
            let (sin, cos) = (turn * t).sin_cos();
            let left = lead * sin + distance * cos;
            (left, turn * (lead * cos - distance * sin) - decay * left)
        } else {
            let (sinh, cosh) = ((turn * t).min(70.).sinh(), (turn * t).min(70.).cosh());
            let left = lead * sinh + distance * cosh;
            (left, turn * (lead * cosh + distance * sinh) - decay * left)
        };
        let fade = (-decay * t).exp();
        let (left, speed) = (left * fade, speed * fade);
        let near = if distance.abs() < 5. {
            (0.005, 0.01)
        } else {
            (0.5, 2.)
        };
        let (rest, slow) = rest.unwrap_or(near);
        if left.abs() <= rest && speed.abs() <= slow {
            (self.to, 0., true)
        } else {
            (self.to + left, speed, false)
        }
    }
}

/// `motion`'s `MotionValue`: a number that knows how fast it changes, and may be on a spring.
pub(super) struct Moving {
    value: f32,
    updated: f64,
    /// What it was before the time it was last set, and since when.
    before: Option<(f32, f64)>,
    spring: Option<Spring>,
}

impl Moving {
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

    /// Whether that changed it.
    pub fn set(&mut self, value: f32, now: f64) -> bool {
        if self.updated != now {
            self.before = Some((self.value, self.updated));
        }
        self.updated = now;
        std::mem::replace(&mut self.value, value) != value
    }

    /// Per second, between the last two times it was set. 0 if that is a while ago.
    pub fn velocity(&self, now: f64) -> f32 {
        const RECENT: f64 = 0.03;
        let Some((before, since)) = self.before else {
            return 0.;
        };
        let span = (self.updated - since).min(RECENT);
        if span <= 0. || now - self.updated > RECENT {
            return 0.;
        }
        (self.value - before) / span as f32
    }

    pub fn spring_to(&mut self, to: f32, velocity: f32, physics: Physics, now: f64) {
        self.spring = Some(Spring {
            from: self.value,
            to,
            velocity,
            since: now,
            physics,
        });
    }

    pub fn stop(&mut self) {
        self.spring = None;
    }

    pub fn moves(&self) -> bool {
        self.spring.is_some()
    }

    /// Follows its spring to where that is `now`, and says whether that changed it.
    pub fn tick(&mut self, now: f64) -> bool {
        let Some(spring) = self.spring else {
            return false;
        };
        let (value, _, settled) = spring.at(now);
        if settled {
            self.spring = None;
        }
        self.set(value, now)
    }
}

/// `useSpring`: a number on a spring behind another one, which changes from frame to frame.
#[derive(Default)]
pub(super) struct Chase {
    value: f32,
    target: f32,
    spring: Option<Spring>,
}

impl Chase {
    pub fn get(&self) -> f32 {
        self.value
    }

    pub fn moves(&self) -> bool {
        self.spring.is_some()
    }

    pub fn jump(&mut self, value: f32) {
        *self = Self {
            value,
            target: value,
            spring: None,
        };
    }

    pub fn tick(&mut self, target: f32, physics: Physics, now: f64) {
        let mut velocity = 0.;
        if let Some(spring) = self.spring {
            let (value, speed, settled) = spring.at(now);
            (self.value, velocity) = (value, speed);
            if settled {
                self.spring = None;
            }
        }
        if self.target != target {
            self.target = target;
            self.spring = (self.value != target).then_some(Spring {
                from: self.value,
                to: target,
                velocity,
                since: now,
                physics,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOOSE: Physics = Physics::new(320., 16., 0.8);
    const STIFF: Physics = Physics::new(180., 30., 0.6);

    #[test]
    fn a_spring_sets_off_at_the_speed_it_is_given_and_arrives() {
        for physics in [LOOSE, STIFF] {
            let mut x = Moving::new(100., 0.);
            x.spring_to(0., 500., physics, 0.);
            assert!(x.tick(0.001));
            assert!((x.get() - 100.5).abs() < 0.1, "{}", x.get());
            for frame in 1..200 {
                x.tick(f64::from(frame) * 0.016);
            }
            assert_eq!(x.get(), 0.);
            assert!(!x.moves());
        }
    }

    #[test]
    fn speed_is_that_of_the_last_change() {
        let mut x = Moving::new(0., 0.);
        assert_eq!(x.velocity(0.), 0.);
        x.set(8., 0.016);
        assert!((x.velocity(0.016) - 500.).abs() < 0.1);
        assert!((x.velocity(0.032) - 500.).abs() < 0.1);
        assert_eq!(x.velocity(0.048), 0.);
        // Set again where it is, it stands still.
        x.set(8., 0.032);
        assert_eq!(x.velocity(0.032), 0.);
    }

    #[test]
    fn a_chase_keeps_its_speed_when_the_target_moves() {
        let mut chase = Chase::default();
        chase.tick(10., LOOSE.fine(), 0.);
        chase.tick(10., LOOSE.fine(), 0.05);
        let speed = chase.spring.unwrap().at(0.05).1;
        chase.tick(12., LOOSE.fine(), 0.05);
        assert_eq!(chase.spring.unwrap().at(0.05).1, speed);
        for frame in 0..400 {
            chase.tick(12., LOOSE.fine(), 0.05 + f64::from(frame) * 0.016);
        }
        assert_eq!(chase.get(), 12.);
    }
}

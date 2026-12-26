//! How a flicked scale slows down: `motion`'s inertia, which it uses after a drag.

/// The share of a second's movement that a flick still travels.
const POWER: f64 = 0.22;
/// Milliseconds in which the rest of the way shrinks to a third.
const TIME_CONSTANT: f64 = 320.;
/// `motion` works out how long a movement takes in steps of this many milliseconds, and only
/// notices at one that an end was passed.
const SAMPLE: f64 = 50.;
const LONGEST: f64 = 20_000.;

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

/// The movement after a release. Times are in milliseconds.
#[derive(Clone, Copy, Debug)]
pub(super) struct Coast {
    target: f64,
    amplitude: f64,
    /// When an end was passed, where that was, the end, and the speed there.
    caught: Option<(f64, [f64; 2], f64)>,
    duration: f64,
}

impl Coast {
    pub fn new(origin: f64, velocity: f64, min: f64, max: f64) -> Self {
        let amplitude = POWER * velocity;
        let mut coast = Self {
            target: origin + amplitude,
            amplitude,
            caught: None,
            duration: 0.,
        };
        loop {
            let t = coast.duration;
            if coast.caught.is_none() {
                let (x, _) = coast.slide(t);
                if x < min || x > max {
                    let before = (t - 5.).max(0.);
                    let speed = if t > before {
                        (coast.friction(t) - coast.friction(before)) / (t - before) * 1000.
                    } else {
                        0.
                    };
                    let end = if (min - x).abs() < (max - x).abs() {
                        min
                    } else {
                        max
                    };
                    coast.caught = Some((t, [x, end], speed));
                }
            }
            if coast.sample(t).1 || t >= LONGEST {
                return coast;
            }
            coast.duration += SAMPLE;
        }
    }

    fn friction(&self, t: f64) -> f64 {
        self.target - self.amplitude * (-t / TIME_CONSTANT).exp()
    }

    fn slide(&self, t: f64) -> (f64, bool) {
        let x = self.friction(t);
        if (x - self.target).abs() <= 1. {
            (self.target, true)
        } else {
            (x, false)
        }
    }

    fn sample(&self, t: f64) -> (f64, bool) {
        match self.caught {
            Some((at, [from, to], velocity)) if t >= at => {
                let since = (t - at) / 1000.;
                let (x, speed) = spring([200., 40., 1.], [from, to], velocity, since);
                if speed.abs() <= 10. && (x - to).abs() <= 1. {
                    (to, true)
                } else {
                    (x, false)
                }
            }
            _ => self.slide(t),
        }
    }

    /// Where it is, and whether it has come to rest.
    pub fn at(&self, t: f64) -> (f64, bool) {
        (self.sample(t).0, t >= self.duration)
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

    #[test]
    fn a_flick_travels_its_share_and_stops() {
        let coast = Coast::new(-100., -500., -1000., 0.);
        assert!((coast.at(320.).0 - (-210. + 110. / std::f64::consts::E)).abs() < 1e-9);
        assert_eq!(coast.at(coast.duration), (-210., true));
        assert_eq!(coast.duration % SAMPLE, 0.);
    }

    #[test]
    fn an_end_catches_a_flick() {
        let coast = Coast::new(-50., 2000., -1000., 0.);
        assert_eq!(coast.at(coast.duration), (0., true));
        // Past the end for a moment, and never beyond where the flick was going.
        let furthest = (0..200).map(|i| coast.at(f64::from(i) * 16.).0);
        let furthest = furthest.fold(f64::MIN, f64::max);
        assert!(furthest > 0. && furthest < 390., "{furthest}");
    }

    #[test]
    fn a_release_past_the_end_comes_back() {
        let coast = Coast::new(4., 0., -1000., 0.);
        assert_eq!(coast.at(0.).0, 4.);
        assert_eq!(coast.at(coast.duration), (0., true));
        assert!(Coast::new(-20., 0., -1000., 0.).at(16.).1);
    }
}

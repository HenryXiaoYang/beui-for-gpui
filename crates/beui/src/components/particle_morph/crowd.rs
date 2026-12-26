//! The dots: where each one goes, and how it moves there. Positions are in pixels of the canvas.

/// Share of the morph between the first and the last dot leaving.
const SPREAD: f64 = 0.28;
/// Below 1 a dot runs slightly past its place and comes back, like something with weight.
const DAMPING: f64 = 0.82;
/// Sideways pull in flight, as a share of the pull home, and what a dot adds to that.
const SWIRL: f64 = 0.25;
const SWIRL_SPREAD: f64 = 0.45;
/// Distance from home under which that pull fades away.
const SWIRL_FADE: f64 = 40.;
/// Strength of the pointer's push, against the pull home.
const PUSH: f64 = 1.1;
/// Outward speed a press gives the dots under it, and its reach as a share of the pointer's.
const BURST_SPEED: f64 = 900.;
const BURST_REACH: f64 = 2.2;

pub(super) type Point = [f64; 2];

#[derive(Clone, Copy, Debug)]
struct Dot {
    at: Point,
    velocity: Point,
    /// Where it is pulled now, and where once `wait` seconds have passed.
    home: Point,
    next: Point,
    wait: f64,
    random: f64,
}

/// The pointer's push.
#[derive(Clone, Copy, Debug)]
pub(super) struct Push {
    pub at: Point,
    pub radius: f64,
}

#[derive(Default)]
pub(super) struct Crowd(Vec<Dot>);

/// A fixed random number for `n`, from 0 to 1.
fn hash(n: usize) -> f64 {
    let mut t = (n as u32 ^ 0x9e37_79b9).wrapping_mul(0x85eb_ca6b);
    t ^= t >> 13;
    t = t.wrapping_mul(0xc2b2_ae35);
    f64::from(t ^ (t >> 16)) / 4_294_967_296.
}

/// Indices of `points` from left to right with some noise.
fn order(points: impl Iterator<Item = Point>, seed: usize, noise: f64) -> Vec<usize> {
    let mut keys: Vec<(f64, usize)> = points
        .enumerate()
        .map(|(index, [x, _])| (x + hash(index + seed) * noise, index))
        .collect();
    keys.sort_by(|a, b| a.0.total_cmp(&b.0));
    keys.into_iter().map(|(_, index)| index).collect()
}

impl Crowd {
    pub fn points(&self) -> impl Iterator<Item = Point> {
        self.0.iter().map(|dot| dot.at)
    }

    /// Gives every dot a place in a new shape. Both sides are ordered left to right, so that the
    /// crowd moves together instead of crossing itself. Missing dots split off others, and spare
    /// ones share a place. They leave over a part of `duration` seconds, or are there at once.
    pub fn form(&mut self, points: &[Point], width: f64, duration: Option<f64>) {
        if points.is_empty() {
            self.0.clear();
            return;
        }
        let born = self.0.len();
        for (index, point) in points.iter().enumerate().skip(born) {
            let random = hash(index);
            let from = match born {
                0 => *point,
                _ => self.0[(random * born as f64) as usize].at,
            };
            self.0.push(Dot {
                at: from,
                velocity: [0.; 2],
                home: from,
                next: from,
                wait: 0.,
                random,
            });
        }
        let noise = width * 0.12;
        let places = order(points.iter().copied(), 7919, noise);
        let count = self.0.len();
        for (index, dot) in order(self.points(), 104_729, noise).into_iter().enumerate() {
            let place = points[places[index * places.len() / count]];
            let dot = &mut self.0[dot];
            dot.next = place;
            match duration {
                Some(duration) => {
                    let share = index as f64 / count as f64;
                    dot.wait = (share * 0.7 + dot.random * 0.3) * duration * SPREAD;
                }
                None => {
                    dot.wait = 0.;
                    dot.land(place);
                }
            }
        }
    }

    /// Moves every dot by `dt` seconds. Returns whether any is still moving.
    pub fn step(&mut self, dt: f64, duration: f64, push: Option<Push>) -> bool {
        let pace = 9.5 / duration.max(0.1);
        let mut moving = false;
        for dot in &mut self.0 {
            if dot.wait > 0. {
                dot.wait -= dt;
                moving = true;
            }
            if dot.wait <= 0. {
                dot.home = dot.next;
            }
            // Dots differ a little in weight, so that they never land in one block.
            let omega = pace * (0.85 + dot.random * 0.4);
            let pull = omega * omega;
            let [dx, dy] = [0, 1].map(|axis| dot.home[axis] - dot.at[axis]);
            // Dots curve on the way and land straight.
            let curve = ((dx.abs() + dy.abs()) / SWIRL_FADE).min(1.);
            let turn = if dot.random * 97. % 1. < 0.5 { -1. } else { 1. };
            let swirl = (SWIRL + SWIRL_SPREAD * dot.random) * turn * curve;
            let mut force = [pull * (dx - dy * swirl), pull * (dy + dx * swirl)];
            if let Some(push) = push {
                let away = [0, 1].map(|axis| dot.at[axis] - push.at[axis]);
                let distance = length(away);
                if distance < push.radius {
                    // Scaled by the pull home, so that the hole has the same size at any duration.
                    let strength = pull * PUSH * (push.radius - distance) / distance;
                    force = [0, 1].map(|axis| force[axis] + away[axis] * strength);
                }
            }
            let drag = (-2. * DAMPING * omega * dt).exp();
            for axis in [0, 1] {
                dot.velocity[axis] = (dot.velocity[axis] + force[axis] * dt) * drag;
                dot.at[axis] += dot.velocity[axis] * dt;
            }
            moving |= dot.velocity[0].abs() + dot.velocity[1].abs() > 1.5
                || (push.is_none() && dx.abs() + dy.abs() > 0.3);
        }
        moving
    }

    /// Puts every dot exactly where it is pulled.
    pub fn rest(&mut self) {
        for dot in &mut self.0 {
            dot.land(dot.home);
        }
    }

    /// Throws the dots around a press outward.
    pub fn burst(&mut self, push: Push) {
        let reach = push.radius * BURST_REACH;
        for dot in &mut self.0 {
            let away = [0, 1].map(|axis| dot.at[axis] - push.at[axis]);
            let distance = length(away);
            if distance <= reach {
                let near = 1. - distance / reach;
                let speed = BURST_SPEED * near * (0.6 + dot.random * 0.8) / distance;
                for axis in [0, 1] {
                    dot.velocity[axis] += away[axis] * speed;
                }
            }
        }
    }
}

impl Dot {
    fn land(&mut self, at: Point) {
        self.at = at;
        self.home = at;
        self.velocity = [0.; 2];
    }
}

/// Never 0, so that it can be divided by.
fn length([x, y]: Point) -> f64 {
    match x.hypot(y) {
        0. => 0.01,
        length => length,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f64 = 1. / 60.;

    fn grid(count: usize, at: f64) -> Vec<Point> {
        (0..count)
            .map(|i| [at + (i % 10) as f64 * 4., (i / 10) as f64 * 4.])
            .collect()
    }

    fn sorted(points: impl Iterator<Item = Point>) -> Vec<Point> {
        let mut points: Vec<_> = points.collect();
        points.sort_by(|a, b| a.partial_cmp(b).expect("finite"));
        points
    }

    /// Runs it until it rests, and returns how many frames that took.
    fn run(crowd: &mut Crowd, push: Option<Push>) -> usize {
        let frames = (1..2000).find(|_| !crowd.step(FRAME, 0.9, push));
        frames.expect("comes to rest")
    }

    #[test]
    fn every_place_gets_a_dot() {
        let mut crowd = Crowd::default();
        crowd.form(&grid(100, 0.), 200., None);
        assert_eq!(sorted(crowd.points()), sorted(grid(100, 0.).into_iter()));
        for count in [250, 30] {
            crowd.form(&grid(count, 100.), 200., Some(0.9));
            let frames = run(&mut crowd, None);
            assert!((40..150).contains(&frames), "{frames}");
            crowd.rest();
            let mut places = sorted(crowd.points());
            places.dedup();
            assert_eq!(places, sorted(grid(count, 100.).into_iter()));
        }
        // Spare dots stay, to be used again.
        assert_eq!(crowd.points().count(), 250);
        crowd.form(&[], 200., Some(0.9));
        assert_eq!(crowd.points().count(), 0);
    }

    #[test]
    fn the_pointer_makes_a_hole_that_closes_again() {
        let mut crowd = Crowd::default();
        crowd.form(&grid(100, 0.), 200., None);
        let push = Push {
            at: [18., 18.],
            radius: 12.,
        };
        crowd.burst(push);
        run(&mut crowd, Some(push));
        let away = |[x, y]: Point| (x - 18.).hypot(y - 18.);
        let nearest = crowd.points().map(away).fold(f64::MAX, f64::min);
        assert!(nearest > 5., "{nearest}");
        run(&mut crowd, None);
        crowd.rest();
        assert_eq!(sorted(crowd.points()), sorted(grid(100, 0.).into_iter()));
    }

    #[test]
    fn a_dot_right_under_the_pointer_stays_finite() {
        let mut crowd = Crowd::default();
        crowd.form(&[[5., 5.]], 10., None);
        let push = Push {
            at: [5., 5.],
            radius: 48.,
        };
        crowd.burst(push);
        crowd.step(FRAME, 0., Some(push));
        assert!(crowd.points().all(|[x, y]| x.is_finite() && y.is_finite()));
    }
}

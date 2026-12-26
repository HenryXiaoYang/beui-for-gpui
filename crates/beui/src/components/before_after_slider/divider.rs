use crate::motion::{Ease, SPRING_GLIDE, SPRING_MOUSE, Transition};

/// Divider speed, in percent of the width per second, that reaches the full bend.
const BEND_SPEED: f32 = 250.;
/// How far, in percent, the hint sweeps each way, how long it takes and when it starts.
const HINT_REACH: f32 = 10.;
const HINT_DURATION: f64 = 1.6;
const HINT_DELAY: f64 = 0.25;
/// `motion` measures the speed of a value over at most this long, and forgets older ones.
const MEMORY: f64 = 0.03;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Travel {
    Still,
    /// To a target on a spring, with the speed it has now.
    Glide {
        to: f32,
        speed: f32,
        near: bool,
    },
    /// Out from here and back, since a time.
    Hint {
        from: f32,
        since: f64,
    },
}

/// Where the divider is and how much its line bends.
///
/// The line bends like a rope held at the handle: its middle follows the divider and its ends
/// trail behind, more the faster it moves, then it wobbles straight when it stops.
#[derive(Debug)]
pub(super) struct Divider {
    /// In percent of the width.
    pub at: f32,
    /// From -1 to 1, past them when it swings.
    pub bend: f32,
    pub hint_done: bool,
    travel: Travel,
    bend_speed: f32,
    pull: f32,
    stepped: f64,
    updated: f64,
    /// The position before the last update, and when it was set. Nothing after a jump.
    before: Option<(f32, f64)>,
}

impl Divider {
    pub fn new(at: f32, hint: bool, now: f64) -> Self {
        Self {
            at,
            bend: 0.,
            hint_done: !hint,
            travel: Travel::Still,
            bend_speed: 0.,
            pull: 0.,
            stepped: now,
            updated: now,
            before: None,
        }
    }

    pub fn moving(&self) -> bool {
        self.travel != Travel::Still
            || self.pull != 0.
            || self.bend != 0.
            || self.before.is_some_and(|(before, _)| before != self.at)
    }

    pub fn set(&mut self, at: f32, now: f64) {
        self.travel = Travel::Still;
        self.update(at, now);
    }

    /// Goes there without the line noticing.
    pub fn jump(&mut self, at: f32, now: f64) {
        self.set(at, now);
        self.before = None;
    }

    pub fn glide(&mut self, to: f32, now: f64) {
        self.travel = Travel::Glide {
            to,
            speed: self.speed(now),
            near: (to - self.at).abs() < 5.,
        };
    }

    pub fn hint(&mut self, now: f64) {
        if !self.hint_done && !self.hinting() {
            self.travel = Travel::Hint {
                from: self.at,
                since: now,
            };
        }
    }

    pub fn hinting(&self) -> bool {
        matches!(self.travel, Travel::Hint { .. })
    }

    /// Takes the hint back, to play it again another time.
    pub fn withdraw_hint(&mut self, now: f64) {
        if let Travel::Hint { from, .. } = self.travel {
            self.jump(from, now);
        }
    }

    fn update(&mut self, at: f32, now: f64) {
        if now > self.updated {
            self.before = Some((self.at, self.updated));
        }
        (self.at, self.updated) = (at, now);
    }

    fn speed(&self, now: f64) -> f32 {
        match self.before {
            Some((before, then)) if now - self.updated <= MEMORY => {
                (self.at - before) / (self.updated - then).min(MEMORY) as f32
            }
            _ => 0.,
        }
    }

    /// Brings everything to `now`. More calls at the same time change nothing.
    pub fn step(&mut self, now: f64, stiff: bool) {
        let passed = (now - self.stepped) as f32;
        if passed <= 0. {
            return;
        }
        self.stepped = now;
        // Not `motion::follow`, which sets off a frame later: the speed changes in the frame itself
        // rather than in an event before it.
        (self.bend, self.bend_speed) =
            spring(SPRING_MOUSE, self.bend, self.bend_speed, self.pull, passed);
        match self.travel {
            Travel::Still => {}
            Travel::Glide { to, speed, near } => {
                let (at, speed) = spring(SPRING_GLIDE, self.at, speed, to, passed);
                // Where `motion` stops springs, by how far they had to go.
                let (rest_speed, rest) = if near { (0.01, 0.005) } else { (2., 0.5) };
                if speed.abs() <= rest_speed && (to - at).abs() <= rest {
                    self.set(to, now);
                } else {
                    self.update(at, now);
                    self.travel = Travel::Glide { to, speed, near };
                }
            }
            Travel::Hint { from, since } => {
                let progress = (now - since - HINT_DELAY) / HINT_DURATION;
                if progress >= 1. {
                    self.set(from, now);
                    self.hint_done = true;
                } else {
                    let frames = [
                        from,
                        (from + HINT_REACH).min(100.),
                        (from - HINT_REACH).max(0.),
                        from,
                    ];
                    let progress = progress.max(0.) as f32;
                    let times = [0., 0.3, 0.7, 1.];
                    let at = crate::motion::keyframes(&frames, &times, Ease::IN_OUT, progress);
                    self.update(at, now);
                }
            }
        }
        self.pull = if stiff {
            0.
        } else {
            (self.speed(now) / BEND_SPEED).clamp(-1., 1.)
        };
        if self.pull == 0. && self.bend.abs() <= 0.001 && self.bend_speed.abs() <= 0.01 {
            (self.bend, self.bend_speed) = (0., 0.);
        }
        if self.travel == Travel::Still && self.speed(now) == 0. {
            self.before = Some((self.at, self.updated));
        }
    }
}

/// Position and speed after `t` seconds on a spring towards `to`. Exact for any `t`, so the
/// movement doesn't depend on the frame rate.
fn spring(transition: Transition, at: f32, speed: f32, to: f32, t: f32) -> (f32, f32) {
    let Transition::Spring {
        stiffness,
        damping,
        mass,
        ..
    } = transition
    else {
        return (to, 0.);
    };
    let away = at - to;
    let decay = damping / (2. * mass);
    let square = decay * decay - stiffness / mass;
    let root = square.abs().sqrt();
    // The even and odd solutions, which are trigonometric below critical damping.
    let (even, odd, bent) = if square < 0. {
        let (sin, cos) = (root * t).sin_cos();
        (cos, sin / root, -root * sin)
    } else {
        (
            (root * t).cosh(),
            (root * t).sinh() / root,
            root * (root * t).sinh(),
        )
    };
    let push = speed + decay * away;
    let envelope = (-decay * t).exp();
    let moved = envelope * (away * even + push * odd);
    (
        to + moved,
        envelope * (away * bent + push * even) - decay * moved,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f64 = 0.016;

    fn run(divider: &mut Divider, now: &mut f64, frames: usize) -> (f32, f32) {
        let mut most = (0f32, 0f32);
        for _ in 0..frames {
            *now += FRAME;
            divider.step(*now, false);
            most = (most.0.min(divider.bend), most.1.max(divider.bend));
        }
        most
    }

    #[test]
    fn a_spring_is_the_same_in_one_step_or_many() {
        for transition in [SPRING_GLIDE, SPRING_MOUSE] {
            let whole = spring(transition, 0., 40., 100., 0.1);
            let mut parts = (0., 40.);
            for _ in 0..10 {
                parts = spring(transition, parts.0, parts.1, 100., 0.01);
            }
            assert!((whole.0 - parts.0).abs() < 0.01, "{whole:?} {parts:?}");
            assert!((whole.1 - parts.1).abs() < 0.5, "{whole:?} {parts:?}");
        }
    }

    #[test]
    fn a_glide_bends_the_line_and_settles() {
        let mut now = 0.;
        let mut divider = Divider::new(50., false, now);
        divider.glide(80., now);
        let (_, most) = run(&mut divider, &mut now, 10);
        assert!(most > 0.5, "{most}");
        run(&mut divider, &mut now, 100);
        assert_eq!((divider.at, divider.bend), (80., 0.));
        assert!(!divider.moving());
    }

    #[test]
    fn the_hint_sweeps_both_ways_once() {
        let mut now = 0.;
        let mut divider = Divider::new(95., true, now);
        divider.hint(now);
        let (mut low, mut high) = (100f32, 0f32);
        while divider.hinting() {
            run(&mut divider, &mut now, 1);
            (low, high) = (low.min(divider.at), high.max(divider.at));
        }
        assert!((low - 85.).abs() < 0.1 && (high - 100.).abs() < 0.1);
        assert!((now - 1.85).abs() <= FRAME && divider.at == 95.);
        divider.hint(now);
        assert!(!divider.hinting());
    }

    #[test]
    fn a_withdrawn_hint_can_play_again() {
        let mut now = 0.;
        let mut divider = Divider::new(50., true, now);
        divider.hint(now);
        run(&mut divider, &mut now, 40);
        assert!(divider.at > 55.);
        divider.withdraw_hint(now);
        assert_eq!(divider.at, 50.);
        divider.hint(now);
        assert!(divider.hinting());
    }
}

use std::collections::VecDeque;

use crate::motion::{Ease, MotionValue, SPRING_GLIDE, SPRING_MOUSE, keyframes};

/// Divider speed, in percent of the width per second, that reaches the full bend.
const BEND_SPEED: f32 = 250.;
/// How far, in percent, the hint sweeps each way, how long it takes and when it starts.
const HINT_REACH: f32 = 10.;
const HINT_DURATION: f64 = 1.6;
const HINT_DELAY: f64 = 0.25;
/// Movements further apart than this, in seconds, are too uneven to tell the speed from two of them.
const SMOOTH: f64 = 0.02;
/// How much of an uneven movement its speed is taken from. After that long it has stopped.
const RECENT: f64 = 0.12;
/// This many frames and seconds without a movement are a pause rather than a slow mouse.
const PAUSE: (u32, f64) = (3, 0.06);

/// Where the divider is and how much its line bends.
///
/// The line bends like a rope held at the handle: its middle follows the divider and its ends
/// trail behind, more the faster it moves, then it wobbles straight when it stops.
#[derive(Debug)]
pub(super) struct Divider {
    /// In percent of the width.
    pub at: MotionValue,
    /// From -1 to 1, past them when it swings.
    pub bend: MotionValue,
    pub hint_done: bool,
    /// Where the hint sweeps around, and since when.
    hint: Option<(f32, f64)>,
    stepped: f64,
    /// Whether it was put somewhere since then, which the line hears of in the next step.
    moved: bool,
    /// Where it was and when, for as long as that is recent, and one place before.
    trail: VecDeque<(f64, f32)>,
    /// Until when its movement counts as uneven.
    uneven: f64,
    /// Frames since the last movement.
    still: u32,
}

impl Divider {
    pub fn new(at: f32, hint: bool, now: f64) -> Self {
        Self {
            at: MotionValue::new(at, now),
            bend: MotionValue::new(0., now),
            hint_done: !hint,
            hint: None,
            stepped: now,
            moved: false,
            trail: [(now, at)].into(),
            uneven: now,
            still: 0,
        }
    }

    pub fn moving(&self) -> bool {
        self.hinting()
            || self.at.is_moving()
            || self.bend.is_moving()
            // The line hasn't heard of the last movement yet, or of its end.
            || self.speed(self.stepped) != 0.
    }

    pub fn set(&mut self, at: f32, now: f64) {
        self.hint = None;
        self.moved = true;
        self.at.set(at, now);
        self.record(now);
    }

    /// Goes there without the line noticing.
    pub fn jump(&mut self, at: f32, now: f64) {
        self.hint = None;
        self.at.jump(at, now);
        self.trail = [(now, at)].into();
        self.uneven = now;
    }

    pub fn glide(&mut self, to: f32, now: f64) {
        self.hint = None;
        self.at.animate(to, SPRING_GLIDE, now);
    }

    pub fn hint(&mut self, now: f64) {
        if !self.hint_done && !self.hinting() {
            self.at.stop();
            self.hint = Some((self.at.get(), now));
        }
    }

    pub fn hinting(&self) -> bool {
        self.hint.is_some()
    }

    /// Takes the hint back, to play it again another time.
    pub fn withdraw_hint(&mut self, now: f64) {
        if let Some((from, _)) = self.hint {
            self.jump(from, now);
        }
    }

    fn record(&mut self, now: f64) {
        let at = self.at.get();
        let Some(&(before, _)) = self.trail.back().filter(|last| last.1 != at) else {
            return;
        };
        let gap = now - before;
        let paused = self.still > PAUSE.0 && gap > PAUSE.1;
        if (SMOOTH..RECENT).contains(&gap) && !paused {
            self.uneven = now + RECENT;
        }
        self.still = 0;
        self.trail.push_back((now, at));
        while self.trail.get(1).is_some_and(|it| it.0 <= now - RECENT) {
            self.trail.pop_front();
        }
    }

    /// In percent per second. As `useVelocity` has it while every frame brings a movement. With slow
    /// frames, or a mouse that reports less often, that would jump up and down, and the line with it.
    fn speed(&self, now: f64) -> f32 {
        if now >= self.uneven {
            return self.at.velocity(now);
        }
        let start = self.trail.iter().rfind(|it| it.0 <= now - RECENT);
        let Some(&(since, from)) = start.or(self.trail.front()) else {
            return 0.;
        };
        // It has rested there for a while before it set off.
        (self.at.get() - from) / (now - since).clamp(0.03, RECENT) as f32
    }

    /// Brings everything to `now`. More calls at the same time change nothing.
    pub fn step(&mut self, now: f64, stiff: bool) {
        if now <= self.stepped {
            return;
        }
        let last = std::mem::replace(&mut self.stepped, now);
        // The speed of a drag is from the last frame, and still counts if this one took long.
        let heard = if std::mem::take(&mut self.moved) {
            last
        } else {
            now
        };
        self.still += 1;
        self.at.step(now);
        self.record(now);
        if let Some((from, since)) = self.hint {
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
                let at = keyframes(&frames, &times, Ease::IN_OUT, progress);
                self.at.set(at, now);
            }
        }
        let pull = if stiff {
            0.
        } else {
            (self.speed(heard) / BEND_SPEED).clamp(-1., 1.)
        };
        self.bend.follow(pull, SPRING_MOUSE, now);
    }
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
            most = (
                most.0.min(divider.bend.get()),
                most.1.max(divider.bend.get()),
            );
        }
        most
    }

    #[test]
    fn a_glide_bends_the_line_and_settles() {
        let mut now = 0.;
        let mut divider = Divider::new(50., false, now);
        divider.glide(80., now);
        let (_, most) = run(&mut divider, &mut now, 10);
        assert!(most > 0.5, "{most}");
        run(&mut divider, &mut now, 100);
        assert_eq!((divider.at.get(), divider.bend.get()), (80., 0.));
        assert!(!divider.moving());
    }

    /// Without a graphics card a frame can take this long.
    #[test]
    fn a_drag_bends_the_line_when_frames_are_slow() {
        let mut now = 0.;
        let mut divider = Divider::new(50., false, now);
        let mut most = 0f32;
        for at in [55., 60., 65., 70.] {
            now += 0.05;
            divider.step(now, false);
            divider.set(at, now);
            most = most.max(divider.bend.get());
        }
        assert!(most > 0.2, "{most}");
        for _ in 0..40 {
            now += 0.05;
            divider.step(now, false);
        }
        assert!(divider.bend.get() == 0. && !divider.moving());
    }

    /// At a steady speed the line keeps its bend, however frames and mouse reports fall together.
    #[test]
    fn a_steady_drag_bends_the_line_steadily() {
        const SPEED: f64 = 100.;
        for (frame, report) in [
            (0.016, 0.025),
            (0.032, 0.025),
            (0.046, 0.016),
            (0.02, 0.033),
            (0.007, 0.033),
        ] {
            let mut now = 0.;
            let mut divider = Divider::new(0., false, now);
            let (mut least, mut most) = (1f32, 0f32);
            while now < 0.9 {
                // Every other frame takes longer.
                now += frame
                    * if (now / frame) as usize % 2 == 0 {
                        1.2
                    } else {
                        0.8
                    };
                divider.step(now, false);
                let reported = (now / report).floor() * report;
                divider.set((reported * SPEED) as f32, now);
                if now > 0.4 {
                    least = least.min(divider.bend.get());
                    most = most.max(divider.bend.get());
                }
            }
            let bend = SPEED as f32 / BEND_SPEED;
            assert!(
                least > bend * 0.8 && most < bend * 1.2,
                "{least} to {most} at {frame} and {report}"
            );
        }
    }

    #[test]
    fn the_hint_sweeps_both_ways_once() {
        let mut now = 0.;
        let mut divider = Divider::new(95., true, now);
        divider.hint(now);
        let (mut low, mut high) = (100f32, 0f32);
        while divider.hinting() {
            run(&mut divider, &mut now, 1);
            (low, high) = (low.min(divider.at.get()), high.max(divider.at.get()));
        }
        assert!((low - 85.).abs() < 0.1 && (high - 100.).abs() < 0.1);
        assert!((now - 1.85).abs() <= FRAME && divider.at.get() == 95.);
        divider.hint(now);
        assert!(!divider.hinting());
    }

    #[test]
    fn a_withdrawn_hint_can_play_again() {
        let mut now = 0.;
        let mut divider = Divider::new(50., true, now);
        divider.hint(now);
        run(&mut divider, &mut now, 40);
        assert!(divider.at.get() > 55.);
        divider.withdraw_hint(now);
        assert_eq!(divider.at.get(), 50.);
        divider.hint(now);
        assert!(divider.hinting());
    }
}

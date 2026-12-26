//! How the wheel moves: dragged, flicked, scrolled and stepped.

/// How fast a flick bleeds off, in rows per ms².
const DECELERATION: f32 = 0.000_42;
/// Caps a hard fling, in rows per ms.
const MAX_VELOCITY: f32 = 0.18;
/// How much of a drag, in ms, its release velocity is averaged over.
const VELOCITY_WINDOW: f64 = 90.;
/// Rows per pixel of scrolling.
const SCROLL_ROWS: f32 = 0.012;
/// How long scrolling pauses, in ms, before the wheel snaps to a row.
pub(super) const SCROLL_SETTLE: f64 = 110.;
/// How far past the ends a drag moves the wheel.
const RUBBER: f32 = 0.3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Curve {
    OutCubic,
    /// Drifts a few percent past its target and settles back.
    OutBack,
}

impl Curve {
    fn at(self, t: f32) -> f32 {
        const BACK: f32 = 1.35;
        let left = t - 1.;
        match self {
            Self::OutCubic => 1. + left.powi(3),
            Self::OutBack => 1. + (BACK + 1.) * left.powi(3) + BACK * left.powi(2),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Phase {
    Rest,
    Drag {
        y: f32,
        scroll: f32,
        /// The last few positions of the pointer and when it was there.
        trail: Vec<(f32, f64)>,
    },
    /// Scrolled, and about to snap at this time.
    Scrolled(f64),
    Glide {
        from: f32,
        to: usize,
        start: f64,
        duration: f32,
        curve: Curve,
    },
}

/// Where the drum is and how it moves. Times are in ms, positions in rows.
pub(super) struct Drum {
    pub scroll: f32,
    pub last: usize,
    pub phase: Phase,
}

impl Drum {
    pub fn row(&self) -> usize {
        (self.scroll.round().max(0.) as usize).min(self.last)
    }

    pub fn glide(&mut self, to: usize, duration: f32, curve: Curve, now: f64) {
        self.phase = Phase::Glide {
            from: self.scroll,
            to,
            // With nowhere to go it arrives in the next frame.
            duration: if self.scroll == to as f32 {
                0.
            } else {
                duration
            },
            start: now,
            curve,
        };
    }

    pub fn step_by(&mut self, rows: isize, now: f64) {
        let to = self.row().saturating_add_signed(rows).min(self.last);
        self.glide(to, 300., Curve::OutBack, now);
    }

    pub fn grab(&mut self, y: f32, now: f64) {
        self.phase = Phase::Drag {
            y,
            scroll: self.scroll,
            trail: vec![(y, now)],
        };
    }

    /// Follows the pointer. Returns the row at the centre.
    pub fn drag(&mut self, to: f32, item_height: f32, now: f64) -> Option<usize> {
        let Phase::Drag { y, scroll, trail } = &mut self.phase else {
            return None;
        };
        trail.push((to, now));
        if trail.len() > 8 {
            trail.remove(0);
        }
        let last = self.last as f32;
        let next = *scroll + (*y - to) / item_height;
        self.scroll = if next < 0. {
            next * RUBBER
        } else if next > last {
            last + (next - last) * RUBBER
        } else {
            next
        };
        Some(self.row())
    }

    /// Lets go: coasts as far as the speed of the drag carries it, onto a row.
    pub fn release(&mut self, item_height: f32, now: f64) {
        let Phase::Drag { trail, .. } = &self.phase else {
            return;
        };
        let velocity = velocity(trail, item_height);
        if self.scroll < 0. || self.scroll > self.last as f32 {
            self.glide(self.row(), 260., Curve::OutCubic, now);
            return;
        }
        let coast = velocity * velocity.abs() / (2. * DECELERATION);
        let to = (self.scroll + coast).round().clamp(0., self.last as f32);
        let duration = (to - self.scroll).abs().sqrt() * 300. + 240.;
        self.glide(
            to as usize,
            duration.clamp(280., 1700.),
            Curve::OutBack,
            now,
        );
    }

    /// Scrolls by `pixels` and returns the row at the centre.
    pub fn scrolled(&mut self, pixels: f32, now: f64) -> usize {
        self.scroll = (self.scroll + pixels * SCROLL_ROWS).clamp(0., self.last as f32);
        self.phase = Phase::Scrolled(now + SCROLL_SETTLE);
        self.row()
    }

    /// Moves to where it is at `now`. Returns the row it has come to rest on, once.
    pub fn advance(&mut self, now: f64) -> Option<usize> {
        if let Phase::Scrolled(until) = self.phase
            && now >= until
        {
            self.glide(self.row(), 240., Curve::OutBack, until);
        }
        let Phase::Glide {
            from,
            to,
            start,
            duration,
            curve,
        } = self.phase
        else {
            return None;
        };
        let progress = (now - start) as f32 / duration;
        // Not a number when it had nowhere to go.
        if progress < 1. {
            self.scroll = from + (to as f32 - from) * curve.at(progress);
            return None;
        }
        self.scroll = to as f32;
        self.phase = Phase::Rest;
        Some(to)
    }
}

/// Rows per ms at the end of a drag.
fn velocity(trail: &[(f32, f64)], item_height: f32) -> f32 {
    let Some(&(y, at)) = trail.last() else {
        return 0.;
    };
    let recent = trail.iter().find(|(_, then)| at - then <= VELOCITY_WINDOW);
    match recent {
        Some(&(from, then)) if at > then => {
            let speed = (from - y) / item_height / (at - then) as f32;
            speed.clamp(-MAX_VELOCITY, MAX_VELOCITY)
        }
        _ => 0.,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drum(at: usize) -> Drum {
        Drum {
            scroll: at as f32,
            last: 11,
            phase: Phase::Rest,
        }
    }

    /// Runs in 16ms frames until it rests. Returns the row and how far it went at most.
    fn run(drum: &mut Drum, mut now: f64) -> (usize, f32) {
        let mut furthest = drum.scroll;
        for _ in 0..200 {
            now += 16.;
            if let Some(row) = drum.advance(now) {
                assert_eq!((drum.scroll, &drum.phase), (row as f32, &Phase::Rest));
                return (row, furthest);
            }
            furthest = furthest.max(drum.scroll);
        }
        panic!("never came to rest: {:?}", drum.phase);
    }

    #[test]
    fn a_flick_coasts_onto_a_row() {
        let mut drum = drum(5);
        drum.grab(100., 0.);
        // 30px in 48ms with rows of 42px: 0.0149 rows per ms, which coasts 0.26 rows.
        for (y, at) in [(90., 16.), (80., 32.), (70., 48.)] {
            drum.drag(y, 42., at);
        }
        assert!((drum.scroll - 5.714).abs() < 0.01);
        drum.release(42., 48.);
        assert_eq!(run(&mut drum, 48.).0, 6);

        drum.grab(300., 0.);
        drum.drag(0., 100., 16.);
        drum.release(100., 16.);
        assert_eq!(run(&mut drum, 16.).0, 11);
    }

    #[test]
    fn the_ends_give_a_little_and_pull_back() {
        let mut drum = drum(0);
        drum.grab(0., 0.);
        assert_eq!(drum.drag(84., 42., 16.), Some(0));
        assert!((drum.scroll + 0.6).abs() < 1e-4);
        drum.release(42., 16.);
        assert_eq!(run(&mut drum, 16.).0, 0);
    }

    #[test]
    fn only_the_end_of_a_drag_gives_it_speed() {
        let held = [(0., 0.), (-50., 16.), (-50., 200.), (-50., 280.)];
        assert_eq!(velocity(&held, 42.), 0.);
        assert_eq!(velocity(&[(0., 0.), (-1000., 1.)], 42.), MAX_VELOCITY);
        assert_eq!(velocity(&[(0., 5.)], 42.), 0.);
    }

    #[test]
    fn scrolling_snaps_after_a_pause() {
        let mut drum = drum(3);
        assert_eq!(drum.scrolled(60., 0.), 4);
        assert_eq!(drum.advance(96.), None);
        assert!((drum.scroll - 3.72).abs() < 1e-4);
        let (row, furthest) = run(&mut drum, 96.);
        assert_eq!(row, 4);
        assert!(furthest > 4., "it should overshoot a little");
    }

    #[test]
    fn steps_stop_at_the_ends() {
        let mut drum = drum(0);
        drum.step_by(-1, 0.);
        assert_eq!(run(&mut drum, 0.).0, 0);
        drum.step_by(12, 0.);
        assert_eq!(run(&mut drum, 0.).0, 11);
    }
}

//! The board and what the balls do on it, without any drawing.

use super::PlinkoValue;
use crate::motion::Ease;
use gpui::{SharedString, Task};
use std::collections::HashMap;

/// Space between two pegs, and between two rows of them, in the board's own units.
pub(super) const GAP: f32 = 32.;
pub(super) const ROW: f32 = 30.;
pub(super) const PEG: f32 = 3.5;
pub(super) const BALL: f32 = 7.;
/// The first row of pegs.
pub(super) const TOP: f32 = 48.;
pub(super) const SLOT: f32 = 34.;
/// The mirror of [`Ease::IN`], which slows down like a hop.
pub(super) const RISE: Ease = Ease(0., 0.55, 0.45, 1.);
/// Seconds from the chute to the first peg, rising after a peg, and falling to the next.
pub(super) const FIRST_DROP: f32 = 0.22;
pub(super) const HOP: f32 = 0.09;
pub(super) const DROP: f32 = 0.16;
pub(super) const HOP_HEIGHT: f32 = 7.;
pub(super) const ENTER_SECONDS: f32 = 0.15;
pub(super) const LEAVE_SECONDS: f32 = 0.12;
pub(super) const FLASH_SECONDS: f32 = 0.3;

/// A peg by its row and its place in it, where 0 is the leftmost that a ball can hit.
pub(super) type Peg = (usize, i32);

/// The size of a board, and where things are on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Board {
    pub rows: usize,
}

impl Board {
    pub(super) fn width(self) -> f32 {
        (self.rows + 2) as f32 * GAP
    }

    pub(super) fn height(self) -> f32 {
        TOP + self.rows as f32 * ROW + SLOT
    }

    pub(super) fn peg(self, (row, nth): Peg) -> [f32; 2] {
        [
            self.width() / 2. + (nth as f32 - row as f32 / 2.) * GAP,
            TOP + row as f32 * ROW,
        ]
    }

    /// Each row runs one peg past the ball's reach on both sides.
    pub(super) fn pegs(self) -> impl Iterator<Item = Peg> {
        (0..self.rows).flat_map(|row| (-1..row as i32 + 2).map(move |nth| (row, nth)))
    }
}

/// Height of a ball's centre where it touches a peg on `row`.
pub(super) fn contact(row: usize) -> f32 {
    TOP + row as f32 * ROW - PEG - BALL
}

/// The way of a ball: points and when it is there, in seconds.
#[derive(Clone, Debug)]
pub(super) struct Plan {
    pub path: Vec<[f32; 2]>,
    pub times: Vec<f32>,
    pub pegs: Vec<Peg>,
    pub slot: usize,
}

impl Plan {
    /// Ends in `slot`. `random` gives chance from 0 to 1, of which every way there is as likely.
    pub(super) fn to(board: Board, slot: usize, mut random: impl FnMut() -> f32) -> Self {
        let (mut rights, mut rows) = (slot.min(board.rows), board.rows);
        Self::new(board, || {
            let right = rights == rows || random() * (rows as f32) < rights as f32;
            rows -= 1;
            rights -= usize::from(right);
            right
        })
    }

    /// Goes right of each peg for which `right` says so.
    pub(super) fn new(board: Board, mut right: impl FnMut() -> bool) -> Self {
        let mut path = vec![[board.width() / 2., BALL]];
        let mut times = vec![0., FIRST_DROP];
        let mut pegs = Vec::with_capacity(board.rows);
        let mut slot = 0;
        for row in 0..board.rows {
            let peg = (row, slot as i32);
            let x = board.peg(peg)[0];
            pegs.push(peg);
            path.push([x, contact(row)]);
            let right = right();
            let aside = if right { GAP / 4. } else { -GAP / 4. };
            path.push([x + aside, contact(row) - HOP_HEIGHT]);
            let hit = times[times.len() - 1];
            times.extend([hit + HOP, hit + HOP + DROP]);
            slot += usize::from(right);
        }
        // At rest just inside the slot's top edge, clear of its label.
        path.push([
            board.peg((board.rows, slot as i32))[0],
            TOP + board.rows as f32 * ROW - BALL + 3.,
        ]);
        Self {
            path,
            times,
            pegs,
            slot,
        }
    }

    pub(super) fn duration(&self) -> f32 {
        self.times[self.times.len() - 1]
    }

    pub(super) fn at(&self, seconds: f32) -> [f32; 2] {
        if seconds >= self.duration() {
            return self.path[self.path.len() - 1];
        }
        let next = self.times.partition_point(|time| *time <= seconds).max(1);
        let (from, to) = (self.path[next - 1], self.path[next]);
        let t = (seconds - self.times[next - 1]) / (self.times[next] - self.times[next - 1]);
        // Falls into the first peg, then hops up and falls down per row.
        let ease = if next % 2 == 0 { RISE } else { Ease::IN };
        [
            from[0] + (to[0] - from[0]) * t,
            from[1] + (to[1] - from[1]) * ease.at(t),
        ]
    }
}

pub(super) struct Ball {
    pub plan: Plan,
    /// When it was first drawn, by [`motion::now`].
    pub start: Option<f64>,
    pub landed: Option<f64>,
    pub last_row: Option<usize>,
    /// Its height in the last frame, and whether it was rising.
    pub y: f32,
    pub rising: bool,
}

impl Ball {
    pub(super) fn new(plan: Plan) -> Self {
        Self {
            plan,
            start: None,
            landed: None,
            last_row: None,
            y: 0.,
            rising: false,
        }
    }

    /// Moves it to height `y` and returns the peg it has just turned back up from. The row comes
    /// from where it turned, so a slow frame that skips a whole hop misses only that peg.
    pub(super) fn step(&mut self, y: f32) -> Option<Peg> {
        if y == self.y {
            return None;
        }
        let rising = y < self.y;
        let row = ((self.y.max(y) - contact(0)) / ROW).round();
        let turned = rising && !self.rising && row >= 0.;
        self.y = y;
        self.rising = rising;
        let row = row as usize;
        if !turned || self.last_row.is_some_and(|last| row <= last) {
            return None;
        }
        let peg = *self.plan.pegs.get(row)?;
        self.last_row = Some(row);
        Some(peg)
    }
}

/// A ball as it is drawn.
#[derive(Clone, Copy)]
pub(super) struct Spot {
    pub at: [f32; 2],
    pub scale: f32,
    pub opacity: f32,
}

pub(super) struct State {
    pub board: Board,
    pub balls: Vec<Ball>,
    /// Balls whose slot isn't known yet, by a number of their own.
    pub waiting: HashMap<usize, Task<()>>,
    pub dropped: usize,
    /// When something last hit each peg and slot.
    pub pegs: HashMap<Peg, f64>,
    pub slots: HashMap<usize, f64>,
    pub last_slot: Option<usize>,
    /// Numbered, so that a second ball in the same slot is announced too.
    pub landings: usize,
    pub announcement: SharedString,
    pub flash: bool,
    pub sound: bool,
}

/// What a frame has to tell the outside.
#[derive(Default)]
pub(super) struct Events {
    pub clicks: usize,
    pub landed: Vec<usize>,
}

impl State {
    /// Moves every ball to `now`.
    pub(super) fn step(&mut self, now: f64, flash: bool) -> (Vec<Spot>, Events) {
        let mut events = Events::default();
        let mut spots = Vec::with_capacity(self.balls.len());
        let (pegs, slots) = (&mut self.pegs, &mut self.slots);
        self.balls.retain_mut(|ball| {
            let start = *ball.start.get_or_insert(now);
            let seconds = (now - start) as f32;
            let at = ball.plan.at(seconds);
            if ball.landed.is_none() {
                if let Some(peg) = ball.step(at[1]) {
                    events.clicks += 1;
                    if flash {
                        pegs.insert(peg, now);
                    }
                }
                if seconds >= ball.plan.duration() {
                    ball.landed = Some(now);
                    slots.insert(ball.plan.slot, now);
                    events.landed.push(ball.plan.slot);
                }
            }
            let gone = ball
                .landed
                .map_or(0., |landed| ((now - landed) as f32 / LEAVE_SECONDS).min(1.));
            let entered = Ease::OUT.at(seconds / ENTER_SECONDS);
            let left = Ease::OUT.at(gone);
            spots.push(Spot {
                // Settles into the slot: a short fade with a small drop.
                at: [at[0], at[1] + 4. * left],
                scale: 0.9 + 0.1 * entered,
                opacity: entered * (1. - left),
            });
            gone < 1.
        });
        let current = |hit: &mut f64| (now - *hit) < f64::from(FLASH_SECONDS);
        self.pegs.retain(|_, hit| current(hit));
        self.slots.retain(|_, hit| current(hit));
        (spots, events)
    }

    pub(super) fn moving(&self) -> bool {
        !(self.balls.is_empty() && self.pegs.is_empty() && self.slots.is_empty())
    }

    /// How many balls are on the board or on their way to it.
    pub(super) fn in_flight(&self) -> usize {
        let flying = |ball: &&Ball| ball.landed.is_none();
        self.balls.iter().filter(flying).count() + self.waiting.len()
    }

    /// Counts a landing.
    pub(super) fn land(&mut self, slot: usize, value: &PlinkoValue, landed: &str) {
        self.last_slot = Some(slot);
        self.landings += 1;
        self.announcement = landed
            .replace("{ball}", &self.landings.to_string())
            .replace("{slot}", &(slot + 1).to_string())
            .replace("{value}", &value.to_string())
            .into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ball_ends_in_the_slot_it_was_given() {
        let board = Board { rows: 12 };
        for draw in [0., 0.3, 0.7, 1.] {
            for slot in 0..=12 {
                assert_eq!(Plan::to(board, slot, || draw).slot, slot);
            }
            assert_eq!(Plan::to(board, 99, || draw).slot, 12);
        }
    }

    #[test]
    fn a_ball_hits_one_peg_a_row_and_lands_once() {
        let board = Board { rows: 8 };
        let mut turns = [true, false, true, true, false, false, true, false].into_iter();
        let plan = Plan::new(board, || turns.next().unwrap());
        assert_eq!(plan.slot, 4);
        assert!((plan.duration() - (0.22 + 8. * 0.25)).abs() < 1e-4);
        let mut state = State {
            board,
            balls: vec![Ball::new(plan)],
            waiting: HashMap::new(),
            dropped: 0,
            pegs: HashMap::new(),
            slots: HashMap::new(),
            last_slot: None,
            landings: 0,
            announcement: SharedString::default(),
            flash: true,
            sound: false,
        };
        let (mut clicks, mut landed) = (0, Vec::new());
        for frame in 0..160 {
            // Drawing a frame twice changes nothing.
            for _ in 0..2 {
                let (_, events) = state.step(f64::from(frame) * 0.016, true);
                clicks += events.clicks;
                landed.extend(events.landed);
            }
        }
        assert_eq!((clicks, landed), (8, vec![4]));
        assert!(!state.moving());
    }
}

//! Where a row is: held, let go or on its way.

use super::SwipeSide;
use crate::interaction::{DragEvent, DragPhase};

/// A press becomes a drag after this many pixels.
const DRAG_START: f64 = 3.;
const ELASTIC: f32 = 0.04;
const OPEN_SHARE: f32 = 0.46;
const CLOSE_SHARE: f32 = 0.72;
const OPEN_VELOCITY: f32 = 720.;
const CLOSE_VELOCITY: f32 = 320.;
const FLING_DISTANCE: f32 = 14.;
const RELEASE_VELOCITY_LIMIT: f32 = 1500.;

/// How far a row can go either way to show all of its actions, and what opens it.
#[derive(Clone, Copy)]
pub(super) struct Reach {
    pub left: f32,
    pub right: f32,
    pub threshold: f32,
}

impl Reach {
    pub fn target(self, side: Option<SwipeSide>) -> f32 {
        match side {
            Some(SwipeSide::Left) => self.left,
            Some(SwipeSide::Right) => -self.right,
            None => 0.,
        }
    }

    /// Gives way only a little past either end.
    pub fn resist(self, x: f32) -> f32 {
        let inside = x.clamp(-self.right, self.left);
        inside + (x - inside) * ELASTIC
    }

    /// Which side is open after a row that had `open` is let go at `x`.
    pub fn release(self, open: Option<SwipeSide>, x: f32, velocity: f32) -> Option<SwipeSide> {
        // In the direction that shows the actions of a side.
        let toward = |side| match side {
            SwipeSide::Left => (x, velocity, self.left),
            SwipeSide::Right => (-x, -velocity, self.right),
        };
        if let Some(side) = open {
            let (x, velocity, width) = toward(side);
            // Dragged past the closed position, it is as far open the other way.
            let closes = if side == SwipeSide::Right {
                x.abs() < width * CLOSE_SHARE
            } else {
                x < width * CLOSE_SHARE
            };
            return (!closes && velocity >= -CLOSE_VELOCITY).then_some(side);
        }
        [SwipeSide::Left, SwipeSide::Right]
            .into_iter()
            .find(|side| {
                let (x, velocity, width) = toward(*side);
                width > 0.
                    && (x > self.threshold.max(width * OPEN_SHARE)
                        || (velocity > OPEN_VELOCITY && x > FLING_DISTANCE))
            })
    }
}

/// The spring a row settles with, which unlike [`animated`] starts at the speed it was let go at.
#[derive(Clone, Copy)]
pub(super) struct Settle {
    pub from: f32,
    pub to: f32,
    pub velocity: f32,
    pub since: f64,
}

impl Settle {
    /// Where the row is, or `None` once it has arrived.
    pub fn at(&self, now: f64) -> Option<f32> {
        const STIFFNESS: f32 = 560.;
        const DAMPING: f32 = 48.;
        const MASS: f32 = 0.82;
        let t = (now - self.since) as f32;
        let decay = DAMPING / (2. * MASS);
        // Overdamped, so this is the root of a positive number.
        let root = (decay * decay - STIFFNESS / MASS).sqrt();
        let (slow, fast) = (root - decay, -root - decay);
        let distance = self.from - self.to;
        let a = (self.velocity - fast * distance) / (slow - fast);
        let (slowly, fastly) = (a * (slow * t).exp(), (distance - a) * (fast * t).exp());
        let (left, speed) = (slowly + fastly, slow * slowly + fast * fastly);
        // A flick can carry the row past its target, where it is close but not at rest.
        (t <= 0. || left.abs() > 0.5 || speed.abs() > 8.).then_some(self.to + left)
    }
}

#[derive(Default)]
pub(super) struct Row {
    pub x: f32,
    /// Where it was last told to go. `None` to be told again.
    pub target: Option<f32>,
    pub settle: Option<Settle>,
    pub grab: Option<Grab>,
    /// The keyboard opened it, so focus goes on to the actions.
    pub focus_actions: bool,
}

pub(super) struct Grab {
    /// Where the row was.
    pub from: f32,
    pub dragging: bool,
}

pub(super) enum Dragged {
    No,
    Started,
    /// How fast it was let go.
    Ended(f32),
}

impl Row {
    pub fn drag(&mut self, event: &DragEvent, reach: Reach) -> Dragged {
        let x = self.x;
        let grab = self.grab.get_or_insert(Grab {
            from: x,
            dragging: false,
        });
        let was_dragging = grab.dragging;
        grab.dragging |= event.offset.magnitude() >= DRAG_START;
        let (from, dragging) = (grab.from, grab.dragging);
        self.settle = None;
        if dragging {
            self.x = reach.resist(from + f32::from(event.offset.x));
        }
        if event.phase == DragPhase::End {
            self.grab = None;
            // A press without a drag only stops the row for as long as it lasts.
            if !dragging {
                self.target = None;
                return Dragged::No;
            }
            return Dragged::Ended(event.velocity.x.into());
        }
        if dragging && !was_dragging {
            Dragged::Started
        } else {
            Dragged::No
        }
    }

    pub fn settle(&mut self, target: f32, velocity: f32, reduce: bool, now: f64) {
        self.target = Some(target);
        self.settle = (!reduce).then_some(Settle {
            from: self.x,
            to: target,
            velocity: velocity.clamp(-RELEASE_VELOCITY_LIMIT, RELEASE_VELOCITY_LIMIT),
            since: now,
        });
        if reduce {
            self.x = target;
        }
    }
}

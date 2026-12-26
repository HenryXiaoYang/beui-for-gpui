//! Where a row is: held, let go or on its way.

use super::SwipeSide;
use crate::{
    interaction::{DragEvent, DragPhase},
    motion::{MotionValue, Transition},
};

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

/// How a row settles, from the speed it was let go at.
const SETTLE: Transition = Transition::spring(560., 48., 0.82);

pub(super) struct Row {
    pub x: MotionValue,
    /// Where it was last told to go. `None` to be told again.
    pub target: Option<f32>,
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
    pub fn new(now: f64) -> Self {
        Self {
            x: MotionValue::new(0., now),
            target: None,
            grab: None,
            focus_actions: false,
        }
    }

    pub fn drag(&mut self, event: &DragEvent, reach: Reach, now: f64) -> Dragged {
        let x = self.x.get();
        let grab = self.grab.get_or_insert(Grab {
            from: x,
            dragging: false,
        });
        let was_dragging = grab.dragging;
        grab.dragging |= event.offset.magnitude() >= DRAG_START;
        let (from, dragging) = (grab.from, grab.dragging);
        self.x.stop();
        if dragging {
            let x = reach.resist(from + f32::from(event.offset.x));
            self.x.set(x, now);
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
        if reduce {
            return self.x.jump(target, now);
        }
        let velocity = velocity.clamp(-RELEASE_VELOCITY_LIMIT, RELEASE_VELOCITY_LIMIT);
        self.x
            .animate(target, SETTLE, now)
            .with_velocity(velocity)
            .rest_delta(0.5)
            .rest_speed(8.);
    }
}

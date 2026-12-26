//! How a [`Timeline`](super::Timeline) moves, apart from drawing.

use crate::{motion::MotionValue, prelude::*};
use gpui::FocusHandle;
use jiff::civil::Date;
use std::collections::HashMap;

/// The spring that takes over from a flick, so the track coasts on past the pointer and settles
/// onto an event without a step.
const GLIDE: Transition = Transition::spring(120., 24., 1.);
/// Past either end the track follows the pointer at this fraction.
const RUBBER_BAND: f32 = 0.3;
/// How long the wheel is still before the track settles, in seconds.
const WHEEL_SETTLE: f64 = 0.14;
/// Cards beside the focused one rest at this size.
const SIDE_SCALE: f32 = 0.72;

/// Sizes that follow from the width of the stage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Geometry {
    /// Pixels per event along the track.
    pub step: f32,
    /// The width of the card in focus.
    pub card: f32,
    /// From the middle of the card in focus to the middle of the next.
    pub near: f32,
    pub gap: f32,
    /// Half the stage.
    pub middle: f32,
}

impl Geometry {
    /// A third of the stage at most, so that its neighbours show beside the card in focus. On a
    /// phone that card takes more, and leaves a sliver of each neighbour.
    pub fn new(width: f32, item_width: f32) -> Self {
        let share = if width < 640. { 0.58 } else { 0.36 };
        let card = item_width.min(width * share);
        let gap = (card * 0.22).clamp(40., 72.);
        Self {
            step: card * SIDE_SCALE + gap,
            card,
            near: card * (1. + SIDE_SCALE) / 2. + gap,
            gap,
            middle: width / 2.,
        }
    }

    /// The middle of a card that is `offset` events from the middle of the stage. Over the first
    /// event it travels `near`, which leaves the same gap beside the big card as elsewhere.
    pub fn x(&self, offset: f32) -> f32 {
        let distance = offset.abs();
        let x = if distance <= 1. {
            distance * self.near
        } else {
            self.near + (distance - 1.) * self.step
        };
        self.middle + x.copysign(offset)
    }

    /// Whether any of a card is on the stage.
    pub fn shows(&self, offset: f32) -> bool {
        (self.x(offset) - self.middle).abs() < self.middle + self.half_width(offset)
    }

    pub fn half_width(&self, offset: f32) -> f32 {
        self.card * scale(offset) / 2.
    }
}

pub(super) fn scale(offset: f32) -> f32 {
    1. - (1. - SIDE_SCALE) * offset.abs().min(1.)
}

/// A press on the track.
#[derive(Clone, Copy)]
pub(super) struct Drag {
    pub from: f32,
    /// The last two positions of the pointer, and when it was there.
    pub last: (f32, f64),
    pub before: (f32, f64),
}

pub(super) struct Track {
    pub value: Option<SharedString>,
    /// Where the middle of the stage is, in events.
    pub scroll: MotionValue,
    pub active: usize,
    pub drag: Option<Drag>,
    /// The last press was a drag, so it doesn't click.
    pub dragged: bool,
    pub wheel: Option<f64>,
    /// Of the cards that have been drawn.
    pub handles: HashMap<SharedString, FocusHandle>,
}

impl Track {
    pub fn dragged_now(&self) -> bool {
        self.drag.is_some() && self.dragged
    }

    pub fn glide(&mut self, to: usize, velocity: Option<f32>, reduced: bool, now: f64) {
        self.wheel = None;
        if reduced {
            return self.scroll.jump(to as f32, now);
        }
        let velocity = velocity.unwrap_or_else(|| self.scroll.velocity(now));
        self.scroll
            .animate(to as f32, GLIDE, now)
            .with_velocity(velocity)
            .rest_delta(0.001);
    }

    /// One frame. Returns where the track is and whether it needs another frame.
    pub fn step(&mut self, active: usize, count: usize, reduced: bool, now: f64) -> (f32, bool) {
        let nearest = |at: f32| (at.round().max(0.) as usize).min(count.saturating_sub(1));
        self.active = active;
        self.scroll.step(now);
        // Timers go off between two frames, and what they start has moved by the next one.
        let due = self.wheel.map(|at| at + WHEEL_SETTLE);
        if let Some(due) = due.filter(|due| *due <= now + 1e-6) {
            self.glide(nearest(self.scroll.get()), Some(0.), reduced, due);
            self.scroll.step(now);
        }
        // The value was changed from outside, an app didn't take the new one, the list shrank, or a
        // press caught the track on its way and let it go again.
        if self.drag.is_none()
            && self.wheel.is_none()
            && !self.scroll.is_moving()
            && self.scroll.get() != active as f32
        {
            self.glide(active, None, reduced, now);
        }
        let moving = self.scroll.is_moving() || self.wheel.is_some();
        (self.scroll.get(), moving)
    }
}

/// Past either end the track gives way less and less.
pub(super) fn rubber_band(at: f32, last: f32) -> f32 {
    if at < 0. {
        at * RUBBER_BAND
    } else if at > last {
        last + (at - last) * RUBBER_BAND
    } else {
        at
    }
}

/// The years, each where its first event is.
pub(super) fn year_marks(dates: impl IntoIterator<Item = Date>) -> Vec<(Date, f32)> {
    let mut marks: Vec<(Date, f32)> = Vec::new();
    for (index, date) in dates.into_iter().enumerate() {
        if marks
            .last()
            .is_none_or(|(last, _)| last.year() != date.year())
        {
            let at = if index == 0 { 0. } else { index as f32 - 0.5 };
            marks.push((date, at));
        }
    }
    marks
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn each_year_begins_between_two_events() {
        let marks = year_marks([
            date(2025, 6, 1),
            date(2025, 8, 1),
            date(2026, 1, 1),
            date(2026, 2, 1),
            date(2027, 2, 1),
        ]);
        let marks: Vec<_> = marks.iter().map(|(date, at)| (date.year(), *at)).collect();
        assert_eq!(marks, [(2025, 0.), (2026, 1.5), (2027, 3.5)]);
    }

    /// The gap between two cards must stay the same wherever the track is.
    #[test]
    fn gaps_keep_their_width() {
        let geometry = Geometry::new(1200., 340.);
        for step in 0..30 {
            let offset = step as f32 / 10. - 2.;
            let right = geometry.x(offset) + geometry.half_width(offset);
            let left = geometry.x(offset + 1.) - geometry.half_width(offset + 1.);
            assert!((left - right - geometry.gap).abs() < 0.01, "at {offset}");
        }
    }

    #[test]
    fn the_track_gives_way_past_its_ends() {
        assert_eq!(rubber_band(-1., 5.), -0.3);
        assert_eq!(rubber_band(7., 5.), 5.6);
        assert_eq!(rubber_band(2.5, 5.), 2.5);
    }

    #[test]
    fn a_new_value_from_outside_is_followed() {
        let mut track = Track {
            value: None,
            scroll: MotionValue::new(0., 0.),
            active: 0,
            drag: None,
            dragged: false,
            wheel: None,
            handles: HashMap::new(),
        };
        assert_eq!(track.step(0, 5, false, 0.), (0., false));
        assert_eq!(track.step(3, 5, false, 0.1), (0., true));
        assert_eq!(track.step(3, 5, false, 9.), (3., false));
        assert_eq!(track.step(1, 5, true, 9.1), (1., false));
        // Caught on its way to another event.
        track.glide(4, None, false, 10.);
        track.step(4, 5, false, 10.1);
        track.scroll.stop();
        assert!(track.step(4, 5, false, 10.2).1);
        assert_eq!(track.step(4, 5, false, 19.), (4., false));
    }
}

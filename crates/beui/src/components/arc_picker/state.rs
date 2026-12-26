//! How an [`ArcPicker`](super::ArcPicker) moves and what it picks, apart from drawing.

use super::{ArcPickerOption, ArcPickerSide};
use crate::{motion::MotionValue, prelude::*};
use std::rc::Rc;

/// How far ahead a flick aims, in seconds, so that it coasts past several choices.
const COAST: f32 = 0.18;
/// How long the wheel is still before the arc settles, in seconds.
const WHEEL_SETTLE: f64 = 0.12;
/// Room for the brackets beside the widest label.
const BRACKET_SPACE: f32 = 24.;
/// The height of a choice: a line of text and its padding.
pub(super) const ROW: f32 = 40.;
/// From the bowed edge of a horizontal arc to its middle choice.
const INSET: f32 = 36.;
/// A browser starts what an event set off in its next frame.
pub(super) const FRAME: f64 = 0.016;

/// Where things are, from the width of the picker and of its labels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Geometry {
    pub side: ArcPickerSide,
    /// Pixels along the arc from one choice to the next.
    pub spacing: f32,
    pub radius: f32,
    /// How many choices show.
    pub shown: f32,
    pub size: [f32; 2],
    /// The middle of the brackets, or their fixed end when the arc is vertical.
    pub anchor: [f32; 2],
    /// The most a choice can be wide.
    pub max_width: f32,
}

/// A choice as it is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Place {
    pub left: f32,
    pub top: f32,
    /// Radians, around the point that stays on the arc.
    pub angle: f32,
    pub pivot: f32,
    pub width: f32,
}

impl Geometry {
    pub fn new(
        side: ArcPickerSide,
        width: f32,
        label: f32,
        radius: f32,
        item: f32,
        count: usize,
    ) -> Self {
        let finite = |value: f32, default: f32| if value.is_finite() { value } else { default };
        let radius = finite(radius, 280.).max(120.);
        let row = finite(item, 48.).max(32.);
        let count = count.max(3) as f32;
        if side.is_horizontal() {
            let spacing = row.max(label + BRACKET_SPACE * 2.);
            let radius = radius.max(spacing * 2.);
            let shown = count.min((width / spacing).max(1.));
            let bow = radius * (1. - (shown * spacing / (2. * radius)).min(1.35).cos());
            let height = (bow + row + 24.).max(row * 2.).ceil();
            let y = if side == ArcPickerSide::Top {
                INSET
            } else {
                height - INSET
            };
            return Self {
                side,
                spacing,
                radius,
                shown,
                size: [width, height],
                anchor: [width / 2., y],
                max_width: (width - 64.).max(0.),
            };
        }
        let inset = (width * 0.42)
            .min(width - label - BRACKET_SPACE)
            .max(BRACKET_SPACE);
        let height = count * row;
        let x = if side == ArcPickerSide::Left {
            width - inset
        } else {
            inset
        };
        Self {
            side,
            spacing: row,
            radius,
            shown: count,
            size: [width, height],
            anchor: [x, height / 2.],
            max_width: (width - 48.).max(0.),
        }
    }

    /// Where a choice `width` wide is that is `offset` choices past the brackets.
    pub fn place(&self, offset: f32, width: f32) -> Place {
        use ArcPickerSide::*;
        let angle = (offset * self.spacing / self.radius).clamp(-1.5, 1.5);
        let bend = self.radius * (1. - angle.cos());
        let along = self.radius * angle.sin();
        let (x, y, angle, pivot) = match self.side {
            Top => (along, bend, angle, 0.5),
            Bottom => (along, -bend, -angle, 0.5),
            Left => (bend, along, -angle, 1.),
            Right => (-bend, along, angle, 0.),
        };
        Place {
            left: self.anchor[0] + x - width * pivot,
            top: self.anchor[1] + y - ROW / 2.,
            angle,
            pivot,
            width,
        }
    }

    pub fn opacity(&self, offset: f32) -> f32 {
        ((self.shown / 2. + 0.5 - offset.abs()) / 1.5).clamp(0., 1.)
    }
}

impl Place {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        let center = [self.left + self.width * self.pivot, self.top + ROW / 2.];
        let (dx, dy) = (x - center[0], y - center[1]);
        let (sin, cos) = self.angle.sin_cos();
        let along = dx * cos + dy * sin + self.width * self.pivot;
        let across = dy * cos - dx * sin;
        (0. ..=self.width).contains(&along) && across.abs() <= ROW / 2.
    }
}

/// A value that springs after another, from the frame after it changed: `useSpring`.
pub(super) struct Follower {
    pub value: MotionValue,
    pub target: f32,
    /// When it sets off for a new target.
    pub due: Option<f64>,
    pub spring: Transition,
}

impl Follower {
    pub fn new(value: f32, spring: Transition, now: f64) -> Self {
        Self {
            value: MotionValue::new(value, now),
            target: value,
            due: None,
            spring,
        }
    }

    pub fn follow(&mut self, target: f32, from: f64) {
        if self.target != target {
            self.target = target;
            self.due = Some(from);
        }
    }

    pub fn jump(&mut self, target: f32, now: f64) {
        self.target = target;
        self.due = None;
        self.value.jump(target, now);
    }

    pub fn step(&mut self, now: f64) -> f32 {
        self.value.step(now);
        if let Some(due) = self.due.filter(|due| *due <= now + 1e-6) {
            self.due = None;
            let velocity = self.value.velocity(now);
            self.value
                .animate(self.target, self.spring, due)
                .with_velocity(velocity)
                .rest_delta(0.001);
        }
        self.value.get()
    }

    pub fn is_moving(&self) -> bool {
        self.due.is_some() || self.value.is_moving()
    }
}

/// A press on the arc.
#[derive(Clone, Copy, Debug)]
pub(super) struct Drag {
    pub from: f32,
    /// Where the pointer was last, and when.
    pub last: f32,
    pub time: f64,
    /// Choices per second.
    pub velocity: f32,
    pub moved: bool,
    /// The choice under the press.
    pub pressed: Option<usize>,
}

/// What a wheel is turning to, and when it was last turned.
#[derive(Clone, Copy, Debug)]
pub(super) struct Wheel {
    pub target: f32,
    pub at: f64,
}

/// What the last frame went by. When any of it changes, the arc follows.
#[derive(Clone, PartialEq)]
pub(super) struct Setup {
    pub options: Rc<[ArcPickerOption]>,
    pub side: ArcPickerSide,
    pub spacing: f32,
    pub disabled: bool,
    pub reduced: bool,
}

pub(super) struct Picker {
    /// The picked value when the picker keeps it itself.
    pub value: Option<SharedString>,
    pub setup: Setup,
    pub controlled: bool,
    pub selected: Option<SharedString>,
    pub index: usize,
    /// The value the arc has asked for, ahead of its owner accepting it.
    pub request: Option<SharedString>,
    /// Since when an owner has had the chance to accept it.
    pub asked: Option<f64>,
    pub position: MotionValue,
    /// The arc moves by hand or from it, and picks what it passes.
    pub tracking: bool,
    /// The change that comes was made by keyboard and shows at once.
    pub instant: bool,
    pub drag: Option<Drag>,
    pub wheel: Option<Wheel>,
    pub expansion: Follower,
    pub frame: Option<Follower>,
    pub focus_within: bool,
    pub hovered: bool,
}

impl Picker {
    pub fn new(value: Option<SharedString>, setup: Setup, now: f64) -> Self {
        let mut picker = Self {
            value: value.clone(),
            setup,
            controlled: false,
            selected: None,
            index: 0,
            request: None,
            asked: None,
            position: MotionValue::new(0., now),
            tracking: false,
            instant: false,
            drag: None,
            wheel: None,
            expansion: Follower::new(0., motion::SPRING_GLIDE, now),
            frame: None,
            focus_within: false,
            hovered: false,
        };
        picker.resolve(value);
        picker.request = picker.selected.clone();
        picker.position.jump(picker.index as f32, now);
        picker
    }

    /// Finds the picked choice. One that is gone or disabled gives way to the first that isn't.
    pub fn resolve(&mut self, value: Option<SharedString>) {
        let options = &self.setup.options;
        let enabled = |option: &&ArcPickerOption| !option.disabled;
        let picked = options
            .iter()
            .filter(enabled)
            .find(|option| Some(&option.value) == value.as_ref())
            .or_else(|| options.iter().find(enabled));
        self.selected = picked.map(|option| option.value.clone());
        self.index = self.index_of(self.selected.as_ref()).unwrap_or(0);
    }

    pub fn index_of(&self, value: Option<&SharedString>) -> Option<usize> {
        let options = self.setup.options.iter();
        value.and_then(|value| options.clone().position(|option| option.value == *value))
    }

    pub fn nearest(&self, at: f32) -> Option<usize> {
        let options = self.setup.options.iter().enumerate();
        options
            .filter(|(_, option)| !option.disabled)
            .map(|(index, _)| index)
            .min_by(|a, b| (*a as f32 - at).abs().total_cmp(&(*b as f32 - at).abs()))
    }

    /// Picks a choice, and returns its value if that is news.
    pub fn publish(&mut self, index: usize, now: f64) -> Option<SharedString> {
        let option = self.setup.options.get(index)?;
        if option.disabled || self.setup.disabled || self.request.as_ref() == Some(&option.value) {
            return None;
        }
        let value = option.value.clone();
        self.request = Some(value.clone());
        if self.controlled {
            self.asked = Some(now);
        } else {
            self.value = Some(value.clone());
        }
        Some(value)
    }

    /// Picks every choice between the last one and where the arc is now, in order.
    pub fn track(&mut self, now: f64) -> Vec<SharedString> {
        if !self.tracking || self.setup.disabled {
            return Vec::new();
        }
        let Some(next) = self.nearest(self.position.get()) else {
            return Vec::new();
        };
        let passed: Vec<usize> = match self.index_of(self.request.as_ref()) {
            Some(last) if last < next => (last + 1..=next).collect(),
            Some(last) if last > next => (next..last).rev().collect(),
            _ => vec![next],
        };
        passed
            .into_iter()
            .filter_map(|index| self.publish(index, now))
            .collect()
    }

    pub fn stop(&mut self, now: f64) {
        self.position.stop();
        self.wheel = None;
        self.asked = None;
        self.tracking = false;
        self.drag = None;
        if self.setup.reduced {
            self.expansion.jump(0., now);
        } else {
            self.expansion.follow(0., now + FRAME);
        }
    }

    pub fn settle(&mut self, index: usize, immediate: bool, now: f64) {
        self.position.stop();
        if immediate || self.setup.reduced {
            self.position.jump(index as f32, now);
            self.arrive(now + FRAME);
        } else {
            self.position
                .animate(index as f32, motion::SPRING_LAYOUT, now);
        }
    }

    pub fn arrive(&mut self, now: f64) {
        self.tracking = false;
        self.wheel = None;
        self.expansion.follow(0., now);
    }

    /// Goes to a choice that was clicked or reached by keyboard.
    pub fn select(&mut self, index: usize, keyboard: bool, now: f64) -> Option<SharedString> {
        let option = self.setup.options.get(index)?;
        if option.disabled || self.setup.disabled {
            return None;
        }
        self.stop(now);
        self.instant = keyboard;
        if keyboard {
            self.expansion.jump(0., now);
        }
        let news = self.publish(index, now);
        self.settle(index, keyboard, now);
        news
    }

    /// Lets go of a drag, and returns the choice that was clicked if it never was one.
    pub fn release(&mut self, now: f64) -> Option<usize> {
        let drag = self.drag.take()?;
        if !drag.moved {
            // The press may have caught the arc between two choices.
            let picked = self.index_of(self.request.as_ref());
            self.settle(picked.unwrap_or(self.index), false, now);
            return drag.pressed;
        }
        let velocity = if now - drag.time > 0.1 || self.setup.reduced {
            0.
        } else {
            drag.velocity
        };
        if let Some(index) = self.nearest(self.position.get() + velocity * COAST) {
            self.settle(index, false, now);
        }
        None
    }

    /// Moves on to `now`. Returns what was picked on the way.
    pub fn step(&mut self, now: f64) -> Vec<SharedString> {
        // Timers go off between two frames, and what they start has moved by the next one.
        if let Some(wheel) = self.wheel
            && wheel.at + WHEEL_SETTLE <= now + 1e-6
        {
            self.wheel = None;
            if let Some(index) = self.nearest(wheel.target) {
                self.settle(index, false, wheel.at + WHEEL_SETTLE);
            }
        }
        let moved = self.position.is_moving();
        self.position.step(now);
        let arrived = moved && !self.position.is_moving();
        let news = self.track(now);
        if arrived {
            self.arrive(now);
        }
        news
    }

    /// Takes in what the owner has changed since the last frame. Returns whether it did.
    pub fn update(&mut self, setup: Setup, value: Option<SharedString>, now: f64) -> bool {
        self.controlled = value.is_some();
        let changed = self.setup != setup;
        self.setup = setup;
        let before = (self.selected.clone(), self.index);
        let candidate = value.or_else(|| self.value.clone());
        self.resolve(candidate);
        if !self.controlled {
            // A choice that is gone doesn't come back later.
            self.value = self.selected.clone();
        }
        let moved = before != (self.selected.clone(), self.index);
        if !changed && !moved {
            // The owner had two frames to accept what was picked.
            if self.asked.is_some_and(|at| now - at >= 2. * FRAME - 1e-6) {
                self.asked = None;
                if self.request != self.selected {
                    self.stop(now);
                    self.request = self.selected.clone();
                    self.settle(self.index, self.instant, now);
                    self.instant = false;
                    return true;
                }
            }
            return false;
        }
        // An accepted choice doesn't stop the movement that made it. Anything else does.
        if changed || !self.tracking || self.selected != self.request {
            let immediate = self.instant || self.setup.disabled;
            self.stop(now);
            self.request = self.selected.clone();
            self.settle(self.index, immediate, now);
        }
        true
    }

    /// Sizes the brackets to the picked label.
    pub fn measure(&mut self, width: f32, now: f64) {
        let instant = self.instant || self.setup.reduced;
        match &mut self.frame {
            Some(frame) if !instant => frame.follow(width, now + FRAME),
            Some(frame) => {
                if frame.target != width || frame.is_moving() {
                    frame.jump(width, now);
                }
            }
            None => self.frame = Some(Follower::new(width, motion::SPRING_LAYOUT, now)),
        }
    }

    pub fn is_moving(&self) -> bool {
        self.position.is_moving()
            || self.wheel.is_some()
            || self.asked.is_some()
            || self.expansion.is_moving()
            || self.frame.as_ref().is_some_and(Follower::is_moving)
    }
}

/// The choice that a key moves to from the enabled choice `at` of `count`.
pub(super) fn next_choice(key: &str, shift: bool, at: usize, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    let step = if shift { 5 } else { 1 };
    match key {
        "down" | "right" => Some((at + step).min(last)),
        "up" | "left" => Some(at.saturating_sub(step)),
        "home" => Some(0),
        "end" => Some(last),
        "pagedown" => Some((at + 5).min(last)),
        "pageup" => Some(at.saturating_sub(5)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(disabled: &[usize]) -> Setup {
        let options = (0..6).map(|index| {
            ArcPickerOption::new(format!("{index}"), format!("Option {index}"))
                .disabled(disabled.contains(&index))
        });
        Setup {
            options: options.collect(),
            side: ArcPickerSide::Right,
            spacing: 48.,
            disabled: false,
            reduced: false,
        }
    }

    fn settle(picker: &mut Picker, mut now: f64) -> Vec<SharedString> {
        let mut news = Vec::new();
        loop {
            news.extend(picker.step(now));
            picker.update(picker.setup.clone(), None, now);
            if !picker.position.is_moving() && picker.wheel.is_none() {
                return news;
            }
            now += FRAME;
        }
    }

    #[test]
    fn a_disabled_or_missing_value_gives_way_to_the_first_enabled_one() {
        for value in [None, Some("0".into()), Some("gone".into())] {
            let picker = Picker::new(value, setup(&[0]), 0.);
            assert_eq!(picker.selected, Some("1".into()));
            assert_eq!(picker.position.get(), 1.);
        }
    }

    #[test]
    fn every_enabled_choice_on_the_way_is_reported_in_order() {
        let mut picker = Picker::new(Some("0".into()), setup(&[2]), 0.);
        picker.tracking = true;
        picker.position.set(4.2, 0.016);
        assert_eq!(picker.track(0.016), ["1", "3", "4"]);
        picker.position.set(1.4, 0.032);
        assert_eq!(picker.track(0.032), ["3", "1"]);
    }

    #[test]
    fn a_wheel_settles_on_the_nearest_enabled_choice() {
        let mut picker = Picker::new(Some("0".into()), setup(&[2]), 0.);
        picker.tracking = true;
        picker.position.set(2.1, 0.);
        picker.wheel = Some(Wheel {
            target: 2.1,
            at: 0.,
        });
        assert_eq!(settle(&mut picker, 0.), ["1", "3"]);
        assert_eq!(picker.position.get(), 3.);
        assert!(!picker.tracking);
    }

    #[test]
    fn an_owner_that_refuses_a_choice_gets_the_old_one_back() {
        let mut picker = Picker::new(Some("1".into()), setup(&[]), 0.);
        let owner = || Some("1".into());
        picker.update(picker.setup.clone(), owner(), 0.);
        assert_eq!(picker.select(4, false, 0.), Some("4".into()));
        for frame in 1..200 {
            let now = f64::from(frame) * FRAME;
            picker.step(now);
            picker.update(picker.setup.clone(), owner(), now);
        }
        assert_eq!(picker.position.get(), 1.);
        assert_eq!(picker.request, Some("1".into()));
    }

    #[test]
    fn an_arc_caught_on_its_way_goes_on_when_let_go() {
        let mut picker = Picker::new(Some("0".into()), setup(&[]), 0.);
        picker.select(5, false, 0.);
        picker.step(0.1);
        picker.stop(0.1);
        assert!(picker.position.get() > 0.1 && picker.position.get() < 4.9);
        picker.drag = Some(Drag {
            from: picker.position.get(),
            last: 0.,
            time: 0.1,
            velocity: 0.,
            moved: false,
            pressed: None,
        });
        assert_eq!(picker.release(0.5), None);
        assert_eq!(settle(&mut picker, 0.5), [""; 0]);
        assert_eq!(picker.position.get(), 5.);
    }

    #[test]
    fn a_removed_choice_does_not_come_back() {
        let mut picker = Picker::new(Some("5".into()), setup(&[]), 0.);
        let all = picker.setup.clone();
        let mut fewer = all.clone();
        fewer.options = all.options[..3].into();
        picker.update(fewer, None, 0.1);
        assert_eq!(picker.selected, Some("0".into()));
        picker.update(all, None, 0.2);
        assert_eq!(picker.selected, Some("0".into()));
    }

    #[test]
    fn keys_stop_at_the_ends() {
        assert_eq!(next_choice("down", false, 4, 5), Some(4));
        assert_eq!(next_choice("up", true, 3, 5), Some(0));
        assert_eq!(next_choice("pagedown", false, 1, 20), Some(6));
        assert_eq!(next_choice("end", false, 0, 0), None);
        assert_eq!(next_choice("a", false, 0, 5), None);
    }

    /// A turned choice is hit where it is drawn, not where it was laid out.
    #[test]
    fn hits_follow_the_turn() {
        let geometry = Geometry::new(ArcPickerSide::Right, 560., 180., 260., 48., 9);
        let place = geometry.place(4., 150.);
        let start = [place.left, place.top + ROW / 2.];
        let (sin, cos) = place.angle.sin_cos();
        assert!(place.contains(start[0] + 140. * cos, start[1] + 140. * sin));
        assert!(!place.contains(start[0] + 140., start[1]));
    }
}

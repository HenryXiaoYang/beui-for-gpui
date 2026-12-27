//! What a browser does for a box that scrolls: keys move it, and it gets there smoothly.

// Only some components scroll.
#![cfg_attr(not(feature = "all"), allow(dead_code))]

use crate::prelude::*;
use gpui::{KeyDownEvent, ScrollHandle};

/// How far an arrow key scrolls.
const ARROW: f64 = 40.;
/// The most that a page key leaves in view on macOS, in device pixels.
const OVERLAP: f64 = 40.;

/// Where a key scrolls to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum KeyScroll {
    By(f64),
    Start,
    End,
}

impl KeyScroll {
    /// What `event` asks of a box that shows a length of `view`. `focused` tells whether the box
    /// itself has focus rather than something in it, where the space bar presses that.
    pub(crate) fn new(
        event: &KeyDownEvent,
        horizontal: bool,
        view: f64,
        focused: bool,
        window: &Window,
    ) -> Option<Self> {
        let mac = cfg!(target_os = "macos");
        let mut page = view * 0.875;
        if mac {
            page = page.max(view - OVERLAP / f64::from(window.scale_factor()));
        }
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        if modifiers.control || modifiers.function || modifiers.shift && key != "space" {
            return None;
        }
        if modifiers.alt || modifiers.platform {
            return match (key, modifiers.platform, modifiers.alt) {
                ("up", false, true) if mac => Some(Self::By(-page)),
                ("down", false, true) if mac => Some(Self::By(page)),
                ("up", true, false) if mac => Some(Self::Start),
                ("down", true, false) if mac => Some(Self::End),
                _ => None,
            };
        }
        let [back, forward] = if horizontal {
            ["left", "right"]
        } else {
            ["up", "down"]
        };
        Some(match key {
            _ if key == back => Self::By(-ARROW),
            _ if key == forward => Self::By(ARROW),
            "pageup" => Self::By(-page),
            "pagedown" => Self::By(page),
            "home" => Self::Start,
            "end" => Self::End,
            "space" if focused && modifiers.shift => Self::By(-page),
            "space" if focused => Self::By(page),
            _ => return None,
        })
    }

    /// The offset it leads to from `goal`, in a box that scrolls as far as `end`.
    pub(crate) fn from(self, goal: f64, end: f64) -> f64 {
        match self {
            Self::By(distance) => (goal + distance).clamp(0., end.max(0.)),
            Self::Start => 0.,
            Self::End => end.max(0.),
        }
    }
}

/// How long a scroll takes, and how it speeds up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Pace {
    /// For a key: always the same time.
    Key,
    /// For `scrollTo` with `behavior: "smooth"`: farther takes longer, up to a point.
    Smooth,
}

impl Pace {
    fn duration(self, distance: f64) -> f64 {
        match self {
            Self::Key => 0.15,
            Self::Smooth => (distance.abs().sqrt() / 60.).min(1.5),
        }
    }

    fn ease(self) -> Ease {
        match self {
            Self::Key => Ease(0.42, 0., 0.58, 1.),
            Self::Smooth => Ease(0.4, 0., 0., 1.),
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Part {
    distance: f64,
    since: f64,
    pace: Pace,
}

impl Part {
    /// How far it still has to go.
    fn left(&self, now: f64) -> f64 {
        let progress = ((now - self.since) / self.pace.duration(self.distance)).max(0.);
        if progress >= 1. || self.distance == 0. {
            return 0.;
        }
        self.distance * (1. - f64::from(self.pace.ease().at(progress as f32)))
    }
}

/// A smooth scroll. One that is sent farther keeps its speed: each new stretch is added to those
/// that still run. Starting over instead, it would never reach a goal that moves all the time.
#[derive(Clone, Debug)]
pub(crate) struct Glide {
    pub(crate) to: f64,
    parts: Vec<Part>,
}

impl Glide {
    pub(crate) fn new(from: f64, to: f64, pace: Pace, now: f64) -> Self {
        let mut glide = Self {
            to: from,
            parts: Vec::new(),
        };
        glide.extend(to, pace, now);
        glide
    }

    /// Sends it on to `to`.
    pub(crate) fn extend(&mut self, to: f64, pace: Pace, now: f64) {
        self.parts.retain(|part| part.left(now) != 0.);
        self.parts.push(Part {
            distance: to - self.to,
            since: now,
            pace,
        });
        self.to = to;
    }

    /// Corrects where it leads, because the goal turned out to be somewhere else.
    pub(crate) fn correct(&mut self, to: f64) {
        if let Some(part) = self.parts.last_mut() {
            part.distance += to - self.to;
        }
        self.to = to;
    }

    /// Keeps going to the same content after what is above it has grown by `by`.
    pub(crate) fn shift(&mut self, by: f64) {
        self.to += by;
    }

    /// Where it is, and whether it has arrived.
    pub(crate) fn at(&self, now: f64) -> (f64, bool) {
        let left: f64 = self.parts.iter().map(|part| part.left(now)).sum();
        let arrived = self.parts.iter().all(|part| part.left(now) == 0.);
        (self.to - left, arrived)
    }
}

/// The smooth scrolls of a [`ScrollHandle`], up and down. The wheel takes over from them.
#[derive(Default)]
pub(crate) struct HandleGlide {
    glide: Option<Glide>,
    /// Where it last left the content, which is elsewhere once the wheel has moved it.
    at: f32,
}

impl HandleGlide {
    /// Gives up once something else has moved the content.
    fn check(&mut self, scroll: &ScrollHandle) {
        if (f32::from(-scroll.offset().y) - self.at).abs() > 0.5 {
            self.glide = None;
        }
    }

    /// Sets off for `to` at the time `start`.
    pub(crate) fn go(&mut self, scroll: &ScrollHandle, to: f32, pace: Pace, start: f64, cx: &App) {
        self.check(scroll);
        self.at = f32::from(-scroll.offset().y);
        match &mut self.glide {
            _ if motion::reduced_motion(cx) => {
                scroll.set_offset(point(scroll.offset().x, px(-to)));
                self.glide = None;
            }
            Some(glide) => glide.extend(to.into(), pace, start),
            None => self.glide = Some(Glide::new(self.at.into(), to.into(), pace, start)),
        }
    }

    /// Moves `scroll` along, and says whether there is more to come.
    pub(crate) fn step(&mut self, scroll: &ScrollHandle, now: f64) -> bool {
        self.check(scroll);
        let Some(glide) = &self.glide else {
            return false;
        };
        let (at, arrived) = glide.at(now);
        self.at = at as f32;
        scroll.set_offset(point(scroll.offset().x, px(-self.at)));
        if arrived {
            self.glide = None;
        }
        !arrived
    }

    /// Starts the scroll that `event` asks for, and says whether there is one.
    pub(crate) fn press(
        &mut self,
        scroll: &ScrollHandle,
        event: &KeyDownEvent,
        focused: bool,
        window: &Window,
        cx: &App,
    ) -> bool {
        let view = f32::from(scroll.bounds().size.height);
        let Some(key) = KeyScroll::new(event, false, view.into(), focused, window) else {
            return false;
        };
        self.check(scroll);
        let goal = match &self.glide {
            Some(glide) => glide.to,
            None => f32::from(-scroll.offset().y).into(),
        };
        let to = key.from(goal, f32::from(scroll.max_offset().y).into());
        if to == goal {
            return false;
        }
        self.go(scroll, to as f32, Pace::Key, motion::now(cx), cx);
        true
    }

    pub(crate) fn shift(&mut self, by: f32) {
        self.at += by;
        if let Some(glide) = &mut self.glide {
            glide.shift(by.into());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_glides_as_chrome_does() {
        let glide = Glide::new(0., 1600., Pace::Smooth, 1.);
        assert_eq!(glide.at(1.), (0., false));
        // Measured in Chrome 159: 652 at 166ms, 1016 at 216ms, 1433 at 366ms, there after 648ms.
        for (at, y) in [(1.166, 652.), (1.216, 1016.), (1.366, 1433.)] {
            assert!((glide.at(at).0 - y).abs() < 30., "{:?}", glide.at(at));
        }
        assert_eq!(glide.at(1.67), (1600., true));
        // 5,000px took it 1.18s, and 20,000 or 55,000 took 1.5s.
        for (distance, seconds) in [(5_000., 1.18), (20_000., 1.5), (55_000., 1.5)] {
            let glide = Glide::new(0., distance, Pace::Smooth, 0.);
            assert!(!glide.at(seconds - 0.02).1 && glide.at(seconds + 0.01).1);
        }
    }

    /// Chrome was at 262 after 303ms and at 336 after 371ms, with the arrow pressed every 33ms.
    #[test]
    fn a_held_key_keeps_its_speed() {
        let mut glide = Glide::new(0., 40., Pace::Key, 0.03);
        for press in 1..9 {
            let to = glide.to + 40.;
            glide.extend(to, Pace::Key, 0.03 + f64::from(press) * 0.034);
        }
        let (early, late) = (glide.at(0.303).0, glide.at(0.371).0);
        assert!(
            (early - 262.).abs() < 25. && (late - 336.).abs() < 15.,
            "{early} {late}"
        );
        assert_eq!(glide.at(1.), (360., true));
    }

    #[test]
    fn a_goal_that_keeps_moving_is_not_lost() {
        let mut glide = Glide::new(0., 24., Pace::Smooth, 0.);
        for line in 1..300 {
            let now = f64::from(line) * 0.016;
            glide.extend(glide.to + 24., Pace::Smooth, now);
            assert!(glide.to - glide.at(now).0 < 150.);
            assert!(glide.parts.len() < 10);
        }
    }
}

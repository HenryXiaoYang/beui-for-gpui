//! What a browser does for a box that scrolls: the keys move it, smoothly.

use crate::prelude::*;
use gpui::{KeyDownEvent, ScrollHandle};

/// How far an arrow key scrolls, as in Chrome.
const ARROW: f32 = 40.;
/// The most that a page key leaves in view, in device pixels.
const OVERLAP: f32 = 40.;
/// How long Chrome takes, however far it is.
const DURATION: f32 = 0.15;
const EASE: Ease = Ease(0.42, 0., 0.58, 1.);

/// A scroll that a key started.
#[derive(Clone, Copy)]
pub(super) struct Glide {
    from: f32,
    to: f32,
    since: f64,
    /// Where it last left the content, which is elsewhere once the wheel has moved it.
    at: f32,
}

impl Glide {
    /// Where it should be, and whether it has arrived.
    fn position(&self, now: f64) -> (f32, bool) {
        let progress = (now - self.since) as f32 / DURATION;
        if progress >= 1. {
            return (self.to, true);
        }
        (self.from + (self.to - self.from) * EASE.at(progress), false)
    }

    /// Keeps going to the same content after what is above it has grown by `by`.
    pub fn shift(&mut self, by: f32) {
        self.from += by;
        self.to += by;
        self.at += by;
    }
}

/// Moves `scroll` along, and says whether there is more to come.
pub(super) fn step(glide: &mut Option<Glide>, scroll: &ScrollHandle, now: f64) -> bool {
    let Some(on) = glide else {
        return false;
    };
    let offset = scroll.offset();
    if (f32::from(-offset.y) - on.at).abs() > 0.5 {
        *glide = None;
        return false;
    }
    let (at, arrived) = on.position(now);
    on.at = at;
    scroll.set_offset(point(offset.x, px(-at)));
    if arrived {
        *glide = None;
    }
    !arrived
}

/// Starts the scroll that `event` asks for, and says whether there is one. `focused` tells whether
/// the box itself has focus rather than something in it, where the space bar presses that.
pub(super) fn press(
    glide: &mut Option<Glide>,
    scroll: &ScrollHandle,
    event: &KeyDownEvent,
    focused: bool,
    window: &Window,
    cx: &App,
) -> bool {
    let modifiers = event.keystroke.modifiers;
    if modifiers.control || modifiers.alt || modifiers.platform || modifiers.function {
        return false;
    }
    let from = f32::from(-scroll.offset().y);
    let goal = glide.map_or(from, |glide| glide.to);
    let view = f32::from(scroll.bounds().size.height);
    let page = (view * 0.875).max(view - OVERLAP / window.scale_factor());
    let end = f32::from(scroll.max_offset().y);
    let to = match event.keystroke.key.as_str() {
        "up" => goal - ARROW,
        "down" => goal + ARROW,
        "pageup" => goal - page,
        "pagedown" => goal + page,
        "home" => 0.,
        "end" => end,
        "space" if focused => goal + if modifiers.shift { -page } else { page },
        _ => return false,
    }
    .clamp(0., end);
    if to == goal {
        return false;
    }
    *glide = Some(Glide {
        from: if motion::reduced_motion(cx) { to } else { from },
        to,
        since: motion::now(cx),
        at: from,
    });
    true
}

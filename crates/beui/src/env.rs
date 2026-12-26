//! What components take from the world besides input: chance and the date. Both can be pinned, so
//! that a component draws the same thing twice.

use gpui::{App, Global};
use jiff::Zoned;

#[derive(Default)]
struct Env {
    random: Option<u32>,
    now: Option<(Zoned, f64)>,
}

impl Global for Env {}

/// A number from 0 up to 1, in place of `Math.random()`.
pub fn random(cx: &mut App) -> f32 {
    let env = cx.default_global::<Env>();
    let state = env.random.unwrap_or_else(|| {
        use std::hash::{BuildHasher as _, RandomState};
        RandomState::new().hash_one(0) as u32
    });
    let next = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    env.random = Some(next);
    (f64::from(next) / 4_294_967_296.) as f32
}

/// The date and time here, in place of `new Date()`.
pub fn now(cx: &App) -> Zoned {
    match cx.try_global::<Env>().and_then(|env| env.now.as_ref()) {
        Some((start, at)) => {
            let passed = ((crate::motion::now(cx) - at) * 1000.).round() as i64;
            start.saturating_add(jiff::SignedDuration::from_millis(passed))
        }
        None => Zoned::now(),
    }
}

/// The time of the frame that shows what happens at `time`. A browser draws what a timer changed in
/// its next frame, but GPUI's test clock lets it be drawn at once.
pub(crate) fn frame_time(time: f64, cx: &App) -> f64 {
    const FRAME: f64 = 0.016;
    match cx.try_global::<Env>().and_then(|env| env.now.as_ref()) {
        Some((_, at)) => at + ((time - at) / FRAME - 1e-3).ceil() * FRAME,
        None => time,
    }
}

/// Makes [`random`] and [`now`] repeatable, for screenshots. The date moves with the app's clock,
/// and CSS transitions start on frames 16ms apart from here.
pub fn pin(seed: u32, date: Zoned, cx: &mut App) {
    crate::motion::restart_clock();
    let at = crate::motion::now(cx);
    let env = cx.default_global::<Env>();
    env.random = Some(seed);
    env.now = Some((date, at));
}

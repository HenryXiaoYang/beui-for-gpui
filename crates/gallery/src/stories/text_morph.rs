use beui::{prelude::*, text::tracking, text_morph::TextMorph};

const WORDS: [&str; 6] = ["Plan", "Planning", "Planned", "Ship", "Shipping", "Shipped"];
/// Seconds.
const INTERVAL: f32 = 1.6;

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let pointer = pointer("stage", window, cx);
    let index = autoplay(pointer.hovered, window, cx);
    pointer
        .track(div().id("stage"))
        .type_3xl()
        .medium()
        .child(TextMorph::new("word", WORDS[index % WORDS.len()]).tracking(tracking::TIGHT))
        .into_any_element()
}

/// Counts intervals, except while paused or with reduced motion.
fn autoplay(paused: bool, window: &mut Window, cx: &mut App) -> usize {
    let paused = paused || motion::reduced_motion(cx);
    let run_for = paused.then_some(0.);
    let elapsed = motion::elapsed("since", paused, run_for, window, cx);
    let steps = window.use_keyed_state("steps", cx, |_, _| (0, 0));
    steps.update(cx, |(before, now), _| {
        if paused {
            *before = *now;
        } else {
            *now = *before + (elapsed / INTERVAL + 1e-3) as usize;
        }
        *now
    })
}

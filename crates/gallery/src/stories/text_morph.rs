use beui::{prelude::*, text::tracking, text_morph::TextMorph};

const WORDS: [&str; 6] = ["Plan", "Planning", "Planned", "Ship", "Shipping", "Shipped"];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let (tick, stage) = crate::autoplay::autoplay(1.6, window, cx);
    let index = window.use_keyed_state("index", cx, |_, _| 0);
    if tick {
        index.update(cx, |index, _| *index = (*index + 1) % WORDS.len());
    }
    let word = WORDS[*index.read(cx)];
    stage
        .type_3xl()
        .medium()
        .child(TextMorph::new("word", word).tracking(tracking::TIGHT))
        .into_any_element()
}

use beui::{prelude::*, text_animation::TextScramble};

const PHRASES: [&str; 3] = [
    "Inspecting the repository",
    "Running the checks",
    "Preparing the update",
];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let index = window.use_keyed_state("index", cx, |_, _| 0);
    let phrase = PHRASES[*index.read(cx)];
    let next = move |cx: &mut App| {
        index.update(cx, |index, cx| {
            *index = (*index + 1) % PHRASES.len();
            cx.notify();
        })
    };
    div()
        .flex()
        .flex_col()
        .w_full()
        .items_center()
        .gap_8()
        .child(
            TextScramble::new("phrase", phrase)
                .mono()
                .type_xl()
                .medium(),
        )
        .child(super::text_reveal::press_button(
            "Next phrase",
            next,
            window,
            cx,
        ))
        .into_any_element()
}

use beui::{
    loading_states::{ReasoningText, ReasoningTextVariant},
    prelude::*,
    text::tracking,
};

pub fn story(_: &mut Window, cx: &mut App) -> AnyElement {
    const PHRASES: [&str; 4] = [
        "Thinking",
        "Reading the request",
        "Working through the details",
        "Preparing the answer",
    ];
    const SCRAMBLED: [&str; 4] = ["Thinking", "Searching", "Reasoning", "Composing"];
    let examples = [
        ("CASCADE", ReasoningTextVariant::Cascade, PHRASES),
        ("SWAP", ReasoningTextVariant::Swap, PHRASES),
        ("SCRAMBLE", ReasoningTextVariant::Scramble, SCRAMBLED),
    ];
    let faint = alpha(cx.theme().muted_foreground, 0.6);
    div()
        .flex()
        .flex_col()
        .w_full()
        .max_w(px(384.))
        .gap_7()
        .children(examples.map(|(label, variant, phrases)| {
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap_2()
                .child(
                    div()
                        .type_ratio(11.)
                        .medium()
                        .text_color(faint)
                        .child(text(label).tracking(tracking::WIDER)),
                )
                .child(
                    ReasoningText::new(label)
                        .variant(variant)
                        .phrases(phrases)
                        .type_base(),
                )
        }))
        .into_any_element()
}

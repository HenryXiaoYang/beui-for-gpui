use beui::{prelude::*, range_slider::InlineSlider};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    let preview = div().w_full().max_w_96().child(
        InlineSlider::new("slider")
            .sound(true)
            .default_value(48.)
            .min(8.)
            .max(128.)
            .step(8.)
            .label("Icon size")
            .aria_label("Icon size")
            .format_value_text(|value| format!("{value} pixels")),
    );
    // What the preview doesn't show.
    let more = div()
        .absolute()
        .left(px(40.))
        .top(px(175.))
        .w(px(384.))
        .flex()
        .flex_col()
        .gap_2()
        .child(
            InlineSlider::new("long")
                .label("A label that is far too long for its part of it")
                .default_value(50.)
                .format(|value| format!("{value} of one hundred, more or less")),
        )
        .child(
            InlineSlider::new("few")
                .label("Few")
                .max(3.)
                .default_value(2.)
                .disabled(true),
        );
    div()
        .size_full()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .child(preview)
        .child(more)
        .into_any_element()
}

use beui::{prelude::*, range_slider::InlineSlider};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .w_full()
        .max_w_96()
        .child(
            InlineSlider::new("slider")
                .sound()
                .default_value(48.)
                .min(8.)
                .max(128.)
                .step(8.)
                .label("Icon size")
                .aria_label("Icon size")
                .format_value_text(|value| format!("{value} pixels")),
        )
        .into_any_element()
}

use beui::{prelude::*, range_slider::BubbleSlider};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let value = window.use_keyed_state("value", cx, |_, _| 28.);
    div()
        .flex()
        .flex_col()
        .gap_1()
        .w_full()
        .max_w_96()
        .child(
            div()
                .type_sm()
                .text_color(theme.muted_foreground)
                .child(text("Drag fast and the bubble leans")),
        )
        .child(
            BubbleSlider::new("slider")
                .sound()
                .value(*value.read(cx))
                .on_change(move |next, _, cx| value.write(cx, *next))
                .aria_label("Value"),
        )
        .into_any_element()
}

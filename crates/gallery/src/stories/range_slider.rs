use beui::{prelude::*, range_slider::RangeSlider};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let value = window.use_keyed_state("value", cx, |_, _| 40.);
    let current = *value.read(cx);
    div()
        .flex()
        .flex_col()
        .gap_3()
        .w_full()
        .max_w_96()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .type_sm()
                .text_color(theme.muted_foreground)
                .child(text("Drag the handle"))
                .child(
                    div()
                        .text_color(theme.foreground)
                        .child(text(current.to_string()).tabular()),
                ),
        )
        .child(
            RangeSlider::new("slider")
                .sound()
                .value(current)
                .on_change(move |next, _, cx| value.write(cx, *next))
                .step(5.)
                .aria_label("Value"),
        )
        .into_any_element()
}

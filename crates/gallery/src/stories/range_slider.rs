use beui::{prelude::*, range_slider::RangeSlider};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let value = window.use_keyed_state("value", cx, |_, _| 40.);
    let current = *value.read(cx);
    let preview = div()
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
                .sound(true)
                .value(current)
                .on_change(move |next, _, cx| value.write(cx, next))
                .step(5.)
                .aria_label("Value"),
        );
    // What the preview doesn't show.
    let more = div()
        .absolute()
        .left(px(40.))
        .top(px(205.))
        .w(px(384.))
        .flex()
        .flex_col()
        .gap_2()
        .child(
            RangeSlider::new("steps")
                .default_value(6.)
                .max(10.)
                .step(4.)
                .disabled(true),
        )
        .child(
            RangeSlider::new("plain")
                .default_value(70.)
                .show_ticks(false),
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

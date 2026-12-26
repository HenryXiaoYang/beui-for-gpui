use beui::{prelude::*, range_slider::WaveSlider};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let value = window.use_keyed_state("value", cx, |_, _| 45.);
    let current = *value.read(cx);
    let preview = div()
        .flex()
        .flex_col()
        .gap_2()
        .w_full()
        .max_w(px(448.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .type_sm()
                .text_color(theme.muted_foreground)
                .child(text("Gain"))
                .child(
                    div()
                        .text_color(theme.foreground)
                        .child(text(current.to_string()).tabular()),
                ),
        )
        .child(
            WaveSlider::new("slider")
                .sound(true)
                .value(current)
                .on_change(move |next, _, cx| value.write(cx, next))
                .aria_label("Gain"),
        );
    // What the preview doesn't show.
    let more = div()
        .absolute()
        .left(px(40.))
        .top(px(225.))
        .w(px(448.))
        .flex()
        .flex_col()
        .gap_2()
        .child(
            WaveSlider::new("bars")
                .bars(12)
                .default_value(70.)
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

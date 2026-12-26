use beui::{prelude::*, range_slider::WaveSlider};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let value = window.use_keyed_state("value", cx, |_, _| 45.);
    let current = *value.read(cx);
    div()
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
                .sound()
                .value(current)
                .on_change(move |next, _, cx| value.write(cx, *next))
                .aria_label("Gain"),
        )
        .into_any_element()
}

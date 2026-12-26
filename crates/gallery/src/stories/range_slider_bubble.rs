use beui::{prelude::*, range_slider::BubbleSlider};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let value = window.use_keyed_state("value", cx, |_, _| 28.);
    let preview = div()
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
                .sound(true)
                .value(*value.read(cx))
                .on_change(move |next, _, cx| value.write(cx, next))
                .aria_label("Value"),
        );
    // What the preview doesn't show.
    let more = div()
        .absolute()
        .left(px(40.))
        .top(px(225.))
        .w(px(384.))
        .flex()
        .flex_col()
        .gap_2()
        .child(BubbleSlider::new("off").default_value(62.).disabled(true));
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

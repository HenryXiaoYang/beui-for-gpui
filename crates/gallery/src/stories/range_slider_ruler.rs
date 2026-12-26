use beui::{prelude::*, range_slider::RulerSlider};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let value = window.use_keyed_state("value", cx, |_, _| 72.5);
    let preview = div().w_full().max_w_96().child(
        RulerSlider::new("slider")
            .sound(true)
            .value(*value.read(cx))
            .on_change(move |next, _, cx| value.write(cx, next))
            .min(40.)
            .max(120.)
            .step(0.5)
            .gap(12.)
            .major_every(10)
            .unit("kg")
            .aria_label("Weight"),
    );
    // What the preview doesn't show.
    let more = div()
        .absolute()
        .left(px(40.))
        .top(px(200.))
        .w(px(384.))
        .flex()
        .flex_col()
        .gap_2()
        .child(
            RulerSlider::new("uneven")
                .max(10.)
                .step(4.)
                .default_value(10.)
                .gap(40.)
                .major_every(1)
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

use beui::{prelude::*, range_slider::FluidSlider};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let value = window.use_keyed_state("value", cx, |_, _| 35.);
    let preview = div().w_full().max_w_96().child(
        FluidSlider::new("slider")
            .sound(true)
            .value(*value.read(cx))
            .on_change(move |next, _, cx| value.write(cx, next))
            .label("Brightness")
            .aria_label("Brightness"),
    );
    // What the preview doesn't show.
    let more = div()
        .absolute()
        .left(px(40.))
        .top(px(190.))
        .w(px(384.))
        .flex()
        .flex_col()
        .gap_2()
        .child(
            FluidSlider::new("long")
                .label("A label that is far too long to fit on one line of a slider")
                .default_value(62.)
                .format(|value| format!("{value} of 100")),
        )
        .child(FluidSlider::new("off").default_value(30.).disabled(true));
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

use beui::{prelude::*, range_slider::FluidSlider};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let value = window.use_keyed_state("value", cx, |_, _| 35.);
    div()
        .w_full()
        .max_w_96()
        .child(
            FluidSlider::new("slider")
                .sound()
                .value(*value.read(cx))
                .on_change(move |next, _, cx| value.write(cx, *next))
                .label("Brightness")
                .aria_label("Brightness"),
        )
        .into_any_element()
}

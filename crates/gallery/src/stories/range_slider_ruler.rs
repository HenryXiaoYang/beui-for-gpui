use beui::{prelude::*, range_slider::RulerSlider};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let value = window.use_keyed_state("value", cx, |_, _| 72.5);
    div()
        .w_full()
        .max_w_96()
        .child(
            RulerSlider::new("slider")
                .sound()
                .value(*value.read(cx))
                .on_change(move |next, _, cx| value.write(cx, *next))
                .min(40.)
                .max(120.)
                .step(0.5)
                .gap(12.)
                .major_every(10)
                .unit("kg")
                .aria_label("Weight"),
        )
        .into_any_element()
}

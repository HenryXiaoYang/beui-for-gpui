use beui::{adaptive_stepper::AdaptiveStepper, prelude::*};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .min_h(px(320.))
        .w_full()
        .px_4()
        .child(
            AdaptiveStepper::new("guests")
                .default_value(2.)
                .min(0.)
                .max(3.)
                .aria_label("Guests"),
        )
        .into_any_element()
}

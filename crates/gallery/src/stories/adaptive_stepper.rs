use beui::{adaptive_stepper::AdaptiveStepper, prelude::*};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    let preview = div()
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
        );
    // What the preview doesn't show.
    let more = div()
        .absolute()
        .left(px(92.))
        .top(px(204.))
        .flex()
        .flex_col()
        .gap_2()
        .child(AdaptiveStepper::new("off").default_value(2.).disabled(true))
        .child(
            AdaptiveStepper::new("fixed")
                .min(4.)
                .max(4.)
                .format(|value| format!("{value} guests")),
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

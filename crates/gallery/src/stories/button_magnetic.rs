use beui::{
    button::{ButtonVariant, MagneticButton},
    prelude::*,
};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_center()
        .gap_4()
        .child(
            MagneticButton::new("hover")
                .strength(0.35)
                .label("Hover me")
                .child(lucide::ARROW_RIGHT),
        )
        .child(
            MagneticButton::new("subtle")
                .variant(ButtonVariant::Secondary)
                .strength(0.25)
                .label("Subtle pull"),
        )
        .child(
            MagneticButton::new("strong")
                .variant(ButtonVariant::Outline)
                .strength(0.5)
                .label("Strong pull"),
        )
        .into_any_element()
}

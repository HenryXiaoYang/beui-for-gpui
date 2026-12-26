use beui::{
    button::{ButtonSize, MetallicButton},
    prelude::*,
};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_center()
        .gap_3()
        .px_6()
        .py_10()
        .child(
            MetallicButton::new("continue")
                .label("Continue")
                .child(lucide::ARROW_UP_RIGHT),
        )
        .child(
            MetallicButton::new("generate")
                .size(ButtonSize::Sm)
                .child(lucide::SPARKLES.size_3p5())
                .label("Generate"),
        )
        .child(
            MetallicButton::new("magic")
                .size(ButtonSize::Icon)
                .aria_label("Magic tools")
                .child(lucide::SPARKLES),
        )
        .into_any_element()
}

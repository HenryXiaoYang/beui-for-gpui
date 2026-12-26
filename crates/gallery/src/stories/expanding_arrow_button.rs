use beui::{expanding_arrow_button::ExpandingArrowButton, prelude::*};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .child(ExpandingArrowButton::new("demo").label("Book a demo"))
        .into_any_element()
}

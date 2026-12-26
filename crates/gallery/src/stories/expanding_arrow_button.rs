use beui::{
    expanding_arrow_button::{ExpandingArrowButton, HoldActionButton, HoldFill},
    prelude::*,
};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(ExpandingArrowButton::new("demo").label("Book a demo"))
        // Beyond beUI's preview: a disabled button of each kind that can be.
        .child(
            ExpandingArrowButton::new("disabled")
                .disabled(true)
                .label("Not yet"),
        )
        .child(
            HoldActionButton::new("disabled-hold")
                .disabled(true)
                .fill(HoldFill::Horizontal)
                .label("Not yet"),
        )
        .into_any_element()
}

use beui::{
    expandable_control::{ExpandableButton, ExpandableChip},
    prelude::*,
};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    let row = || div().flex().items_center().gap_2();
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_6()
        .child(
            row().child(
                ExpandableButton::new("bell")
                    .icon(lucide::BELL)
                    .label("Notifications"),
            ),
        )
        .child(
            row().child(
                ExpandableChip::new("react")
                    .label("React")
                    .action(lucide::X.size_3p5(), "Remove React"),
            ),
        )
        .into_any_element()
}

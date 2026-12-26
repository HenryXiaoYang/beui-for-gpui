use beui::{
    expandable_control::{ExpandableButton, ExpandableChip},
    prelude::*,
};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    let row = || div().flex().items_center().gap_2();
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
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
        .child(
            div().absolute().bottom_2().left_2().child(
                ExpandableChip::new("vue")
                    .label("Vue")
                    .action(lucide::X.size_3p5(), "Remove Vue")
                    .default_expanded(true)
                    .disabled(true),
            ),
        )
        .child(
            div().absolute().bottom_2().right_2().child(
                ExpandableButton::new("off")
                    .icon(lucide::BELL)
                    .label("Off")
                    .default_expanded(true)
                    .disabled(true),
            ),
        )
        .into_any_element()
}

use beui::{prelude::*, switch::Switch};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            Switch::new("notifications")
                .sound(true)
                .default_checked(true)
                .label("Enable notifications"),
        )
        .child(Switch::new("off").sound(true).checked(false).label("Off"))
        .child(
            Switch::new("disabled")
                .checked(true)
                .disabled(true)
                .label("Disabled"),
        )
        .into_any_element()
}

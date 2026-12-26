use beui::{checkbox::Checkbox, prelude::*};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .w_full()
        .max_w(px(256.))
        .child(
            Checkbox::new("comments")
                .default_checked(true)
                .label("Comments")
                .description("Replies on threads you started."),
        )
        .child(
            Checkbox::new("mentions")
                .default_checked(true)
                .label("Mentions")
                .description("Whenever someone tags you by name."),
        )
        .child(
            Checkbox::new("digest")
                .label("Weekly digest")
                .description("A summary of activity every Monday."),
        )
        .child(
            Checkbox::new("sms")
                .checked(false)
                .disabled(true)
                .label("SMS alerts")
                .description("Add a phone number to enable."),
        )
        .into_any_element()
}

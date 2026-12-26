use beui::{copy_button::CopyButton, prelude::*};
use std::time::Duration;

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    let preview = CopyButton::new("copy", "npx shadcn@latest add @beui/copy-button")
        .sound(true)
        .show_label(true);
    let more = div()
        .absolute()
        .left_2()
        .top(px(84.))
        .flex()
        .gap_2()
        .child(CopyButton::new("icon", "beui").timeout(Duration::from_millis(400)))
        .child(
            CopyButton::new("disabled", "beui")
                .show_label(true)
                .disabled(true),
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

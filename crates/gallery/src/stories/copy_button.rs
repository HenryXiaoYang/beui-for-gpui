use beui::{copy_button::CopyButton, prelude::*};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    CopyButton::new("copy")
        .sound()
        .value("npx shadcn@latest add @beui/copy-button")
        .show_label()
        .into_any_element()
}

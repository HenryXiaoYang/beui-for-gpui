use beui::{not_found::NotFoundTerminal, prelude::*};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .w_full()
        .child(NotFoundTerminal::new("page"))
        .into_any_element()
}

use beui::{not_found::NotFoundStacked, prelude::*};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .w_full()
        .child(NotFoundStacked::new("page"))
        .into_any_element()
}

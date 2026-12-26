use beui::{not_found::NotFoundGlitch, prelude::*};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .w_full()
        .child(NotFoundGlitch::new("page"))
        .into_any_element()
}

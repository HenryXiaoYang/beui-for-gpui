use beui::{not_found::NotFoundMagnetic, prelude::*};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .w_full()
        .child(NotFoundMagnetic::new("page"))
        .into_any_element()
}

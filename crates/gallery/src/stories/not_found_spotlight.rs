use beui::{not_found::NotFoundSpotlight, prelude::*};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .w_full()
        .child(NotFoundSpotlight::new("page"))
        .into_any_element()
}

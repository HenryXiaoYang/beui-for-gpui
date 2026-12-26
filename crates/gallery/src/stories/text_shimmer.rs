use beui::{prelude::*, text_animation::TextShimmer};
use std::time::Duration;

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(
            TextShimmer::new("projects", "Loading projects…")
                .type_3xl()
                .semibold(),
        )
        .child(
            TextShimmer::new("fast", "Faster shimmer")
                .duration(Duration::from_millis(1500))
                .type_sm(),
        )
        .into_any_element()
}

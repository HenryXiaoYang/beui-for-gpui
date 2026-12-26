use beui::{loading_states::ThinkingShimmer, prelude::*};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    ThinkingShimmer::new("thinking")
        .type_lg()
        .into_any_element()
}

use beui::{loading_states::AgentProgress, prelude::*};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    AgentProgress::new("progress")
        .label("Churning")
        .initial_seconds(151.6)
        .type_base()
        .into_any_element()
}

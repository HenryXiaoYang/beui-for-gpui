use beui::{loading_states::AgentProgress, prelude::*};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    AgentProgress::new("progress")
        .label("Churning")
        .default_elapsed(std::time::Duration::from_millis(151_600))
        .type_base()
        .into_any_element()
}

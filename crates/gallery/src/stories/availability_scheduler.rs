use beui::{availability_scheduler::AvailabilityScheduler, prelude::*};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .w_full()
        .justify_center()
        .child(AvailabilityScheduler::new("hours"))
        .into_any_element()
}

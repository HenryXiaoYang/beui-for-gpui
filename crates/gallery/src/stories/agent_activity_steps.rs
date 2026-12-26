use super::agent_activity_text::{demo, stage};
use beui::{
    agent_activity::{AgentActivityKind, AgentActivityStep, AgentStepStatus},
    prelude::*,
};
use std::time::Duration;

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let steps = [
        AgentActivityStep::new("brief", "Reading the product brief"),
        AgentActivityStep::new("patterns", "Mapping the interaction patterns"),
        AgentActivityStep::new("states", "Connecting the loading and completion states")
            .meta("3 states"),
        AgentActivityStep::new("verify", "Verifying the final behavior"),
    ];
    // Three more steps, all of them done, and complete.
    let (demo, step, activity) = demo(&[850, 1650, 2450, 3300, 4200], window, cx);
    let visible = (step + 1).min(steps.len());
    let steps = steps.into_iter().take(visible).enumerate();
    let activity = activity
        .content_type(AgentActivityKind::Step)
        .duration(Duration::from_millis(4200))
        .items(steps.map(|(nth, item)| {
            item.status(if step >= 4 || nth + 1 < visible {
                AgentStepStatus::Complete
            } else {
                AgentStepStatus::Active
            })
        }));
    stage(activity, demo, 512., 330., window, cx)
}

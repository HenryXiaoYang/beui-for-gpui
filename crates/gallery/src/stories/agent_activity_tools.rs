use super::agent_activity_text::{demo, stage};
use beui::{
    agent_activity::{AgentActivityKind, AgentActivityTool},
    prelude::*,
};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let tools = [
        AgentActivityTool::new("read", "read", "campaign-notes.md"),
        AgentActivityTool::new("edit", "edit", "launch-plan.ts")
            .additions(42)
            .deletions(8),
        AgentActivityTool::new("run", "run", "bun test launch"),
    ];
    let (demo, step, activity) = demo(&[550, 1400, 2250, 3600], window, cx);
    let activity = activity
        .content_type(AgentActivityKind::Tool)
        .items(tools.into_iter().take(step));
    stage(activity, demo, 512., 330., window, cx)
}

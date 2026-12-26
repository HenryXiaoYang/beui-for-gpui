use super::agent_activity_text::{demo, stage};
use beui::{
    agent_activity::{AgentActivityKind, AgentActivityTrace},
    prelude::*,
};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let traces = [
        (
            "plan",
            "thinking",
            "Thinking",
            "Mapping the interaction flow…",
        ),
        (
            "decision",
            "message",
            "Decision",
            "Use one compact disclosure",
        ),
        (
            "write",
            "write",
            "Draft component",
            "components/agents/run-log.tsx",
        ),
        ("verify", "run", "Validate types", "bun run typecheck"),
        ("inspect", "read", "Inspect preview", "activity-preview.png"),
    ];
    let times = [250, 900, 1550, 2200, 2850, 3500];
    let (demo, step, activity) = demo(&times, window, cx);
    let traces = traces.into_iter().take(step);
    let activity = activity
        .content_type(AgentActivityKind::Trace)
        .active_label("Running the agent trace…")
        .max_height(190.)
        .items(traces.map(|(id, kind, label, detail)| {
            AgentActivityTrace::new(id, kind, label).detail(detail)
        }));
    stage(activity, demo, 576., 300., window, cx)
}

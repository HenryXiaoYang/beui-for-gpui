use super::agent_activity_text::{demo, stage};
use beui::{
    agent_activity::{
        AgentActivitySearch, AgentActivityStep, AgentActivityTool, AgentSearchResult,
        AgentStepStatus,
    },
    prelude::*,
};
use std::time::Duration;

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let times = [850, 1900, 2950, 4000, 4900];
    let (demo, step, activity) = demo(&times, window, cx);
    let brief = if step == 0 {
        AgentStepStatus::Active
    } else {
        AgentStepStatus::Complete
    };
    let mut activity = activity
        .duration(Duration::from_millis(5100))
        .item(AgentActivityStep::new("brief", "Reading the launch brief").status(brief));
    if step >= 1 {
        let mut search =
            AgentActivitySearch::new("search", "independent coffee roasters in Portland");
        if step >= 2 {
            let results = [
                ("heart", "Heart Coffee", "heartroasters.com"),
                ("coava", "Coava Coffee", "coavacoffee.com"),
                ("upper-left", "Upper Left Roasters", "upperleftroasters.com"),
            ];
            let results =
                results.map(|(id, title, domain)| AgentSearchResult::new(id, title).domain(domain));
            search = search.results(results).more_count(5);
        }
        activity = activity.item(search);
    }
    if step >= 3 {
        activity = activity.item(AgentActivityTool::new("read", "read", "campaign-notes.md"));
    }
    if step >= 4 {
        activity = activity
            .item(
                AgentActivityTool::new("edit", "edit", "launch-plan.ts")
                    .additions(42)
                    .deletions(8),
            )
            .item(AgentActivityTool::new("run", "run", "bun test launch"))
            .item(AgentActivityStep::new(
                "verify",
                "Checking the final campaign plan",
            ));
    }
    stage(activity, demo, 576., 330., window, cx)
}

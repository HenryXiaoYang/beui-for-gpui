use super::{AgentActivityItem, AgentActivityKind as Kind};
use crate::prelude::*;

/// The words of an [`AgentActivity`](super::AgentActivity). `{count}`, `{duration}`, `{seconds}`,
/// `{minutes}`, `{toolCalls}` and `{messages}` stand for what they say.
#[derive(Clone, Debug)]
pub struct AgentActivityLabels {
    /// Header while there are only steps or text, "Thinking…" by default.
    pub thinking: SharedString,
    /// Header while there are only searches, "Searching the web…" by default.
    pub searching: SharedString,
    /// Header while there are only tool calls, "Running tools…" by default.
    pub running_tools: SharedString,
    /// Header while there is only a trace, "Working through the run…" by default.
    pub working_trace: SharedString,
    /// Header while items are mixed or yet to come, "Working through it…" by default.
    pub working_mixed: SharedString,
    /// Header after steps or text, "Thought for {duration}" by default.
    pub thought_for: SharedString,
    /// How `{duration}` is written below a minute, "{seconds}s" by default.
    pub seconds: SharedString,
    /// How `{duration}` is written for whole minutes, "{minutes}m" by default.
    pub minutes: SharedString,
    /// How any other `{duration}` is written, "{minutes}m {seconds}s" by default.
    pub minutes_seconds: SharedString,
    /// Header after searches, "Searched the web" by default.
    pub searched: SharedString,
    /// Header after one tool call, "Ran {count} tool" by default.
    pub ran_tools_one: SharedString,
    /// Header after any other number of tool calls, "Ran {count} tools" by default.
    pub ran_tools_other: SharedString,
    /// Header after a trace, made of the next four texts, "{toolCalls}, {messages}" by default.
    pub trace_summary: SharedString,
    /// `{toolCalls}` when there is one, "{count} tool call" by default.
    pub tool_calls_one: SharedString,
    /// `{toolCalls}` for any other number, "{count} tool calls" by default.
    pub tool_calls_other: SharedString,
    /// `{messages}` when there is one, "{count} message" by default.
    pub messages_one: SharedString,
    /// `{messages}` for any other number, "{count} messages" by default.
    pub messages_other: SharedString,
    /// Header after a mix of one item, "Completed {count} step" by default. A mix has at least two,
    /// so it doesn't show.
    pub completed_steps_one: SharedString,
    /// Header after a mix of items, "Completed {count} steps" by default.
    pub completed_steps_other: SharedString,
    /// Row under the results of a search that has a `more_count`, "+{count} more" by default.
    pub more_results: SharedString,
    /// Stands before the target of a tool call whose action is "read", "Read" by default.
    pub read: SharedString,
    /// Stands before the target of a tool call whose action is "edit", "Edit" by default.
    pub edit: SharedString,
    /// Stands before the target of a tool call whose action is "write", "Write" by default.
    pub write: SharedString,
    /// Stands before the target of a tool call whose action is "run", "Run" by default.
    pub run: SharedString,
}

impl Default for AgentActivityLabels {
    fn default() -> Self {
        Self {
            thinking: "Thinking…".into(),
            searching: "Searching the web…".into(),
            running_tools: "Running tools…".into(),
            working_trace: "Working through the run…".into(),
            working_mixed: "Working through it…".into(),
            thought_for: "Thought for {duration}".into(),
            seconds: "{seconds}s".into(),
            minutes: "{minutes}m".into(),
            minutes_seconds: "{minutes}m {seconds}s".into(),
            searched: "Searched the web".into(),
            ran_tools_one: "Ran {count} tool".into(),
            ran_tools_other: "Ran {count} tools".into(),
            trace_summary: "{toolCalls}, {messages}".into(),
            tool_calls_one: "{count} tool call".into(),
            tool_calls_other: "{count} tool calls".into(),
            messages_one: "{count} message".into(),
            messages_other: "{count} messages".into(),
            completed_steps_one: "Completed {count} step".into(),
            completed_steps_other: "Completed {count} steps".into(),
            more_results: "+{count} more".into(),
            read: "Read".into(),
            edit: "Edit".into(),
            write: "Write".into(),
            run: "Run".into(),
        }
    }
}

fn counted(one: &str, other: &str, count: usize) -> String {
    let words = if count == 1 { one } else { other };
    words.replace("{count}", &count.to_string())
}

impl AgentActivityLabels {
    /// What the header says during the run.
    pub(super) fn active(&self, kind: Kind) -> SharedString {
        match kind {
            Kind::Search => &self.searching,
            Kind::Tool => &self.running_tools,
            Kind::Trace => &self.working_trace,
            Kind::Mixed => &self.working_mixed,
            Kind::Step | Kind::Text => &self.thinking,
        }
        .clone()
    }

    fn duration(&self, seconds: f32) -> String {
        // JavaScript rounds a half up, and nothing here is below zero.
        let seconds = (f64::from(seconds) + 0.5).floor().max(0.) as u64;
        let (minutes, rest) = (seconds / 60, seconds % 60);
        let words = match (minutes, rest) {
            (0, _) => &self.seconds,
            (_, 0) => &self.minutes,
            _ => &self.minutes_seconds,
        };
        let words = words.replace("{minutes}", &minutes.to_string());
        words.replace("{seconds}", &rest.to_string())
    }

    /// What it says afterwards.
    pub(super) fn summary(&self, kind: Kind, items: &[AgentActivityItem], duration: f32) -> String {
        let count = items.len();
        match kind {
            Kind::Step | Kind::Text => {
                let duration = self.duration(duration);
                self.thought_for.replace("{duration}", &duration)
            }
            Kind::Search => self.searched.to_string(),
            Kind::Tool => counted(&self.ran_tools_one, &self.ran_tools_other, count),
            Kind::Trace => {
                let message = |item: &&AgentActivityItem| {
                    matches!(item, AgentActivityItem::Trace(trace)
                        if matches!(trace.kind.as_ref(), "thinking" | "message"))
                };
                let messages = items.iter().filter(message).count();
                let tools = count - messages;
                let tools = counted(&self.tool_calls_one, &self.tool_calls_other, tools);
                let messages = counted(&self.messages_one, &self.messages_other, messages);
                let summary = self.trace_summary.replace("{toolCalls}", &tools);
                summary.replace("{messages}", &messages)
            }
            Kind::Mixed => counted(
                &self.completed_steps_one,
                &self.completed_steps_other,
                count,
            ),
        }
    }
}

/// The kind that all items have, or [`Kind::Mixed`].
pub(super) fn kind_of(items: &[AgentActivityItem]) -> Option<Kind> {
    let first = items.first()?.kind();
    let same = items.iter().all(|item| item.kind() == first);
    Some(if same { first } else { Kind::Mixed })
}

#[cfg(test)]
mod tests {
    use super::{super::*, *};

    #[test]
    fn summaries_count() {
        let labels = AgentActivityLabels::default();
        let durations = [-3., 0.4, 2.5, 59.5, 90.2, f32::NAN];
        let durations = durations.map(|seconds| labels.summary(Kind::Text, &[], seconds));
        let expected = ["0s", "0s", "3s", "1m", "1m 30s", "0s"];
        assert_eq!(
            durations,
            expected.map(|time| format!("Thought for {time}"))
        );

        let trace = |id: &'static str, kind: &'static str| {
            AgentActivityItem::from(AgentActivityTrace::new(id, kind, "Label"))
        };
        let traces = [
            trace("1", "thinking"),
            trace("2", "message"),
            trace("3", "deploy"),
        ];
        let summary = labels.summary(Kind::Trace, &traces, 0.);
        assert_eq!(summary, "1 tool call, 2 messages");
        let step = AgentActivityItem::from(AgentActivityStep::new("4", "Step"));
        assert_eq!(kind_of(&traces), Some(Kind::Trace));
        assert_eq!(
            kind_of(&[traces[0].clone(), step.clone()]),
            Some(Kind::Mixed)
        );
        assert_eq!(kind_of(&[]), None);
        let summary = labels.summary(Kind::Mixed, &[step], 0.);
        assert_eq!(summary, "Completed 1 step");
    }
}

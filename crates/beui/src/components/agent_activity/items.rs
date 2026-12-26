use crate::{prelude::*, shared::agent::ResponseText};
use std::rc::Rc;

/// An icon that is drawn anew for every frame.
pub(super) type Draw = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

fn draw<E: IntoElement>(icon: impl Fn(&mut Window, &mut App) -> E + 'static) -> Draw {
    Rc::new(move |window, cx| icon(window, cx).into_any_element())
}

/// Something an agent did, or is doing.
#[derive(Clone)]
pub enum AgentActivityItem {
    /// A step of a plan, with a mark for how far it is.
    Step(AgentActivityStep),
    /// Reasoning in words.
    Text(AgentActivityText),
    /// A search, with the pages it found.
    Search(AgentActivitySearch),
    /// A call of a tool, with how many lines it changed.
    Tool(AgentActivityTool),
    /// A line of a trace: an icon, a label and a detail.
    Trace(AgentActivityTrace),
}

impl AgentActivityItem {
    pub(super) fn id(&self) -> &SharedString {
        match self {
            Self::Step(item) => &item.id,
            Self::Text(item) => &item.id,
            Self::Search(item) => &item.id,
            Self::Tool(item) => &item.id,
            Self::Trace(item) => &item.id,
        }
    }

    pub(super) fn kind(&self) -> AgentActivityKind {
        match self {
            Self::Step(_) => AgentActivityKind::Step,
            Self::Text(_) => AgentActivityKind::Text,
            Self::Search(_) => AgentActivityKind::Search,
            Self::Tool(_) => AgentActivityKind::Tool,
            Self::Trace(_) => AgentActivityKind::Trace,
        }
    }
}

/// What an [`AgentActivity`](super::AgentActivity) is made of, which decides what its header says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AgentActivityKind {
    /// Only steps. The header says "Thinking…", then how long that took.
    Step,
    /// Only text. The header says "Thinking…", then how long that took.
    Text,
    /// Only searches. The header says "Searching the web…", then "Searched the web".
    Search,
    /// Only tool calls. The header says "Running tools…", then how many ran.
    Tool,
    /// Only lines of a trace. The header says "Working through the run…", then counts them.
    Trace,
    /// More than one kind. The header says "Working through it…", then how many items there were.
    #[default]
    Mixed,
}

macro_rules! items {
    ($($variant:ident($item:ident)),*) => {$(
        impl From<$item> for AgentActivityItem {
            fn from(item: $item) -> Self {
                Self::$variant(item)
            }
        }
    )*};
}

items!(
    Step(AgentActivityStep),
    Text(AgentActivityText),
    Search(AgentActivitySearch),
    Tool(AgentActivityTool),
    Trace(AgentActivityTrace)
);

/// How far an [`AgentActivityStep`] is, which decides its mark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AgentStepStatus {
    /// An empty circle and a faded label.
    Pending,
    /// A dot that pulses.
    Active,
    /// A check mark.
    #[default]
    Complete,
}

/// A step of a plan, with a mark that shows how far it is.
#[derive(Clone, Debug)]
pub struct AgentActivityStep {
    pub(super) id: SharedString,
    pub(super) label: SharedString,
    pub(super) status: AgentStepStatus,
    pub(super) meta: Option<SharedString>,
}

impl AgentActivityStep {
    /// `id` must be unique in the activity, as for every item, and stay the same.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            status: AgentStepStatus::default(),
            meta: None,
        }
    }

    /// How far the step is, [`AgentStepStatus::Complete`] by default.
    pub fn status(mut self, status: AgentStepStatus) -> Self {
        self.status = status;
        self
    }

    /// A short detail at the end of the row.
    pub fn meta(mut self, meta: impl Into<SharedString>) -> Self {
        self.meta = Some(meta.into());
        self
    }
}

/// Reasoning in words. It may grow with every render.
#[derive(Clone, Debug)]
pub struct AgentActivityText {
    pub(super) id: SharedString,
    pub(super) content: ResponseText,
}

impl AgentActivityText {
    /// `content` is a string, or a [`ResponseText`] with links and code. `id` must be unique in the
    /// activity.
    pub fn new(id: impl Into<SharedString>, content: impl Into<ResponseText>) -> Self {
        Self {
            id: id.into(),
            content: content.into(),
        }
    }
}

/// A search and what it found.
#[derive(Clone)]
pub struct AgentActivitySearch {
    pub(super) id: SharedString,
    pub(super) query: SharedString,
    pub(super) results: Vec<AgentSearchResult>,
    pub(super) more: usize,
}

impl AgentActivitySearch {
    /// `query` shows beside a magnifying glass. `id` must be unique in the activity.
    pub fn new(id: impl Into<SharedString>, query: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            query: query.into(),
            results: Vec::new(),
            more: 0,
        }
    }

    /// Adds one page that it found, as [`results`](Self::results) does for several.
    pub fn result(self, result: AgentSearchResult) -> Self {
        self.results([result])
    }

    /// Adds pages that it found, as rows under the query. Their ids must be unique in the search.
    pub fn results(mut self, results: impl IntoIterator<Item = AgentSearchResult>) -> Self {
        self.results.extend(results);
        self
    }

    /// How many results there are besides those shown.
    pub fn more_count(mut self, count: usize) -> Self {
        self.more = count;
        self
    }
}

/// A page that a search found.
#[derive(Clone)]
pub struct AgentSearchResult {
    pub(super) id: SharedString,
    pub(super) title: SharedString,
    pub(super) domain: Option<SharedString>,
    pub(super) url: Option<SharedString>,
    pub(super) icon: Option<Draw>,
}

impl AgentSearchResult {
    /// `id` must be unique in the search.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            domain: None,
            url: None,
            icon: None,
        }
    }

    /// Shown muted after the title, such as "docs.rs". It isn't taken from the [`url`](Self::url).
    pub fn domain(mut self, domain: impl Into<SharedString>) -> Self {
        self.domain = Some(domain.into());
        self
    }

    /// Makes the row open this page.
    pub fn url(mut self, url: impl Into<SharedString>) -> Self {
        self.url = Some(url.into());
        self
    }

    /// Shows this, 14px wide, instead of a globe.
    pub fn icon<E: IntoElement>(
        mut self,
        icon: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.icon = Some(draw(icon));
        self
    }
}

/// A call of a tool.
#[derive(Clone, Debug)]
pub struct AgentActivityTool {
    pub(super) id: SharedString,
    pub(super) action: SharedString,
    pub(super) target: SharedString,
    pub(super) additions: Option<usize>,
    pub(super) deletions: Option<usize>,
}

impl AgentActivityTool {
    /// `action` is "read", "edit", "write", "run", which have icons of their own, or anything else.
    pub fn new(
        id: impl Into<SharedString>,
        action: impl Into<SharedString>,
        target: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            action: action.into(),
            target: target.into(),
            additions: None,
            deletions: None,
        }
    }

    /// How many lines it added.
    pub fn additions(mut self, count: usize) -> Self {
        self.additions = Some(count);
        self
    }

    /// How many lines it removed.
    pub fn deletions(mut self, count: usize) -> Self {
        self.deletions = Some(count);
        self
    }
}

/// A line of a trace.
#[derive(Clone)]
pub struct AgentActivityTrace {
    pub(super) id: SharedString,
    pub(super) kind: SharedString,
    pub(super) label: SharedString,
    pub(super) detail: Option<SharedString>,
    pub(super) icon: Option<Draw>,
}

impl AgentActivityTrace {
    /// `kind` picks the icon: "thinking", "message", "write", "run" and "read" have their own. The
    /// first two count as messages, the others as tool calls.
    pub fn new(
        id: impl Into<SharedString>,
        kind: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            kind: kind.into(),
            label: label.into(),
            detail: None,
            icon: None,
        }
    }

    /// Shown after the label in monospaced type, such as a path, and cut to the width that is left.
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Shows this, 16px wide, instead of the icon of its kind.
    pub fn icon<E: IntoElement>(
        mut self,
        icon: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.icon = Some(draw(icon));
        self
    }
}

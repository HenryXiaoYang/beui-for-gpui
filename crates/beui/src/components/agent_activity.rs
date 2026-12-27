//! What an agent is doing, or did.

mod items;
mod labels;
mod rows;
mod stream;
#[cfg(test)]
mod tests;

pub use crate::shared::agent::ResponseText;
pub use items::{
    AgentActivityItem, AgentActivityKind, AgentActivitySearch, AgentActivityStep,
    AgentActivityText, AgentActivityTool, AgentActivityTrace, AgentSearchResult, AgentStepStatus,
};
pub use labels::AgentActivityLabels;

use crate::{
    ambient::provide,
    interaction::focus_visible,
    loading_states::ThinkingShimmer,
    motion::SPRING_SWAP,
    prelude::*,
    shared::agent::{Disclosure, Openness, Toggle, scroller},
    text::LIVE,
};
use gpui::{Role, accesskit::Live};
use std::{cell::Cell, rc::Rc, time::Duration};
use stream::Stream;

/// Whether the agent is still working.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AgentActivityStatus {
    /// The activity is always open, and follows its newest rows.
    #[default]
    Working,
    /// The activity folds into a row that sums it up, and a press on that opens it again.
    Complete,
}

use AgentActivityStatus as Status;

type RenderStatus = Box<dyn FnOnce(SharedString, Duration, &mut Window, &mut App) -> AnyElement>;

/// Reasoning, searches, tool calls, a trace of a run, or a mix of them, in the order they happen.
///
/// While the agent works, the newest rows glide in at the bottom. Then the activity folds into a
/// row that sums it up and opens it again.
///
/// A run that is stopped is [`Complete`](AgentActivityStatus::Complete) too: say so with
/// [`summary`](Self::summary), and give its active step another status, or its mark goes on pulsing.
///
/// ```
/// # use beui::agent_activity::*;
/// AgentActivity::new("activity")
///     .item(AgentActivityStep::new("brief", "Reading the brief"))
///     .item(AgentActivityTool::new("edit", "edit", "plan.ts").additions(42))
///     .status(AgentActivityStatus::Complete);
/// ```
#[derive(IntoElement)]
pub struct AgentActivity {
    id: ElementId,
    items: Vec<AgentActivityItem>,
    kind: AgentActivityKind,
    status: AgentActivityStatus,
    duration: Duration,
    openness: Openness,
    collapse_on_complete: bool,
    active_label: Option<SharedString>,
    summary: Option<SharedString>,
    render_working: Option<RenderStatus>,
    render_completed: Option<RenderStatus>,
    max_height: f32,
    labels: AgentActivityLabels,
    style: StyleRefinement,
}

impl AgentActivity {
    /// Starts empty and [`Working`](AgentActivityStatus::Working). `id` must be unique among its
    /// siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            kind: AgentActivityKind::default(),
            status: AgentActivityStatus::default(),
            duration: Duration::ZERO,
            openness: Openness::default(),
            collapse_on_complete: true,
            active_label: None,
            summary: None,
            render_working: None,
            render_completed: None,
            max_height: 208.,
            labels: AgentActivityLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Adds a row at the end: a step, text, a search, a tool call or a line of a trace.
    pub fn item(mut self, item: impl Into<AgentActivityItem>) -> Self {
        self.items.push(item.into());
        self
    }

    /// Adds rows at the end. To mix kinds, turn each into an [`AgentActivityItem`] first.
    pub fn items<T: Into<AgentActivityItem>>(mut self, items: impl IntoIterator<Item = T>) -> Self {
        self.items.extend(items.into_iter().map(Into::into));
        self
    }

    /// What to expect, for the header while there are no items yet.
    pub fn content_type(mut self, kind: AgentActivityKind) -> Self {
        self.kind = kind;
        self
    }

    /// Whether the work goes on, [`AgentActivityStatus::Working`] by default.
    pub fn status(mut self, status: AgentActivityStatus) -> Self {
        self.status = status;
        self
    }

    /// How long it took, for the summary of steps and text.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    /// Whether it is open once the work is complete, for controlled use.
    pub fn open(mut self, open: bool) -> Self {
        self.openness.open = Some(open);
        self
    }

    /// Whether it is open at first, if the work is complete then.
    pub fn default_open(mut self, open: bool) -> Self {
        self.openness.default_open = open;
        self
    }

    /// Called when it opens or folds, or asks to when controlled.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.openness.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Whether it folds when the work completes. It does by default.
    pub fn collapse_on_complete(mut self, collapse: bool) -> Self {
        self.collapse_on_complete = collapse;
        self
    }

    /// What the header says during the work, instead of a phrase that fits the items.
    pub fn active_label(mut self, label: impl Into<SharedString>) -> Self {
        self.active_label = Some(label.into());
        self
    }

    /// What the header says afterwards, instead of counting the items.
    pub fn summary(mut self, summary: impl Into<SharedString>) -> Self {
        self.summary = Some(summary.into());
        self
    }

    /// Draws the header during the work from its label and the [`duration`](Self::duration).
    pub fn render_working_status<E: IntoElement>(
        mut self,
        render: impl FnOnce(SharedString, Duration, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.render_working = Some(Box::new(|label, duration, window, cx| {
            render(label, duration, window, cx).into_any_element()
        }));
        self
    }

    /// Draws the header afterwards, before its chevron, from the summary and the
    /// [`duration`](Self::duration).
    pub fn render_completed_status<E: IntoElement>(
        mut self,
        render: impl FnOnce(SharedString, Duration, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.render_completed = Some(Box::new(|summary, duration, window, cx| {
            render(summary, duration, window, cx).into_any_element()
        }));
        self
    }

    /// How tall the rows get before they glide or scroll, in pixels. 208 by default.
    pub fn max_height(mut self, height: impl Into<Pixels>) -> Self {
        self.max_height = f32::from(height.into()).max(0.);
        self
    }

    /// Replaces the words of the headers and rows, which are in English.
    pub fn labels(mut self, labels: AgentActivityLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl Styled for AgentActivity {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for AgentActivity {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let collapse = self.collapse_on_complete;
            let toggle = std::mem::take(&mut self.openness).follow(
                &self.status,
                self.status,
                |_, now| (*now == Status::Complete).then_some(!collapse),
                window,
                cx,
            );
            let working = self.status == Status::Working;
            let expanded = working || toggle.open;
            let kind = labels::kind_of(&self.items).unwrap_or(self.kind);
            let label = if working {
                let label = self.active_label.clone();
                label.unwrap_or_else(|| self.labels.active(kind))
            } else {
                self.summary.clone().unwrap_or_else(|| {
                    let summary =
                        self.labels
                            .summary(kind, &self.items, self.duration.as_secs_f32());
                    summary.into()
                })
            };
            let header = if working {
                self.working_header(label.clone(), window, cx)
                    .into_any_element()
            } else {
                self.completed_header(label.clone(), kind, &toggle, window, cx)
                    .into_any_element()
            };
            // Folded rows are not drawn, and don't come in again when they are unfolded.
            let entering = window.use_keyed_state("entering", cx, |_, _| expanded);
            let entering = entering.update(cx, |entering, _| {
                *entering &= expanded;
                *entering
            });
            let content = self.content(working, !entering, window, cx);
            let mut root = div().id(id).w_full().type_sm();
            root.style().refine(&self.style);
            root.child(header).child(
                Disclosure::new("content", expanded)
                    .region(label)
                    .child(content),
            )
        })
    }
}

impl AgentActivity {
    fn working_header(
        &mut self,
        label: SharedString,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let content = match self.render_working.take() {
            Some(render) => render(label, self.duration, window, cx),
            None => ThinkingShimmer::new("shimmer")
                .text(label)
                .into_any_element(),
        };
        let row = div()
            .flex()
            .h_7()
            .items_center()
            .text_color(cx.theme().muted_foreground)
            .child(content);
        provide(&LIVE, |_| Some(Live::Polite), row)
    }

    fn completed_header(
        &mut self,
        summary: SharedString,
        kind: AgentActivityKind,
        toggle: &Toggle,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let content = match self.render_completed.take() {
            Some(render) => render(summary.clone(), self.duration, window, cx),
            None => {
                let words = text(summary.clone()).truncate();
                let timed = matches!(kind, AgentActivityKind::Step | AgentActivityKind::Text);
                let words = if timed && self.summary.is_none() {
                    words.tabular()
                } else {
                    words
                };
                words.into_any_element()
            }
        };
        let pointer = pointer("trigger-pointer", window, cx);
        let (color, chevron) = if pointer.hovered {
            (theme.foreground, theme.foreground)
        } else {
            (theme.muted_foreground, alpha(theme.muted_foreground, 0.7))
        };
        let color = animated("color", color, Transition::CSS, window, cx);
        let turn = if motion::reduced_motion(cx) {
            Transition::NONE
        } else {
            SPRING_SWAP
        };
        let turned = if toggle.open { 180. } else { 0. };
        // It also turns as it appears, because beUI gives it no first angle.
        let turned = animated_from("chevron", 0., turned, turn, window, cx);
        let focus = window.use_keyed_state("trigger-focus", cx, |_, cx| {
            cx.focus_handle().tab_stop(true)
        });
        let focus = focus.read(cx).clone();
        let ringed = focus_visible("trigger-ring", &focus, window, cx);
        let toggle = toggle.clone();
        let trigger = pointer
            .track(div().id("trigger"))
            .track_focus(&focus)
            .role(Role::Button)
            .aria_label(summary)
            .aria_expanded(toggle.open)
            .relative()
            .flex()
            .h_7()
            .min_w_0()
            .items_center()
            .gap_1p5()
            .rounded_full()
            .medium()
            .text_color(color)
            .cursor_pointer()
            .on_click(move |_, window, cx| toggle.toggle(window, cx))
            .when(ringed, |this| {
                let rings = [ring(2., theme.background), ring(4., theme.ring)];
                this.child(box_shadow(px(14.), rings))
            })
            .child(div().min_w_0().child(content))
            .child(
                lucide::CHEVRON_DOWN
                    .size_3p5()
                    .rotate(turned)
                    .text_color(chevron),
            );
        div().flex().child(trigger)
    }

    fn content(
        &mut self,
        working: bool,
        still: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let items = self.items.drain(..);
        let items = items.map(|item| (item.id().clone(), item));
        let labels = self.labels.clone();
        let rows = rows::stack(
            "rows",
            items,
            still,
            true,
            window,
            cx,
            rows::says,
            |item, still, window, cx| rows::row(item, &labels, still, window, cx),
        );
        let capped = window.use_keyed_state("capped", cx, |_, _| Rc::<Cell<bool>>::default());
        let capped = capped.read(cx).clone();
        let stream = Stream {
            rows: rows
                .id("list")
                .role(Role::List)
                .aria(move |node| {
                    if working {
                        node.set_busy();
                    }
                })
                .py_2()
                .into_any_element(),
            working,
            max_height: self.max_height,
            capped: capped.clone(),
        };
        let area = div().id("viewport").pr_1().child(stream);
        let viewport = scroller(false, window, cx).wrap(area, self.max_height);
        effect(viewport).mask(stream::fade(capped, !working))
    }
}

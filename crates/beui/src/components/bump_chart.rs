//! Bump Chart.

mod legend;
mod model;
mod plot;
mod point;
#[cfg(test)]
mod tests;

pub use legend::BumpChartLegend;
pub use model::BumpChartSeries;
pub use plot::BumpChartPlot;

use crate::{
    prelude::*,
    shared::xy::{Inspection, OnActiveChange, context, fill, provide, use_inspection},
};
use gpui::{Entity, KeyDownEvent, Role};
use model::{Period, Rankings};
use std::rc::Rc;

/// The chart's texts, for translation. Names in braces are filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct BumpChartLabels {
    /// Names the chart when it has no [`aria_label`](BumpChart::aria_label). "Rankings over time"
    /// by default.
    pub label: SharedString,
    /// Shown in place of the plot while there are no periods or no ranks, "No rankings yet" by
    /// default.
    pub empty: SharedString,
    /// Name of the scrollable plot for screen readers, "{label} plot, scroll horizontally for more
    /// periods" by default.
    pub plot: SharedString,
    /// Read by screen readers after the chart's name, to explain how to read the lines. The default
    /// says that the best rank is at the top and that the legend highlights and pins.
    pub description: SharedString,
    /// Name of the table of ranks that only screen readers find, "{label}: exact ranks" by default.
    pub caption: SharedString,
    /// Heading of the names in the screen readers' table, "Series" by default.
    pub series: SharedString,
    /// Read in the screen readers' table for a period without a rank, "No data" by default.
    pub no_data: SharedString,
    /// Name of a legend entry for screen readers, "Highlight {name}" by default. The change follows
    /// it.
    pub highlight: SharedString,
    /// Read after a legend entry's name when its first or last period has no rank, "Change
    /// unavailable" by default.
    pub change_unavailable: SharedString,
    /// Read after a legend entry's name when the first and last rank are the same, "Unchanged" by
    /// default.
    pub unchanged: SharedString,
    /// In a dot's tooltip when the period before has no rank or there is none, "No previous rank"
    /// by default.
    pub no_previous: SharedString,
    /// In a dot's tooltip when the rank is that of the period before, "No change" by default.
    pub no_change: SharedString,
    /// A rise by one, in a dot's tooltip and for screen readers in the legend, "Up 1 place" by
    /// default.
    pub up_one: SharedString,
    /// A rise by more than one, in the same places, "Up {count} places" by default.
    pub up: SharedString,
    /// A fall by one, in a dot's tooltip and for screen readers in the legend, "Down 1 place" by
    /// default.
    pub down_one: SharedString,
    /// A fall by more than one, in the same places, "Down {count} places" by default.
    pub down: SharedString,
    /// Last line of a dot's tooltip, "Previously #{rank} in {period}" by default. Left out when the
    /// period before has no rank.
    pub previously: SharedString,
    /// Name of a dot for screen readers, "{name}, {period}: rank {rank}" by default.
    pub point: SharedString,
}

impl Default for BumpChartLabels {
    fn default() -> Self {
        Self {
            label: "Rankings over time".into(),
            empty: "No rankings yet".into(),
            plot: "{label} plot, scroll horizontally for more periods".into(),
            description: "Ranks run from best at the top to lowest at the bottom. Use the legend \
                          to highlight or pin a series. Exact values follow in a table."
                .into(),
            caption: "{label}: exact ranks".into(),
            series: "Series".into(),
            no_data: "No data".into(),
            highlight: "Highlight {name}".into(),
            change_unavailable: "Change unavailable".into(),
            unchanged: "Unchanged".into(),
            no_previous: "No previous rank".into(),
            no_change: "No change".into(),
            up_one: "Up 1 place".into(),
            up: "Up {count} places".into(),
            down_one: "Down 1 place".into(),
            down: "Down {count} places".into(),
            previously: "Previously #{rank} in {period}".into(),
            point: "{name}, {period}: rank {rank}".into(),
        }
    }
}

/// Ranks over time as lines that cross when one passes another. Pointing at a line, a dot or the
/// legend brings one out, and clicking pins it until it is clicked again or Escape is pressed.
///
/// It has a [`BumpChartPlot`] and a [`BumpChartLegend`], unless it is given children.
///
/// ```
/// # use beui::{bump_chart::{BumpChart, BumpChartSeries}, prelude::*};
/// let series = [
///     BumpChartSeries::new("studio", "Studio", [2, 1, 1]),
///     BumpChartSeries::new("canvas", "Canvas", [1, 2, 2]),
/// ];
/// BumpChart::new("ranks", series, ["Apr", "May", "Jun"]).aria_label("Product rankings");
/// ```
#[derive(IntoElement)]
pub struct BumpChart {
    id: ElementId,
    series: Vec<BumpChartSeries>,
    periods: Rc<[SharedString]>,
    active: Option<Option<SharedString>>,
    default_active: Option<SharedString>,
    on_active_change: Option<OnActiveChange>,
    label: Option<SharedString>,
    labels: BumpChartLabels,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl BumpChart {
    /// The ranks of `series` go with `periods` by their order.
    pub fn new<P: Into<SharedString>>(
        id: impl Into<ElementId>,
        series: impl IntoIterator<Item = BumpChartSeries>,
        periods: impl IntoIterator<Item = P>,
    ) -> Self {
        Self {
            id: id.into(),
            series: series.into_iter().collect(),
            periods: periods.into_iter().map(Into::into).collect(),
            active: None,
            default_active: None,
            on_active_change: None,
            label: None,
            labels: BumpChartLabels::default(),
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Makes the pinned series controlled.
    pub fn active(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.active = Some(id.map(Into::into));
        self
    }

    /// The series that is pinned at first.
    pub fn default_active(mut self, id: impl Into<SharedString>) -> Self {
        self.default_active = Some(id.into());
        self
    }

    /// Called with the id of the series that is now pinned.
    pub fn on_active_change(
        mut self,
        handler: impl Fn(Option<&SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_active_change = Some(Rc::new(handler));
        self
    }

    /// Names the chart for assistive technology.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Replaces every text of the chart, for translation. For its name alone,
    /// [`aria_label`](Self::aria_label) is enough and wins over the one in here.
    pub fn labels(mut self, labels: BumpChartLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl ParentElement for BumpChart {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Styles the whole chart.
impl Styled for BumpChart {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The series the pointer is on, and the one with the keyboard's focus.
#[derive(Default)]
struct State {
    hovered: Option<SharedString>,
    /// The one whose tooltip the pointer is on.
    read: Option<SharedString>,
    /// The series, and the period of its dot unless it is the legend that has the focus.
    focused: Option<(SharedString, Option<Period>)>,
}

/// What the parts read.
struct Model {
    data: Rankings,
    label: SharedString,
    labels: BumpChartLabels,
    /// The pinned series.
    pinned: Inspection,
    /// The one that the others step back for.
    highlighted: Option<SharedString>,
    state: Entity<State>,
}

impl Model {
    fn of_part() -> Rc<Self> {
        context().expect("the parts of a bump chart go inside a BumpChart")
    }

    fn is_pinned(&self, id: &SharedString) -> bool {
        let pinned = (self.pinned.active_index).and_then(|index| self.data.rows.get(index));
        pinned.is_some_and(|row| row.id == *id)
    }

    fn is_highlighted(&self, id: &SharedString) -> bool {
        self.highlighted.as_ref() == Some(id)
    }

    fn is_dimmed(&self, id: &SharedString) -> bool {
        self.highlighted.as_ref().is_some_and(|other| other != id)
    }

    fn toggle(&self, id: &SharedString, window: &mut Window, cx: &mut App) {
        let next = (!self.is_pinned(id)).then(|| id.clone());
        self.pinned.set_active(next, window, cx);
    }

    /// Sets what `field` is of the state. GPUI may tell of what the pointer or the focus came to
    /// before what it left, and what it came to counts.
    fn set<T: PartialEq + 'static>(
        &self,
        field: fn(&mut State) -> &mut Option<T>,
        to: Option<T>,
        cx: &mut App,
    ) {
        let (state, came) = (self.state.clone(), to.is_some());
        let set = move |cx: &mut App| {
            state.update(cx, |state, cx| {
                let field = field(state);
                if *field != to {
                    *field = to;
                    cx.notify();
                }
            });
        };
        if came { cx.defer(set) } else { set(cx) }
    }

    fn hover(&self, id: Option<SharedString>, cx: &mut App) {
        self.set(|state| &mut state.hovered, id, cx);
    }

    /// Whether the pointer is on the tooltip of a dot of this series, which still counts as on it.
    fn read(&self, id: &SharedString, over: bool, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            if over {
                state.read = Some(id.clone());
            } else if state.read.as_ref() == Some(id) {
                state.read = None;
            }
            cx.notify();
        });
    }

    fn focus(&self, to: Option<(SharedString, Option<Period>)>, cx: &mut App) {
        self.set(|state| &mut state.focused, to, cx);
    }

    fn on_key(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
        if event.keystroke.key == "escape" {
            self.release(window, cx);
        }
    }

    /// Highlights nothing, not even what is pinned.
    fn release(&self, window: &mut Window, cx: &mut App) {
        self.pinned.set_active(None, window, cx);
        self.focus(None, cx);
        self.hover(None, cx);
    }

    /// How many places a series went up or down, in words.
    fn change(&self, gain: i64) -> SharedString {
        let count = gain.unsigned_abs();
        let labels = &self.labels;
        let (one, many) = if gain > 0 {
            (&labels.up_one, &labels.up)
        } else {
            (&labels.down_one, &labels.down)
        };
        match count {
            1 => one.clone(),
            _ => fill(many, &[("count", &count.to_string())]),
        }
    }
}

impl RenderOnce for BumpChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let data = Rankings::new(self.series, self.periods);
        let ids: Vec<SharedString> = data.rows.iter().map(|row| row.id.clone()).collect();
        let (pinned, state) = window.with_id(id.clone(), |window| {
            let pinned = use_inspection(
                &ids,
                self.active,
                self.default_active,
                self.on_active_change,
                window,
                cx,
            );
            let state = window.use_keyed_state("state", cx, |_, _| State::default());
            (pinned, state)
        });
        // What has left the data is forgotten, so that it doesn't come back highlighted.
        let highlighted = state.update(cx, |state, _| {
            state.hovered = state.hovered.take().filter(|id| ids.contains(id));
            state.read = state.read.take().filter(|id| ids.contains(id));
            let dot = |id: &SharedString, period: &Period| {
                let period = data.keys.iter().position(|key| key == period);
                let row = data.rows.iter().find(|row| row.id == *id);
                period.zip(row).and_then(|(period, row)| row.ranks[period])
            };
            state.focused = state.focused.take().filter(|(id, period)| match period {
                Some(period) => dot(id, period).is_some(),
                None => ids.contains(id),
            });
            (state.hovered.clone())
                .or_else(|| state.read.clone())
                .or_else(|| Some(state.focused.as_ref()?.0.clone()))
                .or_else(|| pinned.active_index.map(|index| ids[index].clone()))
        });
        let label = self.label.unwrap_or_else(|| self.labels.label.clone());
        let model = Rc::new(Model {
            data,
            label: label.clone(),
            labels: self.labels,
            pinned,
            highlighted,
            state,
        });
        let children = if self.children.is_empty() {
            vec![
                BumpChartPlot::new().into_any_element(),
                BumpChartLegend::new().into_any_element(),
            ]
        } else {
            self.children
        };
        let mut root = div()
            .id(id)
            .role(Role::Region)
            .aria_label(label)
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_5()
            .children(children);
        root.style().refine(&self.style);
        provide(model, root)
    }
}

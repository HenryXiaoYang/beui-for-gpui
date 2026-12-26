//! Composition Chart.

mod legend;
mod model;
mod plot;
#[cfg(test)]
mod tests;
mod tooltip;

pub use legend::CompositionChartLegend;
pub use model::CompositionSeries;
pub use plot::CompositionChartPlot;

use crate::{
    format::NumberFormat,
    prelude::*,
    shared::xy::{Format, context, provide},
};
use gpui::{Entity, Role};
use model::{Column, Composition};
use std::rc::Rc;

/// How the shares are drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CompositionChartView {
    /// A stack for each period.
    #[default]
    Bar,
    /// One band for each part.
    Area,
}

/// The chart's texts, for translation. Names in braces are filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct CompositionChartLabels {
    /// Names the chart unless it has an [`aria_label`](CompositionChart::aria_label). "Composition
    /// over time" by default.
    pub label: SharedString,
    /// Shown in place of the plot while there are no periods or no series, "No composition data" by
    /// default.
    pub empty: SharedString,
    /// Shown above the plot after the name of a period that is a gap, "No data" by default.
    pub no_data: SharedString,
    /// Name of the plot for screen readers, which use it like a slider, "Inspect period" by
    /// default.
    pub inspect: SharedString,
    /// Name of a legend entry for screen readers, "Highlight {name}" by default.
    pub highlight: SharedString,
    /// Read by screen readers after a legend entry's name while the inspected period is a gap,
    /// "Missing value" by default.
    pub missing_value: SharedString,
    /// The tooltip of a period that is a gap, "No complete data for this period." by default.
    /// Screen readers read it as the plot's value.
    pub incomplete: SharedString,
}

impl Default for CompositionChartLabels {
    fn default() -> Self {
        Self {
            label: "Composition over time".into(),
            empty: "No composition data".into(),
            no_data: "No data".into(),
            inspect: "Inspect period".into(),
            highlight: "Highlight {name}".into(),
            missing_value: "Missing value".into(),
            incomplete: "No complete data for this period.".into(),
        }
    }
}

type OnPeriodChange = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// How the parts of a whole change over time, always stacked to 100%.
///
/// A period where a value is missing or invalid, or all are zero, shows as a gap. Without children
/// it is a [`CompositionChartPlot`] and a [`CompositionChartLegend`]; give it these parts as
/// children to arrange them otherwise. Tab reaches the plot, whose periods the arrow keys walk
/// through, and then each part in the legend.
///
/// ```
/// # use beui::{composition_chart::{CompositionChart, CompositionSeries}, prelude::*};
/// CompositionChart::new(
///     "channels",
///     [
///         CompositionSeries::new("direct", "Direct", rgb(0x38bdf8), [24., 31.]),
///         CompositionSeries::new("email", "Email", rgb(0xf472b6), [5., 8.]),
///     ],
///     ["Aug 1", "Aug 2"],
/// )
/// .aria_label("Acquisition channels");
/// ```
#[derive(IntoElement)]
pub struct CompositionChart {
    id: ElementId,
    series: Vec<CompositionSeries>,
    periods: Vec<SharedString>,
    view: CompositionChartView,
    period: Option<SharedString>,
    default_period: Option<SharedString>,
    on_period_change: Option<OnPeriodChange>,
    format_value: Format,
    label: Option<SharedString>,
    labels: CompositionChartLabels,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl CompositionChart {
    /// `series` from the bottom up, and the names of the `periods` in their order. Of those with
    /// the same id or name only the first one shows.
    pub fn new<P: Into<SharedString>>(
        id: impl Into<ElementId>,
        series: impl IntoIterator<Item = CompositionSeries>,
        periods: impl IntoIterator<Item = P>,
    ) -> Self {
        Self {
            id: id.into(),
            series: series.into_iter().collect(),
            periods: periods.into_iter().map(Into::into).collect(),
            view: CompositionChartView::default(),
            period: None,
            default_period: None,
            on_period_change: None,
            format_value: Rc::new(|value| NumberFormat::new().max_decimals(2).format(value).into()),
            label: None,
            labels: CompositionChartLabels::default(),
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Whether the shares are stacked bars or bands, [`CompositionChartView::Bar`] by default.
    pub fn view(mut self, view: CompositionChartView) -> Self {
        self.view = view;
        self
    }

    /// Makes the inspected period controlled.
    pub fn period(mut self, period: impl Into<SharedString>) -> Self {
        self.period = Some(period.into());
        self
    }

    /// The period that is inspected at first, the last one unless this is set.
    pub fn default_period(mut self, period: impl Into<SharedString>) -> Self {
        self.default_period = Some(period.into());
        self
    }

    /// Called with the period that is now inspected.
    pub fn on_period_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_period_change = Some(Rc::new(handler));
        self
    }

    /// Writes the values in the tooltip.
    pub fn format_value<S: Into<SharedString>>(
        mut self,
        format: impl Fn(f64) -> S + 'static,
    ) -> Self {
        self.format_value = Rc::new(move |value| format(value).into());
        self
    }

    /// Names the chart for assistive technology.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Replaces every text of the chart, for translation. For its name alone,
    /// [`aria_label`](Self::aria_label) is enough and wins over the one in here.
    pub fn labels(mut self, labels: CompositionChartLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl ParentElement for CompositionChart {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Styles the whole chart.
impl Styled for CompositionChart {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

struct State {
    /// The inspected period, or the one last asked for since the app set it.
    period: Option<SharedString>,
    /// Parts of the legend: clicked, under the pointer, and with the keyboard's focus.
    pinned: Option<SharedString>,
    hovered: Option<SharedString>,
    focused: Option<SharedString>,
    /// The plot was pressed and has the pointer to itself, wherever that is, until it is released.
    dragging: bool,
}

/// What the parts read.
struct Model {
    data: Composition,
    /// The inspected column.
    index: usize,
    view: CompositionChartView,
    on_period_change: Option<OnPeriodChange>,
    format_value: Format,
    labels: CompositionChartLabels,
    pinned: Option<SharedString>,
    /// The part that stands out.
    highlight: Option<SharedString>,
    state: Entity<State>,
}

impl Model {
    fn of_part() -> Rc<Self> {
        context().expect("the parts of a composition chart go inside a CompositionChart")
    }

    fn column(&self) -> Option<&Column> {
        self.data.columns.get(self.index)
    }

    fn select(&self, index: usize, window: &mut Window, cx: &mut App) {
        let Some(column) = self.data.columns.get(index) else {
            return;
        };
        let known = self.column().map(|column| &column.id);
        // More than one event may come before the next draw.
        let changed = self.state.update(cx, |state, cx| {
            let changed = state.period.as_ref().or(known) != Some(&column.id);
            if changed {
                state.period = Some(column.id.clone());
                cx.notify();
            }
            changed
        });
        if changed && let Some(on_period_change) = &self.on_period_change {
            on_period_change(&column.id, window, cx);
        }
    }

    /// Whether a part has to step back for the highlighted one.
    fn dimmed(&self, id: &SharedString) -> bool {
        self.highlight.as_ref().is_some_and(|other| other != id)
    }
}

impl RenderOnce for CompositionChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let data = Composition::new(self.series, self.periods);
        let id = self.id.clone();
        let state = window.with_id(id.clone(), |window| {
            window.use_keyed_state("state", cx, |_, _| State {
                period: self.default_period,
                pinned: None,
                hovered: None,
                focused: None,
                dragging: false,
            })
        });
        // What has left the data is forgotten, so that it doesn't come back selected.
        let (period, pinned, highlight) = state.update(cx, |state, _| {
            let known = |id: &SharedString| data.series.iter().any(|series| series.id == *id);
            state.period =
                (self.period.or(state.period.take())).filter(|id| data.position(id).is_some());
            state.pinned = state.pinned.take().filter(known);
            state.hovered = state.hovered.take().filter(known);
            state.focused = state.focused.take().filter(known);
            (
                state.period.clone(),
                state.pinned.clone(),
                (state.hovered.as_ref().filter(|_| !state.dragging))
                    .or(state.focused.as_ref())
                    .or(state.pinned.as_ref())
                    .cloned(),
            )
        });
        let index = period
            .and_then(|id| data.position(&id))
            .unwrap_or(data.columns.len().saturating_sub(1));
        let label = self.label.unwrap_or_else(|| self.labels.label.clone());
        let model = Rc::new(Model {
            data,
            index,
            view: self.view,
            on_period_change: self.on_period_change,
            format_value: self.format_value,
            labels: self.labels,
            pinned,
            highlight,
            state,
        });
        let children = if self.children.is_empty() {
            vec![
                CompositionChartPlot::new().into_any_element(),
                CompositionChartLegend::new().into_any_element(),
            ]
        } else {
            self.children
        };
        let mut root = div()
            .id(id)
            .role(Role::Region)
            .aria_label(label)
            .w_full()
            .flex()
            .flex_col()
            .gap_4()
            .children(children);
        root.style().refine(&self.style);
        provide(model, root)
    }
}

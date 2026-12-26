//! Funnel Chart.

mod model;
mod plot;
#[cfg(test)]
mod tests;

pub use model::FunnelStage;
pub use plot::FunnelChartPlot;

use crate::{
    format::{NumberFormat, to_fixed},
    prelude::*,
    shared::xy::{Format, context, fill, provide},
};
use gpui::Role;
use model::Funnel;
use std::rc::Rc;

/// Which way a funnel narrows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FunnelChartDirection {
    /// From top to bottom.
    #[default]
    Vertical,
    /// From left to right.
    Horizontal,
}

/// The chart's texts, for translation. Names in braces are filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct FunnelChartLabels {
    /// Names the chart for screen readers unless it has an [`aria_label`](FunnelChart::aria_label),
    /// "Conversion funnel" by default.
    pub label: SharedString,
    /// Follows counts unless the chart has a [`unit`](FunnelChart::unit), "people" by default.
    pub unit: SharedString,
    /// Shown in place of the plot when there are no stages, "No funnel data" by default.
    pub empty: SharedString,
    /// Name of the list of stages for screen readers, "Funnel stages" by default.
    pub stages: SharedString,
    /// In the tooltip of every stage but the first, "{percent} from previous stage" by default.
    pub from_previous: SharedString,
    /// In the tooltip of a stage with more than the one before it, "{value} gained" by default.
    pub gained: SharedString,
    /// In the tooltip of a stage with less than the one before it or as much, "{value} dropped" by
    /// default.
    pub dropped: SharedString,
    /// Last line of a stage's tooltip, "{percent} of starting total" by default.
    pub of_start: SharedString,
    /// Read out by screen readers for a stage, "{stage}: {value} {unit}, {percent} of starting
    /// total" by default.
    pub stage: SharedString,
    /// First and last count, at the left of the summary. "{first} → {last} {unit}" by default.
    pub range: SharedString,
    /// Before the conversion from first to last stage, at the right of the summary. "Overall
    /// conversion" by default.
    pub overall: SharedString,
}

impl Default for FunnelChartLabels {
    fn default() -> Self {
        Self {
            label: "Conversion funnel".into(),
            unit: "people".into(),
            empty: "No funnel data".into(),
            stages: "Funnel stages".into(),
            from_previous: "{percent} from previous stage".into(),
            gained: "{value} gained".into(),
            dropped: "{value} dropped".into(),
            of_start: "{percent} of starting total".into(),
            stage: "{stage}: {value} {unit}, {percent} of starting total".into(),
            range: "{first} → {last} {unit}".into(),
            overall: "Overall conversion".into(),
        }
    }
}

/// How many are left at each stage, as a shape that narrows.
///
/// Without children it is a [`FunnelChartPlot`] and a [`FunnelChartSummary`]; give it these parts
/// as children to arrange them otherwise. Pointing at a stage, or reaching it with Tab, says how it
/// compares to the one before and to the first.
///
/// ```
/// # use beui::{funnel_chart::{FunnelChart, FunnelStage}, prelude::*};
/// FunnelChart::new(
///     "signups",
///     [
///         FunnelStage::new("visit", "Visitors", 24_000.),
///         FunnelStage::new("signup", "Signed up", 15_600.),
///     ],
/// )
/// .unit("users");
/// ```
#[derive(IntoElement)]
pub struct FunnelChart {
    id: ElementId,
    stages: Vec<FunnelStage>,
    direction: FunnelChartDirection,
    unit: Option<SharedString>,
    label: Option<SharedString>,
    format_value: Format,
    labels: FunnelChartLabels,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl FunnelChart {
    /// `stages` in their order. Those with a negative or infinite count, or an id that came
    /// before, are left out.
    pub fn new(id: impl Into<ElementId>, stages: impl IntoIterator<Item = FunnelStage>) -> Self {
        Self {
            id: id.into(),
            stages: stages.into_iter().collect(),
            direction: FunnelChartDirection::default(),
            unit: None,
            label: None,
            format_value: Rc::new(|value| NumberFormat::new().max_decimals(2).format(value).into()),
            labels: FunnelChartLabels::default(),
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Which way it narrows, from top to bottom by default.
    pub fn direction(mut self, direction: FunnelChartDirection) -> Self {
        self.direction = direction;
        self
    }

    /// The noun after a count, "people" by default.
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// Names the chart for screen readers, in place of the one in [`labels`](Self::labels).
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Writes counts in the plot, its tooltips and the summary. With commas and up to two decimals
    /// by default.
    pub fn format_value<S: Into<SharedString>>(
        mut self,
        format: impl Fn(f64) -> S + 'static,
    ) -> Self {
        self.format_value = Rc::new(move |value| format(value).into());
        self
    }

    /// Replaces the chart's own texts, which are in English by default.
    pub fn labels(mut self, labels: FunnelChartLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl ParentElement for FunnelChart {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Styles the whole chart.
impl Styled for FunnelChart {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What the parts read.
struct Model {
    data: Funnel,
    direction: FunnelChartDirection,
    unit: SharedString,
    format_value: Format,
    labels: FunnelChartLabels,
}

impl Model {
    fn of_part() -> Rc<Self> {
        context().expect("the parts of a funnel chart go inside a FunnelChart")
    }
}

fn percent(value: Option<f64>) -> String {
    match value {
        Some(value) => format!("{}%", to_fixed(value, 1)),
        None => "–".into(),
    }
}

impl RenderOnce for FunnelChart {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let label = self.label.unwrap_or_else(|| self.labels.label.clone());
        let model = Rc::new(Model {
            data: Funnel::new(self.stages),
            direction: self.direction,
            unit: self.unit.unwrap_or_else(|| self.labels.unit.clone()),
            format_value: self.format_value,
            labels: self.labels,
        });
        let children = if self.children.is_empty() {
            vec![
                FunnelChartPlot::new().into_any_element(),
                FunnelChartSummary::new().into_any_element(),
            ]
        } else {
            self.children
        };
        let mut root = div()
            .id(self.id)
            .role(Role::Region)
            .aria_label(label)
            .w_full()
            .flex()
            .flex_col()
            .gap_6()
            .children(children);
        root.style().refine(&self.style);
        provide(model, root)
    }
}

/// The first and the last count of a funnel, and the conversion between them. Goes inside a
/// [`FunnelChart`].
#[derive(IntoElement)]
pub struct FunnelChartSummary {
    style: StyleRefinement,
}

impl FunnelChartSummary {
    /// A line across the chart, or nothing when there are no stages. Panics when it is drawn
    /// outside a [`FunnelChart`].
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for FunnelChartSummary {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for FunnelChartSummary {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let model = Model::of_part();
        let mut root = div();
        let (Some(first), Some(last)) = (model.data.rows.first(), model.data.rows.last()) else {
            return root;
        };
        let [from, to] = [first, last].map(|row| (model.format_value)(row.stage.value));
        let values = [("first", &*from), ("last", &*to), ("unit", &*model.unit)];
        root = root
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap_3()
            .border_t_1()
            .border_color(theme.border)
            .pt_4()
            .type_xs()
            .child(
                div()
                    .text_color(theme.muted_foreground)
                    .child(text(fill(&model.labels.range, &values))),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_color(theme.muted_foreground)
                            .child(text(model.labels.overall.clone())),
                    )
                    .child(
                        div()
                            .mono()
                            .medium()
                            .child(text(percent(last.conversion)).tabular()),
                    ),
            );
        root.style().refine(&self.style);
        root
    }
}

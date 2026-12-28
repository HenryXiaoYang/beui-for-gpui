//! Line Chart.

mod plot;
#[cfg(test)]
mod tests;
mod tooltip;

pub use crate::shared::xy::{
    XYChartLabels, XYCurve as LineChartCurve, XYSeries as LineChartSeries,
    XYTooltipRow as LineChartTooltipRow,
};
pub use plot::LineChartPlot;
pub use tooltip::{LineChartTooltip, LineChartTooltipData, LineChartTooltipSide};

use crate::{
    format::NumberFormat,
    prelude::*,
    shared::xy::{
        DomainOptions, Format, Inspection, OnActiveChange, Series, SeriesInput, XYDomain, context,
        data_table, fill, legend, nice_domain, provide, use_inspection, use_series,
    },
};
use gpui::{Bounds, Role};
use std::{cell::Cell, rc::Rc};

/// Whether a line chart fills the space below its lines.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LineChartVariant {
    /// Only the lines. The value axis needn't include zero.
    #[default]
    Line,
    /// Fills from each line down to zero, with a color that fades out. The value axis includes
    /// zero.
    Area,
}

/// The chart's texts, for translation. Names in braces are filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct LineChartLabels {
    /// Names the chart for screen readers when it has no [`aria_label`](LineChart::aria_label),
    /// "Line chart" by default.
    pub label: SharedString,
    /// Shown over the placeholder while the chart loads, "Loading data" by default. Nothing shows
    /// when it is empty.
    pub loading: SharedString,
    /// Read out by screen readers while the chart loads if `loading` is empty, "Loading" by
    /// default.
    pub loading_status: SharedString,
    /// Name of the plot for screen readers, where the arrow keys move from category to category.
    /// "{label}: inspect values" by default.
    pub inspect: SharedString,
    /// Texts that other charts with axes have too, such as the one for no data.
    pub chart: XYChartLabels,
}

impl Default for LineChartLabels {
    fn default() -> Self {
        Self {
            label: "Line chart".into(),
            loading: "Loading data".into(),
            loading_status: "Loading".into(),
            inspect: "{label}: inspect values".into(),
            chart: XYChartLabels::default(),
        }
    }
}

type OnHiddenChange = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;

/// Lines or areas over categories, which morph as the data changes. Pointing at the plot, or the
/// arrow keys, read out one category, and the legend hides lines.
///
/// It has a [`LineChartPlot`], a [`LineChartTooltip`] and, for more than one line, a
/// [`LineChartLegend`], unless it is given children.
///
/// ```
/// # use beui::{line_chart::{LineChart, LineChartSeries}, prelude::*};
/// let visits = LineChartSeries::new("visits", "Visits", rgb(0x2563eb), [12., 30., 24.]);
/// LineChart::new("traffic", [visits], ["Mon", "Tue", "Wed"]).aria_label("Daily visits");
/// ```
#[derive(IntoElement)]
pub struct LineChart {
    id: ElementId,
    series: Rc<[LineChartSeries]>,
    categories: Rc<[SharedString]>,
    variant: LineChartVariant,
    curve: LineChartCurve,
    domain: Option<(f64, f64)>,
    active: Option<Option<SharedString>>,
    default_active: Option<SharedString>,
    on_active_change: Option<OnActiveChange>,
    hidden_series: Option<Vec<SharedString>>,
    default_hidden_series: Vec<SharedString>,
    on_hidden_series_change: Option<OnHiddenChange>,
    format_value: Format,
    format_tick: Format,
    label: Option<SharedString>,
    loading: bool,
    labels: LineChartLabels,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl LineChart {
    /// The values of `series` go with `categories` by their order. A category is known by its name,
    /// so of two with the same one only the first is drawn: times need a date, and an offset where
    /// clocks are set back.
    ///
    /// Each pixel shows the highest and the lowest of its values, so thousands are fine. Pass a
    /// clone of one `Rc` then rather than a new `Vec` on every render.
    pub fn new<C: Into<SharedString>>(
        id: impl Into<ElementId>,
        series: impl Into<Rc<[LineChartSeries]>>,
        categories: impl IntoIterator<Item = C>,
    ) -> Self {
        Self {
            id: id.into(),
            series: series.into(),
            categories: categories.into_iter().map(Into::into).collect(),
            variant: LineChartVariant::default(),
            curve: LineChartCurve::default(),
            domain: None,
            active: None,
            default_active: None,
            on_active_change: None,
            hidden_series: None,
            default_hidden_series: Vec::new(),
            on_hidden_series_change: None,
            format_value: Rc::new(|value| NumberFormat::new().max_decimals(2).format(value).into()),
            format_tick: Rc::new(|value| {
                let compact = NumberFormat::new().compact().max_decimals(1);
                compact.format(value).into()
            }),
            label: None,
            loading: false,
            labels: LineChartLabels::default(),
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Whether the space below the lines is filled, [`LineChartVariant::Line`] by default.
    pub fn variant(mut self, variant: LineChartVariant) -> Self {
        self.variant = variant;
        self
    }

    /// How points are joined, smoothly by default.
    pub fn curve(mut self, curve: LineChartCurve) -> Self {
        self.curve = curve;
        self
    }

    /// Fixes the ends of the value axis, which are round values around the visible lines by
    /// default.
    pub fn domain(mut self, low: f64, high: f64) -> Self {
        self.domain = Some((low, high));
        self
    }

    /// Makes the inspected category controlled, by its name. The crosshair and the tooltip still
    /// only show while the plot is pointed at or has focus.
    pub fn active(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.active = Some(id.map(Into::into));
        self
    }

    /// Name of the category that the arrow keys start from, the last one by default. The tooltip
    /// doesn't show until the plot is pointed at or gets focus.
    pub fn default_active(mut self, id: impl Into<SharedString>) -> Self {
        self.default_active = Some(id.into());
        self
    }

    /// Called with the name of the category that is now inspected. It stays when the pointer
    /// leaves, and `None` never comes.
    pub fn on_active_change(
        mut self,
        handler: impl Fn(Option<&SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_active_change = Some(Rc::new(handler));
        self
    }

    /// Makes the ids of the lines that the legend hides controlled.
    pub fn hidden_series<S: Into<SharedString>>(
        mut self,
        ids: impl IntoIterator<Item = S>,
    ) -> Self {
        self.hidden_series = Some(ids.into_iter().map(Into::into).collect());
        self
    }

    /// The ids of the lines that are hidden at first.
    pub fn default_hidden_series<S: Into<SharedString>>(
        mut self,
        ids: impl IntoIterator<Item = S>,
    ) -> Self {
        self.default_hidden_series = ids.into_iter().map(Into::into).collect();
        self
    }

    /// Called with the ids of all hidden lines when the legend hides or shows one.
    pub fn on_hidden_series_change(
        mut self,
        handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_hidden_series_change = Some(Rc::new(handler));
        self
    }

    /// Writes values in the tooltip and for assistive technology. Up to two decimals by default.
    pub fn format_value<S: Into<SharedString>>(
        mut self,
        format: impl Fn(f64) -> S + 'static,
    ) -> Self {
        self.format_value = Rc::new(move |value| format(value).into());
        self
    }

    /// Writes values on the axis. Short, as in 1.2K, by default.
    pub fn format_tick<S: Into<SharedString>>(
        mut self,
        format: impl Fn(f64) -> S + 'static,
    ) -> Self {
        self.format_tick = Rc::new(move |value| format(value).into());
        self
    }

    /// Names the chart for screen readers, in place of the one in [`labels`](Self::labels).
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Shows a placeholder in place of the lines, which draw in once this is `false`. Keep the
    /// chart mounted meanwhile.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Replaces the chart's own texts, which are in English by default.
    pub fn labels(mut self, labels: LineChartLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl ParentElement for LineChart {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Styles the whole chart.
impl Styled for LineChart {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What the parts read.
struct Model {
    series: Series,
    domain: XYDomain,
    inspection: Inspection,
    variant: LineChartVariant,
    curve: LineChartCurve,
    format_value: Format,
    format_tick: Format,
    label: SharedString,
    loading: bool,
    labels: LineChartLabels,
    /// Where the plot was last, without its axes. The tooltip goes by it.
    area: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl Model {
    fn of_part() -> Rc<Self> {
        context().expect("the parts of a line chart go inside a LineChart")
    }

    /// The inspected category, once there is data.
    fn active(&self) -> Option<usize> {
        self.inspection.active_index.filter(|_| !self.loading)
    }

    /// How far down a value is, from 0 at the top of the plot to 1.
    fn depth(&self, value: f64) -> f32 {
        let (min, max) = (self.domain.min, self.domain.max);
        let range = if max == min { 1. } else { max - min };
        // Far outside a fixed domain a place is no number any more.
        ((max - value) / range).clamp(-1e6, 1e6) as f32
    }

    /// How far to the right a category is, from 0 to 1.
    fn along(&self, index: usize) -> f32 {
        match self.series.table.categories.len() {
            0 | 1 => 0.5,
            count => index as f32 / (count - 1) as f32,
        }
    }
}

impl RenderOnce for LineChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let (series, inspection, area) = window.with_id(id.clone(), |window| {
            let input = SeriesInput {
                series: self.series,
                categories: self.categories,
                nonnegative: false,
                hidden: self.hidden_series,
                default_hidden: self.default_hidden_series,
                on_hidden_change: self.on_hidden_series_change,
            };
            let series = use_series(input, window, cx);
            let inspection = use_inspection(
                &series.table.categories,
                self.active,
                self.default_active,
                self.on_active_change,
                window,
                cx,
            );
            let area = window.use_keyed_state("area", cx, |_, _| Rc::new(Cell::new(None)));
            (series, inspection, area.read(cx).clone())
        });
        // Hiding a line rescales the axis to what is left.
        let values: Vec<f64> = series
            .visible()
            .flat_map(|row| row.values.iter().copied().flatten())
            .collect();
        let options = DomainOptions {
            include_zero: self.variant == LineChartVariant::Area,
            fixed: self.domain,
            ..Default::default()
        };
        let label = self.label.unwrap_or_else(|| self.labels.label.clone());
        let model = Rc::new(Model {
            domain: nice_domain(&values, options),
            series,
            inspection,
            variant: self.variant,
            curve: self.curve,
            format_value: self.format_value,
            format_tick: self.format_tick,
            label: label.clone(),
            loading: self.loading,
            labels: self.labels,
            area,
        });
        let children = if self.children.is_empty() {
            let mut children = vec![
                LineChartPlot::new().into_any_element(),
                LineChartTooltip::new().into_any_element(),
            ];
            if model.series.table.rows.len() > 1 {
                children.push(LineChartLegend::new().into_any_element());
            }
            children
        } else {
            self.children
        };
        // The empty box takes the gap that beUI has before its table. What a placeholder stands
        // for is no data yet.
        let table = (!model.loading).then(|| {
            div().child(data_table(
                "data",
                fill(&model.labels.chart.data_caption, &[("label", &label)]),
                model.series.headers(&model.labels.chart),
                {
                    let model = model.clone();
                    move || (model.series).cells(&model.format_value, &model.labels.chart.no_data)
                },
            ))
        });
        let mut root = div()
            .id(id)
            .relative()
            .role(Role::Region)
            .aria_label(label)
            .when(self.loading, |this| this.aria(|node| node.set_busy()))
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_3()
            .children(children)
            .children(table);
        root.style().refine(&self.style);
        provide(model, root)
    }
}

/// The lines of a chart, each as a toggle that hides it. The axis rescales to what is left. Goes
/// inside a [`LineChart`].
#[derive(IntoElement)]
pub struct LineChartLegend {
    style: StyleRefinement,
}

impl LineChartLegend {
    /// Needed only for a chart with children of its own. Without them it has a legend for two lines
    /// or more. Panics when it is drawn outside a [`LineChart`].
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

impl Styled for LineChartLegend {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for LineChartLegend {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let label = model.labels.chart.series.clone();
        let mut root = window.with_id("legend", |window| legend(&model.series, label, window, cx));
        root.style().refine(&self.style);
        root
    }
}

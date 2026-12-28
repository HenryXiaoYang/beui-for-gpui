//! Bar Chart.

mod plot;
#[cfg(test)]
mod tests;
mod tooltip;

pub use crate::shared::xy::{
    XYChartLabels, XYSeries as BarChartSeries, XYTooltipRow as BarChartTooltipRow,
};
pub use plot::BarChartPlot;
pub use tooltip::{BarChartTooltip, BarChartTooltipData};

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

/// How the bars of several series share a category.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BarChartLayout {
    /// The bars of a category stand side by side.
    #[default]
    Grouped,
    /// They stand on top of each other.
    Stacked,
}

/// Which way the bars grow.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BarChartOrientation {
    /// Bars grow upwards.
    #[default]
    Vertical,
    /// Bars grow to the right, and the categories go from top to bottom.
    Horizontal,
}

/// The order of the categories. Bars glide to their new place when it changes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BarChartSort {
    /// As the categories were given.
    #[default]
    None,
    /// By the total of the visible series, the smallest first.
    Ascending,
    /// By the total of the visible series, the largest first.
    Descending,
}

/// The chart's texts, for translation. Names in braces are filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct BarChartLabels {
    /// Names the chart when it has no [`aria_label`](BarChart::aria_label), "Bar chart" by default.
    pub label: SharedString,
    /// Name of the plot for screen readers, "{label}: inspect categories" by default.
    pub inspect: SharedString,
    /// Texts of the tooltip, the legend and the table for screen readers.
    pub chart: XYChartLabels,
}

impl Default for BarChartLabels {
    fn default() -> Self {
        Self {
            label: "Bar chart".into(),
            inspect: "{label}: inspect categories".into(),
            chart: XYChartLabels::default(),
        }
    }
}

type OnHiddenChange = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;

/// Bars for each category, side by side or stacked, which grow in and move as the data changes.
/// Pointing at the plot, or the arrow keys, read out one category, and the legend hides series.
///
/// It has a [`BarChartPlot`], a [`BarChartTooltip`] and, for more than one series, a
/// [`BarChartLegend`], unless it is given children.
///
/// ```
/// # use beui::{bar_chart::{BarChart, BarChartSeries}, prelude::*};
/// let sales = BarChartSeries::new("sales", "Sales", rgb(0x2563eb), [12., 30., 24.]);
/// BarChart::new("regions", [sales], ["Europe", "Asia", "Africa"]).aria_label("Sales by region");
/// ```
#[derive(IntoElement)]
pub struct BarChart {
    id: ElementId,
    series: Rc<[BarChartSeries]>,
    categories: Rc<[SharedString]>,
    layout: BarChartLayout,
    orientation: BarChartOrientation,
    sort: BarChartSort,
    max: Option<f64>,
    active: Option<Option<SharedString>>,
    default_active: Option<SharedString>,
    on_active_change: Option<OnActiveChange>,
    hidden_series: Option<Vec<SharedString>>,
    default_hidden_series: Vec<SharedString>,
    on_hidden_series_change: Option<OnHiddenChange>,
    format_value: Format,
    format_tick: Format,
    label: Option<SharedString>,
    labels: BarChartLabels,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl BarChart {
    /// The values of `series` go with `categories` by their order. Negative ones leave a gap. A
    /// category is known by its name, so of two with the same one only the first is drawn.
    ///
    /// For thousands of values, pass a clone of one `Rc` rather than a new `Vec` on every render.
    pub fn new<C: Into<SharedString>>(
        id: impl Into<ElementId>,
        series: impl Into<Rc<[BarChartSeries]>>,
        categories: impl IntoIterator<Item = C>,
    ) -> Self {
        Self {
            id: id.into(),
            series: series.into(),
            categories: categories.into_iter().map(Into::into).collect(),
            layout: BarChartLayout::default(),
            orientation: BarChartOrientation::default(),
            sort: BarChartSort::default(),
            max: None,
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
            labels: BarChartLabels::default(),
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Whether series stand side by side or on top of each other, [`BarChartLayout::Grouped`] by
    /// default.
    pub fn layout(mut self, layout: BarChartLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Whether bars grow upwards or to the right, [`BarChartOrientation::Vertical`] by default.
    pub fn orientation(mut self, orientation: BarChartOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// The order of the categories, [`BarChartSort::None`] by default: as they were given.
    pub fn sort(mut self, sort: BarChartSort) -> Self {
        self.sort = sort;
        self
    }

    /// Fixes the end of the value axis, which is a round value above the longest bar by default.
    pub fn max(mut self, max: f64) -> Self {
        self.max = Some(max);
        self
    }

    /// The name of the category that is inspected, or `None`, for controlled use.
    pub fn active(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.active = Some(id.map(Into::into));
        self
    }

    /// The name of the category that is inspected at first.
    pub fn default_active(mut self, id: impl Into<SharedString>) -> Self {
        self.default_active = Some(id.into());
        self
    }

    /// Called with the category that is now inspected.
    pub fn on_active_change(
        mut self,
        handler: impl Fn(Option<&SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_active_change = Some(Rc::new(handler));
        self
    }

    /// The ids of the series that are hidden, for controlled use.
    pub fn hidden_series<S: Into<SharedString>>(
        mut self,
        ids: impl IntoIterator<Item = S>,
    ) -> Self {
        self.hidden_series = Some(ids.into_iter().map(Into::into).collect());
        self
    }

    /// The series that are hidden at first.
    pub fn default_hidden_series<S: Into<SharedString>>(
        mut self,
        ids: impl IntoIterator<Item = S>,
    ) -> Self {
        self.default_hidden_series = ids.into_iter().map(Into::into).collect();
        self
    }

    /// Called with the ids of all hidden series when the legend hides or shows one.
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

    /// Names the chart for assistive technology.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Replaces the chart's own texts, which are in English.
    pub fn labels(mut self, labels: BarChartLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl ParentElement for BarChart {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Styles the whole chart.
impl Styled for BarChart {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What the parts read.
struct Model {
    series: Series,
    /// The sum of the visible series for each category.
    totals: Vec<f64>,
    /// The categories as they are shown.
    order: Rc<[usize]>,
    domain: XYDomain,
    inspection: Inspection,
    layout: BarChartLayout,
    orientation: BarChartOrientation,
    format_value: Format,
    format_tick: Format,
    label: SharedString,
    labels: BarChartLabels,
    /// Where the plot was last, without its axes. The tooltip goes by it.
    area: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl Model {
    fn of_part() -> Rc<Self> {
        context().expect("the parts of a bar chart go inside a BarChart")
    }

    /// Where the inspected category is shown.
    fn rank(&self) -> Option<usize> {
        let active = self.inspection.active_index?;
        self.order.iter().position(|index| *index == active)
    }

    /// How much of the value axis a value takes.
    fn reach(&self, value: f64) -> f32 {
        let max = if self.domain.max == 0. {
            1.
        } else {
            self.domain.max
        };
        // Far above a fixed maximum a length is no number any more.
        (value / max).min(1e6) as f32
    }
}

/// Equal totals keep the order they were given in, so that equal bars never swap.
fn order(totals: &[f64], sort: BarChartSort) -> Vec<usize> {
    let mut order: Vec<usize> = (0..totals.len()).collect();
    match sort {
        BarChartSort::None => {}
        BarChartSort::Ascending => order.sort_by(|a, b| totals[*a].total_cmp(&totals[*b])),
        BarChartSort::Descending => order.sort_by(|a, b| totals[*b].total_cmp(&totals[*a])),
    }
    order
}

impl RenderOnce for BarChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let (series, inspection, area) = window.with_id(id.clone(), |window| {
            let input = SeriesInput {
                series: self.series,
                categories: self.categories,
                nonnegative: true,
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
        let count = series.table.categories.len();
        let mut totals = vec![0.; count];
        for row in series.visible() {
            for (total, value) in totals.iter_mut().zip(&row.values) {
                *total += value.unwrap_or(0.);
            }
        }
        let options = DomainOptions {
            include_zero: true,
            fixed: self.max.filter(|max| *max > 0.).map(|max| (0., max)),
            ..Default::default()
        };
        // Hiding a series rescales the axis to what is left.
        let domain = match self.layout {
            BarChartLayout::Stacked => nice_domain(&totals, options),
            BarChartLayout::Grouped => {
                let values = series.visible().flat_map(|row| row.values.iter().copied());
                nice_domain(&values.flatten().collect::<Vec<_>>(), options)
            }
        };
        let label = self.label.unwrap_or_else(|| self.labels.label.clone());
        let model = Rc::new(Model {
            order: order(&totals, self.sort).into(),
            totals,
            domain,
            series,
            inspection,
            layout: self.layout,
            orientation: self.orientation,
            format_value: self.format_value,
            format_tick: self.format_tick,
            label: label.clone(),
            labels: self.labels,
            area,
        });
        let children = if self.children.is_empty() {
            let mut children = vec![
                BarChartPlot::new().into_any_element(),
                BarChartTooltip::new().into_any_element(),
            ];
            if model.series.table.rows.len() > 1 {
                children.push(BarChartLegend::new().into_any_element());
            }
            children
        } else {
            self.children
        };
        // The empty box takes the gap that beUI has before its table.
        let table = div().child(data_table(
            "data",
            fill(&model.labels.chart.data_caption, &[("label", &label)]),
            model.series.headers(&model.labels.chart),
            {
                let model = model.clone();
                move || (model.series).cells(&model.format_value, &model.labels.chart.no_data)
            },
        ));
        let mut root = div()
            .id(id)
            .relative()
            .role(Role::Region)
            .aria_label(label)
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_3()
            .children(children)
            .child(table);
        root.style().refine(&self.style);
        provide(model, root)
    }
}

/// The series of a chart, each as a toggle that hides it. The axis rescales to what is left. Goes
/// inside a [`BarChart`].
#[derive(IntoElement)]
pub struct BarChartLegend {
    style: StyleRefinement,
}

impl BarChartLegend {
    /// Panics when it is drawn outside a [`BarChart`]. One with children only has a legend if this
    /// is one.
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

impl Styled for BarChartLegend {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for BarChartLegend {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let label = model.labels.chart.series.clone();
        let mut root = window.with_id("legend", |window| legend(&model.series, label, window, cx));
        root.style().refine(&self.style);
        root
    }
}

//! Liquidity Heatmap.

mod grid;
mod model;
mod plot;
#[cfg(test)]
mod tests;

pub use plot::LiquidityHeatmapPlot;

use crate::{
    format::NumberFormat,
    prelude::*,
    shared::xy::{Format, context, fill, provide},
};
use gpui::Role;
use model::Data;
use std::rc::Rc;

/// The orders resting in the book at one time.
#[derive(Clone, Debug, PartialEq)]
pub struct LiquiditySnapshot {
    /// Keep it when the snapshot changes, such as the time as a timestamp.
    pub id: SharedString,
    /// The time as shown, such as "14:05".
    pub label: SharedString,
    /// Pairs of a price and the size resting there. Sizes at equal prices are added up.
    pub levels: Vec<(f64, f64)>,
    /// What the market paid then, for the line. Without it the line has a gap.
    pub price: Option<f64>,
}

impl LiquiditySnapshot {
    /// `levels` are pairs of a price and the size resting there.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        levels: impl IntoIterator<Item = (f64, f64)>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            levels: levels.into_iter().collect(),
            price: None,
        }
    }

    /// What the market paid then, for the line.
    pub fn price(mut self, price: impl Into<Option<f64>>) -> Self {
        self.price = price.into();
        self
    }
}

/// The chart's texts, for translation. Names in braces are filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct LiquidityHeatmapLabels {
    /// Names the chart for screen readers unless it has an
    /// [`aria_label`](LiquidityHeatmap::aria_label). "Liquidity heatmap" by default.
    pub label: SharedString,
    /// Stands after sizes unless the chart has a [`unit`](LiquidityHeatmap::unit). "units" by
    /// default.
    pub unit: SharedString,
    /// Shown in place of the plot while no snapshot has a valid level. "No liquidity data" by
    /// default.
    pub empty: SharedString,
    /// Name of the table of all cells that only screen readers get. "Liquidity by price and time"
    /// by default.
    pub table: SharedString,
    /// What a screen reader says of a cell. "{time}, {price}: {size} {unit}" by default.
    pub cell: SharedString,
    /// What a screen reader says of a cell whose snapshot has no size at that price. "{time},
    /// {price}: No data" by default.
    pub cell_empty: SharedString,
    /// Stands in the tooltip in place of the size where there is none. "No data" by default.
    pub no_data: SharedString,
    /// The line in the tooltip with what the market paid then. "Market {price}" by default.
    pub market: SharedString,
    /// The text beside the colors in a [`LiquidityHeatmapLegend`]. "Resting liquidity · {unit}" by
    /// default.
    pub legend: SharedString,
}

impl Default for LiquidityHeatmapLabels {
    fn default() -> Self {
        Self {
            label: "Liquidity heatmap".into(),
            unit: "units".into(),
            empty: "No liquidity data".into(),
            table: "Liquidity by price and time".into(),
            cell: "{time}, {price}: {size} {unit}".into(),
            cell_empty: "{time}, {price}: No data".into(),
            no_data: "No data".into(),
            market: "Market {price}".into(),
            legend: "Resting liquidity · {unit}".into(),
        }
    }
}

/// How much waits in the order book at each price over time, brighter where there is more, with a
/// line at the market's price.
///
/// Without children it is a [`LiquidityHeatmapPlot`] above a [`LiquidityHeatmapLegend`]. Give it
/// these parts as children to arrange them otherwise. The cell under the pointer shows its numbers.
/// Tab reaches the plot, where the arrow keys, Home and End move from cell to cell.
///
/// ```
/// # use beui::{liquidity_heatmap::{LiquidityHeatmap, LiquiditySnapshot}, prelude::*};
/// LiquidityHeatmap::new(
///     "depth",
///     [
///         LiquiditySnapshot::new("1", "14:00", [(246., 120.), (245.5, 800.)]).price(245.7),
///         LiquiditySnapshot::new("2", "14:02", [(246., 340.), (245.5, 610.)]).price(245.9),
///     ],
/// )
/// .unit("SOL");
/// ```
#[derive(IntoElement)]
pub struct LiquidityHeatmap {
    id: ElementId,
    snapshots: Rc<[LiquiditySnapshot]>,
    max_size: Option<f64>,
    unit: Option<SharedString>,
    label: Option<SharedString>,
    format_price: Format,
    format_size: Format,
    labels: LiquidityHeatmapLabels,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl LiquidityHeatmap {
    /// `snapshots` from the oldest to the newest, with the same prices in each. Those whose id
    /// came before are left out, as are levels with a price that isn't above zero or a negative
    /// size.
    ///
    /// Keep many snapshots in an `Rc<[LiquiditySnapshot]>` and pass a clone of it: the chart then
    /// works through them only when it gets another one.
    pub fn new(id: impl Into<ElementId>, snapshots: impl Into<Rc<[LiquiditySnapshot]>>) -> Self {
        const PRICE: NumberFormat = NumberFormat::new().max_decimals(2);
        const SIZE: NumberFormat = NumberFormat::new().compact().max_decimals(1);
        Self {
            id: id.into(),
            snapshots: snapshots.into(),
            max_size: None,
            unit: None,
            label: None,
            format_price: Rc::new(|value| PRICE.format(value).into()),
            format_size: Rc::new(|value| SIZE.format(value).into()),
            labels: LiquidityHeatmapLabels::default(),
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// The size from which cells are brightest. Set it for live data, so that colors keep their
    /// meaning. Without it the largest size is brightest.
    pub fn max_size(mut self, size: f64) -> Self {
        self.max_size = Some(size);
        self
    }

    /// What sizes are in, "units" by default.
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// Names the chart for assistive technology.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Writes prices, with up to two decimals by default.
    pub fn format_price<S: Into<SharedString>>(
        mut self,
        format: impl Fn(f64) -> S + 'static,
    ) -> Self {
        self.format_price = Rc::new(move |value| format(value).into());
        self
    }

    /// Writes sizes, like 1.2K by default.
    pub fn format_size<S: Into<SharedString>>(
        mut self,
        format: impl Fn(f64) -> S + 'static,
    ) -> Self {
        self.format_size = Rc::new(move |value| format(value).into());
        self
    }

    /// Replaces the English texts, on screen and for screen readers.
    pub fn labels(mut self, labels: LiquidityHeatmapLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl ParentElement for LiquidityHeatmap {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Styles the whole chart.
impl Styled for LiquidityHeatmap {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What the parts read.
struct Model {
    data: Rc<Data>,
    /// The size from which cells are brightest.
    ceiling: f64,
    unit: SharedString,
    format_price: Format,
    format_size: Format,
    labels: LiquidityHeatmapLabels,
}

impl Model {
    fn of_part() -> Rc<Self> {
        context().expect("the parts of a liquidity heatmap go inside a LiquidityHeatmap")
    }

    fn describe(&self, cell @ [row, column]: [usize; 2]) -> SharedString {
        let time = &self.data.columns[column].label;
        let price = (self.format_price)(self.data.prices[row]);
        let mut values = vec![("time", &**time), ("price", &*price), ("unit", &*self.unit)];
        match self.data.size(cell).map(&*self.format_size) {
            Some(size) => {
                values.push(("size", &*size));
                fill(&self.labels.cell, &values)
            }
            None => fill(&self.labels.cell_empty, &values),
        }
    }
}

impl RenderOnce for LiquidityHeatmap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let snapshots = self.snapshots;
        let known = window.with_id(self.id.clone(), |window| {
            window.use_keyed_state("data", cx, |_, _| None::<(Rc<_>, Rc<Data>)>)
        });
        let data = known.update(cx, |known, _| match known {
            Some((from, data)) if Rc::ptr_eq(from, &snapshots) => data.clone(),
            _ => {
                let data = Rc::new(Data::new(&snapshots));
                *known = Some((snapshots, data.clone()));
                data
            }
        });
        let valid = |size: &f64| size.is_finite() && *size > 0.;
        let model = Model {
            ceiling: self.max_size.filter(valid).unwrap_or(data.maximum),
            data,
            unit: self.unit.unwrap_or_else(|| self.labels.unit.clone()),
            format_price: self.format_price,
            format_size: self.format_size,
            labels: self.labels,
        };
        let children = if self.children.is_empty() {
            vec![
                LiquidityHeatmapPlot::new().into_any_element(),
                LiquidityHeatmapLegend::new().into_any_element(),
            ]
        } else {
            self.children
        };
        let mut root = div()
            .id(self.id)
            .role(Role::Region)
            .aria_label(self.label.unwrap_or_else(|| model.labels.label.clone()))
            .w_full()
            .flex()
            .flex_col()
            .gap_4()
            .children(children);
        root.style().refine(&self.style);
        provide(Rc::new(model), root)
    }
}

/// Which colors stand for which sizes. Goes inside a [`LiquidityHeatmap`].
#[derive(IntoElement)]
pub struct LiquidityHeatmapLegend {
    style: StyleRefinement,
}

impl LiquidityHeatmapLegend {
    /// Reads its colors and sizes from the [`LiquidityHeatmap`] around it, and panics without one.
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

impl Styled for LiquidityHeatmapLegend {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for LiquidityHeatmapLegend {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let title = fill(&model.labels.legend, &[("unit", &model.unit)]);
        let most = (model.format_size)(model.ceiling);
        let colors = grid::COLORS
            .map(|color| div().w_5().h_2().rounded(px(1.)).bg(rgb(color)))
            .into_iter();
        let mut root = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap_3()
            .type_ratio(11.)
            .text_color(cx.theme().muted_foreground)
            .child(text(title).id("title"))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(text("0"))
                    .child(div().flex().gap_0p5().children(colors))
                    .child(text(format!("{most}+"))),
            );
        root.style().refine(&self.style);
        root
    }
}

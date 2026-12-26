//! Candlestick Chart.

mod legend;
mod plot;
#[cfg(test)]
mod tests;

pub use legend::CandlestickChartLegend;
pub use plot::CandlestickChartPlot;

use crate::{
    format::NumberFormat,
    prelude::*,
    shared::xy::{Format, Inspection, OnActiveChange, context, provide, use_inspection},
};
use std::rc::Rc;

/// The prices of one period.
#[derive(Clone, Debug, PartialEq)]
pub struct Candle {
    /// Keep it when the candle's prices change, such as the time it opened.
    pub id: SharedString,
    /// Its name in the readout, such as "14:05".
    pub label: SharedString,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    /// The candle is green when this is no lower than `open`.
    pub close: f64,
    /// How much was traded, drawn as a bar along the bottom.
    pub volume: f64,
}

/// The chart's texts, for translation. Names in braces are filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct CandlestickChartLabels {
    /// Names the chart unless it has a [`label`](CandlestickChart::label).
    pub label: SharedString,
    pub candle: SharedString,
    pub open: SharedString,
    pub high: SharedString,
    pub low: SharedString,
    pub close: SharedString,
    pub volume: SharedString,
    /// What a screen reader says of a candle.
    pub value_text: SharedString,
}

impl Default for CandlestickChartLabels {
    fn default() -> Self {
        Self {
            label: "Candlestick chart".into(),
            candle: "Candle".into(),
            open: "O".into(),
            high: "H".into(),
            low: "L".into(),
            close: "C".into(),
            volume: "Vol".into(),
            value_text: "{label}: open {open}, high {high}, low {low}, close {close}".into(),
        }
    }
}

/// Candles with their volume, a line at the last price, and a crosshair with a readout. Candles
/// move to new prices as trades come in.
///
/// Without children it is a [`CandlestickChartLegend`] above a [`CandlestickChartPlot`]. Give it
/// these parts as children to arrange them otherwise. Tab reaches the plot, where the arrow keys
/// move the crosshair and Escape hides it.
///
/// ```
/// # use beui::{candlestick_chart::{Candle, CandlestickChart}, prelude::*};
/// # let candles: Vec<Candle> = Vec::new();
/// CandlestickChart::new("eth", candles)
///     .last_price(2391.5)
///     .format_price(|price| format!("${price:.2}"));
/// ```
#[derive(IntoElement)]
pub struct CandlestickChart {
    id: ElementId,
    candles: Rc<[Candle]>,
    last_price: Option<f64>,
    active_id: Option<Option<SharedString>>,
    default_active_id: Option<SharedString>,
    on_active_id_change: Option<OnActiveChange>,
    format_price: Format,
    format_volume: Format,
    label: Option<SharedString>,
    labels: CandlestickChartLabels,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl CandlestickChart {
    /// `candles` from the oldest to the newest.
    pub fn new(id: impl Into<ElementId>, candles: impl Into<Rc<[Candle]>>) -> Self {
        const PRICE: NumberFormat = NumberFormat::new().max_decimals(2);
        const VOLUME: NumberFormat = NumberFormat::new().compact().max_decimals(1);
        Self {
            id: id.into(),
            candles: candles.into(),
            last_price: None,
            active_id: None,
            default_active_id: None,
            on_active_id_change: None,
            format_price: Rc::new(|value| PRICE.format(value).into()),
            format_volume: Rc::new(|value| VOLUME.format(value).into()),
            label: None,
            labels: CandlestickChartLabels::default(),
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Draws a dashed line and a tag at this price, usually that of the last trade.
    pub fn last_price(mut self, price: impl Into<Option<f64>>) -> Self {
        self.last_price = price.into();
        self
    }

    /// Makes the crosshair controlled, by the id of its candle, so that it stays on that candle as
    /// new ones arrive. `None` hides it.
    pub fn active_id(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.active_id = Some(id.map(Into::into));
        self
    }

    /// The candle that has the crosshair at first.
    pub fn default_active_id(mut self, id: impl Into<SharedString>) -> Self {
        self.default_active_id = Some(id.into());
        self
    }

    /// Called with the id of the candle that now has the crosshair, or `None` as it leaves.
    pub fn on_active_id_change(
        mut self,
        handler: impl Fn(Option<&SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_active_id_change = Some(Rc::new(handler));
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

    /// Writes the volume in the readout, like 1.2K by default.
    pub fn format_volume<S: Into<SharedString>>(
        mut self,
        format: impl Fn(f64) -> S + 'static,
    ) -> Self {
        self.format_volume = Rc::new(move |value| format(value).into());
        self
    }

    /// Names the chart for assistive technology.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn labels(mut self, labels: CandlestickChartLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl ParentElement for CandlestickChart {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Styles the whole chart.
impl Styled for CandlestickChart {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The prices at the top and the bottom of the plot, and the volume of a full bar.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Scale {
    min: f64,
    max: f64,
    volume_max: f64,
}

impl Scale {
    fn new(candles: &[Candle], last_price: Option<f64>) -> Self {
        let lows = candles.iter().map(|candle| candle.low).chain(last_price);
        let highs = candles.iter().map(|candle| candle.high).chain(last_price);
        let min = lows.reduce(f64::min).unwrap_or(0.);
        let max = highs.reduce(f64::max).unwrap_or(1.);
        let pad = ((max - min) * 0.08).max(max * 0.0005).max(0.0001);
        Self {
            min: min - pad,
            max: max + pad,
            volume_max: candles
                .iter()
                .map(|candle| candle.volume)
                .fold(1., f64::max),
        }
    }

    /// How far down a plot `height` tall a price is.
    fn y(&self, price: f64, height: f32) -> f32 {
        ((self.max - price) / (self.max - self.min)) as f32 * height
    }

    fn price_at(&self, y: f32, height: f32) -> f64 {
        self.max - f64::from(y / height) * (self.max - self.min)
    }

    /// Five prices, evenly spread.
    fn ticks(&self) -> [f64; 5] {
        std::array::from_fn(|i| self.max - (self.max - self.min) * (i as f64 + 0.5) / 5.)
    }
}

/// What the parts read.
struct Model {
    candles: Rc<[Candle]>,
    last_price: Option<f64>,
    scale: Scale,
    format_price: Format,
    format_volume: Format,
    label: SharedString,
    labels: CandlestickChartLabels,
    inspection: Inspection,
}

impl Model {
    fn of_part() -> Rc<Self> {
        context().expect("the parts of a candlestick chart go inside a CandlestickChart")
    }

    fn active(&self) -> Option<usize> {
        self.inspection.active_index
    }

    /// The candle to read out: the one with the crosshair, or the latest.
    fn focus(&self) -> Option<&Candle> {
        match self.active() {
            Some(index) => self.candles.get(index),
            None => self.candles.last(),
        }
    }

    fn set_active(&self, index: Option<usize>, window: &mut Window, cx: &mut App) {
        let candle = index.and_then(|index| self.candles.get(index));
        let id = candle.map(|candle| candle.id.clone());
        self.inspection.set_active(id, window, cx);
    }
}

impl RenderOnce for CandlestickChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ids: Vec<_> = self
            .candles
            .iter()
            .map(|candle| candle.id.clone())
            .collect();
        let inspection = window.with_id(self.id.clone(), |window| {
            use_inspection(
                &ids,
                self.active_id,
                self.default_active_id,
                self.on_active_id_change,
                window,
                cx,
            )
        });
        let model = Model {
            scale: Scale::new(&self.candles, self.last_price),
            candles: self.candles,
            last_price: self.last_price,
            format_price: self.format_price,
            format_volume: self.format_volume,
            label: self.label.unwrap_or_else(|| self.labels.label.clone()),
            labels: self.labels,
            inspection,
        };
        let mut root = div().id(self.id).w_full().flex().flex_col();
        root = if self.children.is_empty() {
            root.gap_3()
                .child(CandlestickChartLegend::new())
                .child(CandlestickChartPlot::new())
        } else {
            root.children(self.children)
        };
        root.style().refine(&self.style);
        provide(Rc::new(model), root)
    }
}

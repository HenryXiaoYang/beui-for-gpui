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
    /// The first price of the period. A price that isn't finite, here or in the other three, leaves
    /// a gap in place of the candle.
    pub open: f64,
    /// The highest price of the period, where the thin line ends at the top. It isn't checked
    /// against the other prices.
    pub high: f64,
    /// The lowest price of the period, where the thin line ends at the bottom. It isn't checked
    /// against the other prices.
    pub low: f64,
    /// The candle is green when this is no lower than `open`.
    pub close: f64,
    /// How much was traded, drawn as a bar along the bottom.
    pub volume: f64,
}

impl Candle {
    /// The prices in their usual order.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        [open, high, low, close]: [f64; 4],
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            open,
            high,
            low,
            close,
            volume: 0.,
        }
    }

    /// How much was traded in the period, 0 by default. The bar's height is relative to the highest
    /// volume in the chart.
    pub fn volume(mut self, volume: f64) -> Self {
        self.volume = volume;
        self
    }
}

/// The chart's texts, for translation. Names in braces are filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct CandlestickChartLabels {
    /// Names the chart unless it has an [`aria_label`](CandlestickChart::aria_label). "Candlestick
    /// chart" by default.
    pub label: SharedString,
    /// Read by screen readers before the candle's label in the readout, "Candle" by default.
    pub candle: SharedString,
    /// Before the opening price in the readout, "O" by default.
    pub open: SharedString,
    /// Before the highest price in the readout, "H" by default.
    pub high: SharedString,
    /// Before the lowest price in the readout, "L" by default.
    pub low: SharedString,
    /// Before the closing price in the readout, "C" by default.
    pub close: SharedString,
    /// Before the volume in the readout, "Vol" by default.
    pub volume: SharedString,
    /// What a screen reader says of a candle. "{label}: open {open}, high {high}, low {low}, close
    /// {close}" by default.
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
    active: Option<Option<SharedString>>,
    default_active: Option<SharedString>,
    on_active_change: Option<OnActiveChange>,
    format_price: Format,
    format_volume: Format,
    label: Option<SharedString>,
    labels: CandlestickChartLabels,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl CandlestickChart {
    /// `candles` from the oldest to the newest. A candle whose prices are `f64::NAN` leaves a gap.
    /// Where there are more than pixels, those that share one are drawn as one candle.
    ///
    /// Keep the `Rc` and pass clones of it, so that the candles are only read when they change.
    pub fn new(id: impl Into<ElementId>, candles: impl Into<Rc<[Candle]>>) -> Self {
        const PRICE: NumberFormat = NumberFormat::new().max_decimals(2);
        const VOLUME: NumberFormat = NumberFormat::new().compact().max_decimals(1);
        Self {
            id: id.into(),
            candles: candles.into(),
            last_price: None,
            active: None,
            default_active: None,
            on_active_change: None,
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
    pub fn active(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.active = Some(id.map(Into::into));
        self
    }

    /// The candle that has the crosshair at first.
    pub fn default_active(mut self, id: impl Into<SharedString>) -> Self {
        self.default_active = Some(id.into());
        self
    }

    /// Called with the id of the candle that now has the crosshair, or `None` as it leaves.
    pub fn on_active_change(
        mut self,
        handler: impl Fn(Option<&SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_active_change = Some(Rc::new(handler));
        self
    }

    /// Writes prices, with up to two decimals by default. What costs less than a cent needs more.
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
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Replaces every text of the chart, for translation. For its name alone,
    /// [`aria_label`](Self::aria_label) is enough and wins over the one in here.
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

impl Candle {
    /// Whether it can be drawn. A period without prices can be left empty with `f64::NAN`.
    fn is_drawn(&self) -> bool {
        let prices = [self.open, self.high, self.low, self.close];
        prices.into_iter().all(f64::is_finite)
    }
}

/// What only changes with the candles, kept because every move of the pointer draws the chart.
struct Data {
    candles: Rc<[Candle]>,
    ids: Rc<[SharedString]>,
    lowest: Option<f64>,
    highest: Option<f64>,
    volume_max: f64,
}

impl Data {
    fn new(candles: Rc<[Candle]>) -> Self {
        let drawn = || candles.iter().filter(|candle| candle.is_drawn());
        let volumes = drawn().map(|candle| candle.volume);
        Self {
            ids: candles.iter().map(|candle| candle.id.clone()).collect(),
            lowest: drawn().map(|candle| candle.low).reduce(f64::min),
            highest: drawn().map(|candle| candle.high).reduce(f64::max),
            volume_max: volumes
                .filter(|volume| volume.is_finite())
                .fold(0., f64::max),
            candles,
        }
    }
}

/// The prices at the top and the bottom of the plot.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Scale {
    min: f64,
    max: f64,
}

impl Scale {
    fn new(data: &Data, last_price: Option<f64>) -> Self {
        let min = data.lowest.into_iter().chain(last_price).reduce(f64::min);
        let max = data.highest.into_iter().chain(last_price).reduce(f64::max);
        let (min, max) = (min.unwrap_or(0.), max.unwrap_or(1.));
        // beUI adds at least 0.0001, which would flatten the candles of a coin that costs less.
        let pad = ((max - min) * 0.08).max(max.abs().max(min.abs()) * 0.0005);
        let pad = if pad > 0. { pad } else { 0.0001 };
        Self {
            min: min - pad,
            max: max + pad,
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
    data: Rc<Data>,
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
            Some(index) => self.data.candles.get(index),
            None => self.data.candles.last(),
        }
    }

    fn set_active(&self, index: Option<usize>, window: &mut Window, cx: &mut App) {
        let id = index.and_then(|index| self.data.ids.get(index)).cloned();
        self.inspection.set_active(id, window, cx);
    }
}

impl RenderOnce for CandlestickChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (data, inspection) = window.with_id(self.id.clone(), |window| {
            let data =
                window.use_keyed_state("data", cx, |_, _| Rc::new(Data::new(self.candles.clone())));
            let data = data.update(cx, |data, _| {
                if !Rc::ptr_eq(&data.candles, &self.candles) {
                    *data = Rc::new(Data::new(self.candles));
                }
                data.clone()
            });
            let inspection = use_inspection(
                &data.ids,
                self.active,
                self.default_active,
                self.on_active_change,
                window,
                cx,
            );
            (data, inspection)
        });
        let last_price = self.last_price.filter(|price| price.is_finite());
        let model = Model {
            scale: Scale::new(&data, last_price),
            data,
            last_price,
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

<!-- Written by parity/pages.mjs -->
# Charts

[Motion](motion.md) · [Micro interactions](micro-interactions.md) · [Blocks](blocks.md) · [Agents and chat](agents.md) · **Charts** · [Casino](casino.md) · [Sounds](sounds.md) · [All components by purpose](README.md)

This library is on the left, beUI in Chrome on the right. Click a picture to play it. The numbers are
[explained here](../../README.md#how-close-it-is).

"All options" has everything public in the component's module. Methods return the component unless
something else is written. The [guide](../GUIDE.md) says how to use a value or a handler from your view.

## Bar Chart

Bars side by side or stacked, upright or lying.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/bar-chart.still.webp" width="640" alt="Bar Chart, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/bar-chart.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/bar-chart.webp) · `beui::bar_chart` · feature `bar-chart` · difference 0.27, at worst 0.79

```rust
use beui::{
    bar_chart::{BarChart, BarChartSeries},
    prelude::*,
};
let sales = BarChartSeries::new("sales", "Sales", rgb(0x2563eb), [12., 30., 24.]);
BarChart::new("regions", [sales], ["Europe", "Asia", "Africa"]).aria_label("Sales by region");
```

<details><summary>All options</summary>

**`BarChart`** Bars for each category, side by side or stacked, which grow in and move as the data changes.
Pointing at the plot, or the arrow keys, read out one category, and the legend hides series.

It has a `BarChartPlot`, a `BarChartTooltip` and, for more than one series, a
`BarChartLegend`, unless it is given children.

Takes GPUI's style methods and children.

- `BarChart::new(id: impl Into<ElementId>, series: impl Into<Rc<[BarChartSeries]>>, categories: impl IntoIterator<Item = C>) where C: Into<SharedString>`: The values of `series` go with `categories` by their order. Negative ones leave a gap. A category is known by its name, so of two with the same one only the first is drawn.
- `.layout(BarChartLayout)`: Whether series stand side by side or on top of each other, `BarChartLayout::Grouped` by default.
- `.orientation(BarChartOrientation)`: Whether bars grow upwards or to the right, `BarChartOrientation::Vertical` by default.
- `.sort(BarChartSort)`: The order of the categories, `BarChartSort::None` by default: as they were given.
- `.max(f64)`: Fixes the end of the value axis, which is a round value above the longest bar by default.
- `.active(Option<impl Into<SharedString>>)`: The name of the category that is inspected, or `None`, for controlled use.
- `.default_active(impl Into<SharedString>)`: The name of the category that is inspected at first.
- `.on_active_change(impl Fn(Option<&SharedString>, &mut Window, &mut App))`: Called with the category that is now inspected.
- `.hidden_series(impl IntoIterator<Item = S>) where S: Into<SharedString>`: The ids of the series that are hidden, for controlled use.
- `.default_hidden_series(impl IntoIterator<Item = S>) where S: Into<SharedString>`: The series that are hidden at first.
- `.on_hidden_series_change(impl Fn(&[SharedString], &mut Window, &mut App))`: Called with the ids of all hidden series when the legend hides or shows one.
- `.format_value(impl Fn(f64) -> S) where S: Into<SharedString>`: Writes values in the tooltip and for assistive technology. Up to two decimals by default.
- `.format_tick(impl Fn(f64) -> S) where S: Into<SharedString>`: Writes values on the axis. Short, as in 1.2K, by default.
- `.aria_label(impl Into<SharedString>)`: Names the chart for assistive technology.
- `.labels(BarChartLabels)`: Replaces the chart's own texts, which are in English.

**`BarChartPlot`** The bars of a chart with their axes. Goes inside a `BarChart`.

Takes GPUI's style methods.

- `BarChartPlot::new()`: Panics when it is drawn outside a `BarChart`. One with children only has bars if this is one.
- `.height(impl Into<Pixels>)`: Its height without the labels under it: 288px by default, and 36px for each category when bars are horizontal.
- `.label_width(impl Into<Pixels>)`: The width of the categories beside horizontal bars, 96px by default.
- `.grid(bool)`: Whether lines cross the plot at the values on the axis, as they do by default.

**`BarChartTooltip`** The values of the inspected category. It follows the pointer, and stays at the end of the
category's longest bar for the keyboard. Goes inside a `BarChart`.

Takes GPUI's style methods.

- `BarChartTooltip::new()`: Panics when it is drawn outside a `BarChart`. One with children only has a tooltip if this is one.
- `.side(Side)`: The side of the pointer it prefers, `Side::Top` by default.
- `.content(impl FnOnce(BarChartTooltipData, &mut Window, &mut App) -> E) where E: IntoElement`: What it shows in place of the category and its values.

**`BarChartLegend`** The series of a chart, each as a toggle that hides it. The axis rescales to what is left. Goes
inside a `BarChart`.

Takes GPUI's style methods.

- `BarChartLegend::new()`: Panics when it is drawn outside a `BarChart`. One with children only has a legend if this is one.

**`BarChartSeries`** One line, or the bars of one color.

- `id: SharedString`: Tells it apart from the others. Keep it when the values change, and the marks move to them.
- `name: SharedString`: What the legend, the tooltip and assistive technology call it.
- `color: Hsla`: The color of its marks, its legend entry and its dot in the tooltip.
- `values: Vec<Option<f64>>`: One for each category. `None` and what isn't a finite number leave a gap.
- `BarChartSeries::new(id: impl Into<SharedString>, name: impl Into<SharedString>, color: impl Into<Hsla>, values: impl IntoIterator<Item = V>) where V: Into<Option<f64>>`: `values` are `f64` or `Option<f64>`, one for each category in order. Other numbers don't convert: write `f64::from(value)`.

**`BarChartTooltipRow`** One series at the inspected category.

- `id: SharedString`: The `id` of the series.
- `name: SharedString`: The `name` of the series.
- `color: Hsla`: The `color` of the series.
- `value: Option<f64>`: `None` where the series has a gap.

**`BarChartTooltipData`** The inspected category, as `BarChartTooltip::content` gets it.

- `category: SharedString`: The name of the category.
- `index: usize`: Its place among the categories as they were given, from 0, however they are sorted. Repeated names don't count.
- `rows: Vec<BarChartTooltipRow>`: A row for each visible series, with its value in the category.
- `total: f64`: The sum of the visible series, in which a missing value counts as 0.

**`BarChartLayout`** How the bars of several series share a category.

- `Grouped` (default): The bars of a category stand side by side.
- `Stacked`: They stand on top of each other.

**`BarChartOrientation`** Which way the bars grow.

- `Vertical` (default): Bars grow upwards.
- `Horizontal`: Bars grow to the right, and the categories go from top to bottom.

**`BarChartSort`** The order of the categories. Bars glide to their new place when it changes.

- `None` (default): As the categories were given.
- `Ascending`: By the total of the visible series, the smallest first.
- `Descending`: By the total of the visible series, the largest first.

**`XYChartLabels`** The texts that charts with axes have in common, for translation. Names in braces are filled in.

- `no_data: SharedString`: Shown in the tooltip where a value is missing, "No data" by default.
- `missing: SharedString`: Spoken in place of a missing value. "no data" by default.
- `data_caption: SharedString`: Names the table that screen readers get in place of the drawing, "{label} data" by default.
- `category: SharedString`: Heads the first column of that table, "Category" by default.
- `total: SharedString`: Stands before the sum in the tooltip, "Total" by default.
- `series: SharedString`: Heads the column with the names of the series where a chart has one, "Series" by default.
- `series_value: SharedString`: Spoken for each series of the inspected category, "{name} {value}" by default.
- `total_value: SharedString`: Spoken after them for the sum, "Total {value}" by default.

**`BarChartLabels`** The chart's texts, for translation. Names in braces are filled in.

- `label: SharedString`: Names the chart when it has no `aria_label`, "Bar chart" by default.
- `inspect: SharedString`: Name of the plot for screen readers, "{label}: inspect categories" by default.
- `chart: XYChartLabels`: Texts of the tooltip, the legend and the table for screen readers.

</details>

## Bump Chart

Ranks over time.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/bump-chart.still.webp" width="640" alt="Bump Chart, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/bump-chart.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/bump-chart.webp) · `beui::bump_chart` · feature `bump-chart` · difference 0.42, at worst 1.58

```rust
use beui::{
    bump_chart::{BumpChart, BumpChartSeries},
    prelude::*,
};
let series = [
    BumpChartSeries::new("studio", "Studio", [2, 1, 1]),
    BumpChartSeries::new("canvas", "Canvas", [1, 2, 2]),
];
BumpChart::new("ranks", series, ["Apr", "May", "Jun"]).aria_label("Product rankings");
```

<details><summary>All options</summary>

**`BumpChart`** Ranks over time as lines that cross when one passes another. Pointing at a line, a dot or the
legend brings one out, and clicking pins it until it is clicked again or Escape is pressed.

It has a `BumpChartPlot` and a `BumpChartLegend`, unless it is given children.

Takes GPUI's style methods and children.

- `BumpChart::new(id: impl Into<ElementId>, series: impl IntoIterator<Item = BumpChartSeries>, periods: impl IntoIterator<Item = P>) where P: Into<SharedString>`: The ranks of `series` go with `periods` by their order.
- `.active(Option<impl Into<SharedString>>)`: Makes the pinned series controlled.
- `.default_active(impl Into<SharedString>)`: The series that is pinned at first.
- `.on_active_change(impl Fn(Option<&SharedString>, &mut Window, &mut App))`: Called with the id of the series that is now pinned.
- `.aria_label(impl Into<SharedString>)`: Names the chart for assistive technology.
- `.labels(BumpChartLabels)`: Replaces every text of the chart, for translation. For its name alone, `aria_label` is enough and wins over the one in here.

**`BumpChartLegend`** The series of a bump chart, which can be pinned here. Goes inside a
`BumpChart`.

Takes GPUI's style methods.

- `BumpChartLegend::new()`: Needs no data of its own: it lists the series of the `BumpChart` around it, and panics when it is drawn outside of one.

**`BumpChartPlot`** The ranks of a bump chart. It scrolls when it is narrower than what it shows. Goes inside a
`BumpChart`.

Takes GPUI's style methods.

- `BumpChartPlot::new()`: Needs no data of its own: it draws the ranks of the `BumpChart` around it, and panics when it is drawn outside of one.

**`BumpChartSeries`** One line of a bump chart.

- `id: SharedString`: Tells it apart from the others. Keep it when the ranks change, and the line moves to them.
- `name: SharedString`: Shown at the end of the line, where more than 12 characters are cut to 11 and an ellipsis, in the legend and in the tooltips.
- `ranks: Vec<Option<u32>>`: One for each period, from 1 for the best. `None` leaves a gap in the line.
- `color: Option<Hsla>`: One of six colors in turn by default.
- `BumpChartSeries::new(id: impl Into<SharedString>, name: impl Into<SharedString>, ranks: impl IntoIterator<Item = R>) where R: Into<Option<u32>>`: A line through `ranks`, one for each period of the chart in the same order, from 1 for the best. `None` and 0 leave a gap, ranks past the last period are ignored, and of series with the same `id` only the first shows.
- `.color(impl Into<Hsla>)`: Colors the line, its dots and its name. By default it is one of six colors, by the place of the series in the chart.

**`BumpChartLabels`** The chart's texts, for translation. Names in braces are filled in.

- `label: SharedString`: Names the chart when it has no `aria_label`. "Rankings over time" by default.
- `empty: SharedString`: Shown in place of the plot while there are no periods or no ranks, "No rankings yet" by default.
- `plot: SharedString`: Name of the scrollable plot for screen readers, "{label} plot, scroll horizontally for more periods" by default.
- `description: SharedString`: Read by screen readers after the chart's name, to explain how to read the lines. The default says that the best rank is at the top and that the legend highlights and pins.
- `caption: SharedString`: Name of the table of ranks that only screen readers find, "{label}: exact ranks" by default.
- `series: SharedString`: Heading of the names in the screen readers' table, "Series" by default.
- `no_data: SharedString`: Read in the screen readers' table for a period without a rank, "No data" by default.
- `highlight: SharedString`: Name of a legend entry for screen readers, "Highlight {name}" by default. The change follows it.
- `change_unavailable: SharedString`: Read after a legend entry's name when its first or last period has no rank, "Change unavailable" by default.
- `unchanged: SharedString`: Read after a legend entry's name when the first and last rank are the same, "Unchanged" by default.
- `no_previous: SharedString`: In a dot's tooltip when the period before has no rank or there is none, "No previous rank" by default.
- `no_change: SharedString`: In a dot's tooltip when the rank is that of the period before, "No change" by default.
- `up_one: SharedString`: A rise by one, in a dot's tooltip and for screen readers in the legend, "Up 1 place" by default.
- `up: SharedString`: A rise by more than one, in the same places, "Up {count} places" by default.
- `down_one: SharedString`: A fall by one, in a dot's tooltip and for screen readers in the legend, "Down 1 place" by default.
- `down: SharedString`: A fall by more than one, in the same places, "Down {count} places" by default.
- `previously: SharedString`: Last line of a dot's tooltip, "Previously #{rank} in {period}" by default. Left out when the period before has no rank.
- `point: SharedString`: Name of a dot for screen readers, "{name}, {period}: rank {rank}" by default.

</details>

## Candlestick Chart

Prices as candles, with volume.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/candlestick-chart.still.webp" width="640" alt="Candlestick Chart, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/candlestick-chart.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/candlestick-chart.webp) · `beui::candlestick_chart` · feature `candlestick-chart` · difference 0.28, at worst 0.33

```rust
use beui::{
    candlestick_chart::{Candle, CandlestickChart},
    prelude::*,
};
let candles: Vec<Candle> = Vec::new();
CandlestickChart::new("eth", candles)
    .last_price(2391.5)
    .format_price(|price| format!("${price:.2}"));
```

> Candlestick Chart and Price Target Fan scale to cheap prices and small volumes. beUI pads its scales by at least 0.0001 and 0.5, which flattens a coin at 0.00000123 or a stock under a few dollars, against its own comment.

<details><summary>All options</summary>

**`CandlestickChart`** Candles with their volume, a line at the last price, and a crosshair with a readout. Candles
move to new prices as trades come in.

Without children it is a `CandlestickChartLegend` above a `CandlestickChartPlot`. Give it
these parts as children to arrange them otherwise. Tab reaches the plot, where the arrow keys
move the crosshair and Escape hides it.

Takes GPUI's style methods and children.

- `CandlestickChart::new(id: impl Into<ElementId>, candles: impl Into<Rc<[Candle]>>)`: `candles` from the oldest to the newest. A candle whose prices are `f64::NAN` leaves a gap. Where there are more than pixels, those that share one are drawn as one candle.
- `.last_price(impl Into<Option<f64>>)`: Draws a dashed line and a tag at this price, usually that of the last trade.
- `.active(Option<impl Into<SharedString>>)`: Makes the crosshair controlled, by the id of its candle, so that it stays on that candle as new ones arrive. `None` hides it.
- `.default_active(impl Into<SharedString>)`: The candle that has the crosshair at first.
- `.on_active_change(impl Fn(Option<&SharedString>, &mut Window, &mut App))`: Called with the id of the candle that now has the crosshair, or `None` as it leaves.
- `.format_price(impl Fn(f64) -> S) where S: Into<SharedString>`: Writes prices, with up to two decimals by default. What costs less than a cent needs more.
- `.format_volume(impl Fn(f64) -> S) where S: Into<SharedString>`: Writes the volume in the readout, like 1.2K by default.
- `.aria_label(impl Into<SharedString>)`: Names the chart for assistive technology.
- `.labels(CandlestickChartLabels)`: Replaces every text of the chart, for translation. For its name alone, `aria_label` is enough and wins over the one in here.

**`CandlestickChartLegend`** The prices and the volume of the candle with the crosshair, or of the latest one. Goes inside a
`CandlestickChart`.

Takes GPUI's style methods.

- `CandlestickChartLegend::new()`: Needs no data of its own: it reads out the `CandlestickChart` around it, and panics when it is drawn outside of one. Without candles it is empty.
- `.content(impl FnOnce(&Candle, f64, &mut Window, &mut App) -> E) where E: IntoElement`: Draws the readout yourself, from the candle and its change from open to close in percent. The styles of the legend and its text for screen readers don't apply then.

**`CandlestickChartPlot`** The candles, their volume and the price axis. Goes inside a
`CandlestickChart`.

Takes GPUI's style methods.

- `CandlestickChartPlot::new()`: Needs no data of its own: it draws the candles of the `CandlestickChart` around it, and panics when it is drawn outside of one.
- `.height(impl Into<Pixels>)`: Height of the candles and their volume together, 320px by default.

**`Candle`** The prices of one period.

- `id: SharedString`: Keep it when the candle's prices change, such as the time it opened.
- `label: SharedString`: Its name in the readout, such as "14:05".
- `open: f64`: The first price of the period. A price that isn't finite, here or in the other three, leaves a gap in place of the candle.
- `high: f64`: The highest price of the period, where the thin line ends at the top. It isn't checked against the other prices.
- `low: f64`: The lowest price of the period, where the thin line ends at the bottom. It isn't checked against the other prices.
- `close: f64`: The candle is green when this is no lower than `open`.
- `volume: f64`: How much was traded, drawn as a bar along the bottom.
- `Candle::new(id: impl Into<SharedString>, label: impl Into<SharedString>, [open, high, low, close]: [f64; 4])`: The prices in their usual order.
- `.volume(f64)`: How much was traded in the period, 0 by default. The bar's height is relative to the highest volume in the chart.

**`CandlestickChartLabels`** The chart's texts, for translation. Names in braces are filled in.

- `label: SharedString`: Names the chart unless it has an `aria_label`. "Candlestick chart" by default.
- `candle: SharedString`: Read by screen readers before the candle's label in the readout, "Candle" by default.
- `open: SharedString`: Before the opening price in the readout, "O" by default.
- `high: SharedString`: Before the highest price in the readout, "H" by default.
- `low: SharedString`: Before the lowest price in the readout, "L" by default.
- `close: SharedString`: Before the closing price in the readout, "C" by default.
- `volume: SharedString`: Before the volume in the readout, "Vol" by default.
- `value_text: SharedString`: What a screen reader says of a candle. "{label}: open {open}, high {high}, low {low}, close {close}" by default.

</details>

## Composition Chart

Shares of a whole over time, as bars or areas.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/composition-chart.still.webp" width="640" alt="Composition Chart, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/composition-chart.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/composition-chart.webp) · `beui::composition_chart` · feature `composition-chart` · difference 0.35, at worst 0.78

```rust
use beui::{
    composition_chart::{CompositionChart, CompositionSeries},
    prelude::*,
};
CompositionChart::new(
    "channels",
    [
        CompositionSeries::new("direct", "Direct", rgb(0x38bdf8), [24., 31.]),
        CompositionSeries::new("email", "Email", rgb(0xf472b6), [5., 8.]),
    ],
    ["Aug 1", "Aug 2"],
)
.aria_label("Acquisition channels");
```

<details><summary>All options</summary>

**`CompositionChart`** How the parts of a whole change over time, always stacked to 100%.

A period where a value is missing or invalid, or all are zero, shows as a gap. Without children
it is a `CompositionChartPlot` and a `CompositionChartLegend`; give it these parts as
children to arrange them otherwise. Tab reaches the plot, whose periods the arrow keys walk
through, and then each part in the legend.

Takes GPUI's style methods and children.

- `CompositionChart::new(id: impl Into<ElementId>, series: impl IntoIterator<Item = CompositionSeries>, periods: impl IntoIterator<Item = P>) where P: Into<SharedString>`: `series` from the bottom up, and the names of the `periods` in their order. Of those with the same id or name only the first one shows.
- `.view(CompositionChartView)`: Whether the shares are stacked bars or bands, `CompositionChartView::Bar` by default.
- `.period(impl Into<SharedString>)`: Makes the inspected period controlled.
- `.default_period(impl Into<SharedString>)`: The period that is inspected at first, the last one unless this is set.
- `.on_period_change(impl Fn(&SharedString, &mut Window, &mut App))`: Called with the period that is now inspected.
- `.format_value(impl Fn(f64) -> S) where S: Into<SharedString>`: Writes the values in the tooltip.
- `.aria_label(impl Into<SharedString>)`: Names the chart for assistive technology.
- `.labels(CompositionChartLabels)`: Replaces every text of the chart, for translation. For its name alone, `aria_label` is enough and wins over the one in here.

**`CompositionChartLegend`** Names the parts of a composition chart with their shares in the inspected period. Pointing at
one or focusing it makes it stand out, a click keeps it so, and Escape lets go of it. Goes
inside a `CompositionChart`.

It has two, three or six columns, depending on its width.

Takes GPUI's style methods.

- `CompositionChartLegend::new()`: Needs no data of its own: it lists the series of the `CompositionChart` around it, and panics when it is drawn outside of one.

**`CompositionChartPlot`** The shares of a composition chart and their tooltip. Goes inside a
`CompositionChart`.

Takes GPUI's style methods.

- `CompositionChartPlot::new()`: Needs no data of its own: it draws the `CompositionChart` around it, and panics when it is drawn outside of one.

**`CompositionSeries`** One part of the whole.

- `id: SharedString`: Tells the part from the others. Of parts with the same id only the first one shows.
- `name: SharedString`: Its name in the legend and the tooltip.
- `color: Hsla`: Fills its share of the plot, and marks it in the legend and the tooltip.
- `values: Vec<Option<f64>>`: One for each period. A missing, negative or infinite one leaves a gap in the whole chart.
- `CompositionSeries::new(id: impl Into<SharedString>, name: impl Into<SharedString>, color: impl Into<Hsla>, values: impl IntoIterator<Item = V>) where V: Into<Option<f64>>`: One part of the whole, with one of `values` for each period of the chart in the same order. They can be in any unit, since the chart turns them into shares. Values past the last period are ignored.

**`CompositionChartView`** How the shares are drawn.

- `Bar` (default): A stack for each period.
- `Area`: One band for each part.

**`CompositionChartLabels`** The chart's texts, for translation. Names in braces are filled in.

- `label: SharedString`: Names the chart unless it has an `aria_label`. "Composition over time" by default.
- `empty: SharedString`: Shown in place of the plot while there are no periods or no series, "No composition data" by default.
- `no_data: SharedString`: Shown above the plot after the name of a period that is a gap, "No data" by default.
- `inspect: SharedString`: Name of the plot for screen readers, which use it like a slider, "Inspect period" by default.
- `highlight: SharedString`: Name of a legend entry for screen readers, "Highlight {name}" by default.
- `missing_value: SharedString`: Read by screen readers after a legend entry's name while the inspected period is a gap, "Missing value" by default.
- `incomplete: SharedString`: The tooltip of a period that is a gap, "No complete data for this period." by default. Screen readers read it as the plot's value.

</details>

## Donut Chart

Shares as a ring.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/donut-chart.still.webp" width="640" alt="Donut Chart, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/donut-chart.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/donut-chart.webp) · `beui::donut_chart` · feature `donut-chart` · difference 0.21, at worst 0.60

```rust
use beui::{
    donut_chart::{DonutChart, DonutSegment},
    format::NumberFormat,
    prelude::*,
};
DonutChart::new(
    "revenue",
    [
        DonutSegment::new("team", "Team", rgb(0x2563eb), 42_900.),
        DonutSegment::new("starter", "Starter", rgb(0xfbbf24), 18_400.),
    ],
)
.format_value(|value| NumberFormat::new().currency("$").decimals(0).format(value))
.aria_label("Monthly revenue by plan");
```

<details><summary>All options</summary>

**`DonutChart`** A ring of rounded segments with a linked readout in its center and a legend.

Without children it is a `DonutChartPlot` around a `DonutChartCenter`, and a
`DonutChartLegend`. Give it these parts as children to arrange them otherwise, among anything
else. Pointing at a segment, or at its row in the legend, focuses it everywhere. Tab reaches
the rows, and the up and down arrows move between them. A share too small for its round ends is
drawn as a dot.

Ring and legend stand side by side as soon as the window, not the chart, is 640 pixels wide. In a
narrow card put them below each other with the parts, or long names and numbers overlap.

Takes GPUI's style methods and children.

- `DonutChart::new(id: impl Into<ElementId>, segments: impl IntoIterator<Item = DonutSegment>)`: `segments` clockwise from the top. Those without a positive value are left out.
- `.thickness(f32)`: How thick the ring is, 22 by default, where the whole chart is 200 wide.
- `.gap(f32)`: Degrees of empty space between neighbours, 3 by default.
- `.active(Option<impl Into<SharedString>>)`: Makes the focused segment controlled: the one with this id, or none for `None`. Change it in `on_active_change`, or pointing does nothing.
- `.default_active(impl Into<SharedString>)`: Id of the segment that is focused until the user points at another.
- `.on_active_change(impl Fn(Option<&SharedString>, &mut Window, &mut App))`: Called with the id of the segment that the pointer or the keyboard focuses, and with `None` when it leaves.
- `.on_select(impl Fn(&SharedString, &mut Window, &mut App))`: Called with the id of a segment when its row in the legend is pressed. Pressing the ring does nothing. To mark the row, pass the id to `selected`.
- `.selected(Option<impl Into<SharedString>>)`: Id of the segment whose row in the legend has a border, none by default. The chart doesn't change it itself.
- `.format_value(impl Fn(f64) -> S) where S: Into<SharedString>`: Writes values in the center and the legend. With commas and up to three decimals by default.
- `.aria_label(impl Into<SharedString>)`: Names the chart for screen readers, in place of the one in `labels`.
- `.labels(DonutChartLabels)`: Replaces the chart's own texts, which are in English by default.

**`DonutChartCenter`** The value of the focused segment of a donut chart, or the total of all. Goes inside a
`DonutChartPlot`.

Takes GPUI's style methods.

- `DonutChartCenter::new()`: Shows the total with a caption, or the focused segment's value, name and share. Panics when it is drawn outside a `DonutChart`.
- `.total_label(impl Into<SharedString>)`: Caption under the total, in place of `DonutChartLabels::total`.
- `.content(impl FnOnce(Option<&DonutPlacedSegment>, f64, &mut Window, &mut App) -> E) where E: IntoElement`: Draws this in place of the value and its caption. It gets the focused segment, or `None`, and the total.

**`DonutChartLegend`** A row with a bar for each segment of a donut chart. Goes inside a
`DonutChart`.

Takes GPUI's style methods.

- `DonutChartLegend::new()`: Rows with the name, share and value of each segment over a bar. Panics when it is drawn outside a `DonutChart`.
- `.detail(impl Fn(&DonutPlacedSegment, &mut Window, &mut App) -> E) where E: IntoElement`: Another line under each name, such as terms or a note.
- `.value(impl Fn(&DonutPlacedSegment, &mut Window, &mut App) -> E) where E: IntoElement`: What ends each row, in place of the share and the value.

**`DonutChartPlot`** The ring of a donut chart. Its children, usually a
`DonutChartCenter`, show in its middle. Goes inside a
`DonutChart`.

Takes GPUI's style methods and children.

- `DonutChartPlot::new()`: Only the ring: add a `DonutChartCenter` as a child for the readout. Panics when it is drawn outside a `DonutChart`.

**`DonutPlacedSegment`** A segment and its share. Reads like the `DonutSegment` it was made from.

- `share: f64`: Its part of the total, from 0 to 1.

**`DonutSegment`** One slice of the ring.

- `id: SharedString`: Unique, and the same whenever its value changes.
- `name: SharedString`: Its name in the legend, and in the center while it is focused.
- `color: Hsla`: Color of its arc, and of its dot and bar in the legend.
- `value: f64`: Its size, in any unit: the ring shows its part of the total. One that isn't positive and finite is left out.
- `DonutSegment::new(id: impl Into<SharedString>, name: impl Into<SharedString>, color: impl Into<Hsla>, value: f64)`: `id` is unique in the chart and stays the same when the value changes. `name` is shown, and `value` is in any unit.

**`DonutChartLabels`** The chart's texts, for translation.

- `label: SharedString`: Names the chart for screen readers unless it has an `aria_label`, "Donut chart" by default.
- `total: SharedString`: Caption under the total in the center while no segment is focused, "Total" by default.

</details>

## Dot Histogram

One dot for each event, by value and then by year.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/dot-histogram.still.webp" width="640" alt="Dot Histogram, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/dot-histogram.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/dot-histogram.webp) · `beui::dot_histogram` · feature `dot-histogram` · difference 0.24, at worst 1.26

```rust
use beui::{
    dot_histogram::{DotHistogram, DotHistogramPoint},
    prelude::*,
};
use jiff::civil::date;
let days = vec![
    DotHistogramPoint::new(0.4, date(2024, 3, 1)),
    DotHistogramPoint::new(-1.2, date(2025, 8, 9)),
];
DotHistogram::new("moves", days)
    .title("Daily moves")
    .unit("days");
```

> Dot Histogram: the card stays at the hovered column on the first hover. beUI's own card springs away to the corner until another column is hovered, against its own comment; seen in plain Chrome by the charts agent.

<details><summary>All options</summary>

**`DotHistogram`** Every event as one dot, piled up by value. Drag across the pile to select a range, and the
selected dots fly into a timeline by year.

Tab reaches both edges of the range, which the arrow keys move and Escape clears.

Takes GPUI's style methods.

- `DotHistogram::new(id: impl Into<ElementId>, data: impl Into<Rc<[DotHistogramPoint]>>)`: `data` in any order. Pass a clone of one `Rc` rather than a new `Vec` on every render, and the chart needn't compare the points to see that they are the same.
- `.title(impl Into<SharedString>)`: Heading above the plot, none by default. It doesn't name the chart for screen readers: see `aria_label`.
- `.aria_label(impl Into<SharedString>)`: Names the chart for screen readers, "Dot histogram" by default.
- `.unit(impl Into<SharedString>)`: The plural noun for a point, shown after counts. "points" by default.
- `.bins(usize)`: About how many columns to make: 48 by default, changed so that each spans a round step.
- `.domain(low: f64, high: f64)`: Fixes the ends of the axis. By default it leaves out the farthest half percent on each side and rounds outwards. Outliers join the columns at the ends.
- `.brush(DotHistogramBrush)`: What dragging across the dots selects, from where the drag starts to where it ends by default.
- `.color(impl Into<Hsla>)`: The color of selected dots, red by default.
- `.format_value(impl Fn(f64) -> S) where S: Into<SharedString>`: Writes values on the axis, in ranges and in the average. Up to two decimals by default.
- `.auto_release(bool)`: Whether a new selection flies to the timeline as soon as its drag ends, as it does by default. One that is adjusted waits for the button.
- `.on_selection_change(impl Fn(Option<&DotHistogramRange>, &mut Window, &mut App))`: Called with the selected range as it changes, and with `None` when it is cleared.
- `.plot_height(impl Into<Pixels>)`: The height of the plot, 288px by default.
- `.labels(DotHistogramLabels)`: Replaces the chart's own texts, which are in English by default.

**`DotHistogramPoint`** One event, such as one trading day.

- `value: f64`: Places it on the x axis, such as a daily change in percent. Points without a finite value are skipped.
- `date: DateTime`: When it happened. The timeline stacks points by its year.
- `DotHistogramPoint::new(value: f64, date: impl Into<DateTime>)`: `value` places the dot in a column, and the timeline goes by the year of `date`.

**`DotHistogramRange`** A selected range of values.

- `low: f64`: Its lower edge. The start of the axis when it includes the lowest column, which also holds every value below.
- `high: f64`: Its upper edge. The end of the axis when it includes the highest column, which also holds every value above.
- `count: usize`: How many points it holds.

**`DotHistogramBrush`** What a new drag selects. Either edge can be moved afterwards.

- `Range` (default): From where the drag starts to where it ends.
- `Below`: From the lowest value up to the pointer.

**`DotHistogramLabels`** The chart's texts, for translation. Names in braces are filled in.

- `empty: SharedString`: Shown in place of the chart when it has no points, "No data" by default.
- `hint: SharedString`: Hint for `DotHistogramBrush::Below` under the title while nothing is selected, "Drag across the pile to take everything this low or lower" by default.
- `hint_range: SharedString`: Hint for `DotHistogramBrush::Range` under the title while nothing is selected, "Drag across the dots to pick a range" by default.
- `hint_adjust: SharedString`: Shown under the title while a selection is on the pile, "Drag an edge or the whole box to change it" by default.
- `clear: SharedString`: Tooltip and name of the button that clears the selection, "Clear selection" by default.
- `answer: SharedString`: Shown under the title while the timeline is open, "About {perYear} a year, {count} {unit} in all" by default.
- `answer_rare: SharedString`: Shown under the title for less than one dot a year, "About once every {years} years, {count} {unit} in all" by default.
- `show_timeline: SharedString`: Text of the button that sends the selected dots to the timeline, "Show by year" by default.
- `put_back: SharedString`: Text of the button that closes the timeline, "Put back" by default.
- `all: SharedString`: Value of the figure "How often" while nothing is selected, "All" by default.
- `below: SharedString`: Writes a range that starts at the lowest column, "Below {value}" by default.
- `above: SharedString`: Writes a range that ends at the highest column, "Above {value}" by default.
- `between: SharedString`: Writes a range that touches neither end of the axis, "{low} to {high}" by default.
- `everything: SharedString`: Writes a range over the whole axis, "Every value" by default.
- `range_chip: SharedString`: Text on the selection's own label, "{range} · {count} {unit}" by default.
- `count_share: SharedString`: Second line of the card at the column under the pointer, "{count} {unit} · {share}" by default.
- `count: SharedString`: Name of the first figure below the plot, how many dots are selected or there are. "Count" by default.
- `often: SharedString`: Name of the second figure below the plot, the selected part of all dots. "How often" by default.
- `often_value: SharedString`: Value of the figure "How often" for less than half of the dots, "1 in {n}" by default. From half on it is a percentage.
- `average: SharedString`: Name of the third figure below the plot, "Average" by default.
- `peak: SharedString`: Name of the fourth figure while there is a selection, "Busiest year" by default.
- `peak_value: SharedString`: Value of the figure for the busiest year, "{year} · {count}" by default.
- `span: SharedString`: Name of the fourth figure while nothing is selected, "Years" by default.
- `span_value: SharedString`: First and last year of the data, as the value of `span`. "{from} to {to}" by default.
- `range_start: SharedString`: Name of the lower edge of the selection for screen readers, "{label}: range start" by default. `{label}` is the chart's `aria_label`.
- `range_end: SharedString`: Name of the upper edge of the selection for screen readers, "{label}: range end" by default.
- `caption: SharedString`: Name of the table of all columns that only screen readers get, "{label} data" by default.
- `range_header: SharedString`: Header over the ranges in the table for screen readers, "Range" by default. It isn't read out at present, as each row starts with its range.
- `count_header: SharedString`: Read out before the count in each row of the table for screen readers, "Count" by default.

</details>

## Funnel Chart

How many are left after each step.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/funnel-chart.still.webp" width="640" alt="Funnel Chart, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/funnel-chart.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/funnel-chart.webp) · `beui::funnel_chart` · feature `funnel-chart` · difference 0.36, at worst 8.36

```rust
use beui::{
    funnel_chart::{FunnelChart, FunnelStage},
    prelude::*,
};
FunnelChart::new(
    "signups",
    [
        FunnelStage::new("visit", "Visitors", 24_000.),
        FunnelStage::new("signup", "Signed up", 15_600.),
    ],
)
.unit("users");
```

<details><summary>All options</summary>

**`FunnelChart`** How many are left at each stage, as a shape that narrows.

Without children it is a `FunnelChartPlot` and a `FunnelChartSummary`; give it these parts
as children to arrange them otherwise. Pointing at a stage, or reaching it with Tab, says how it
compares to the one before and to the first.

Takes GPUI's style methods and children.

- `FunnelChart::new(id: impl Into<ElementId>, stages: impl IntoIterator<Item = FunnelStage>)`: `stages` in their order. Those with a negative or infinite count, or an id that came before, are left out.
- `.direction(FunnelChartDirection)`: Which way it narrows, from top to bottom by default.
- `.unit(impl Into<SharedString>)`: The noun after a count, "people" by default.
- `.aria_label(impl Into<SharedString>)`: Names the chart for screen readers, in place of the one in `labels`.
- `.format_value(impl Fn(f64) -> S) where S: Into<SharedString>`: Writes counts in the plot, its tooltips and the summary. With commas and up to two decimals by default.
- `.labels(FunnelChartLabels)`: Replaces the chart's own texts, which are in English by default.

**`FunnelChartPlot`** The stages of a funnel chart with their tooltips, and a line that names them. Goes inside a
`FunnelChart`. It scrolls sideways where there is too little room.

Takes GPUI's style methods.

- `FunnelChartPlot::new()`: 300px high when it narrows to the right, else 72px for each stage and 320px at least. Panics when it is drawn outside a `FunnelChart`.

**`FunnelChartSummary`** The first and the last count of a funnel, and the conversion between them. Goes inside a
`FunnelChart`.

Takes GPUI's style methods.

- `FunnelChartSummary::new()`: A line across the chart, or nothing when there are no stages. Panics when it is drawn outside a `FunnelChart`.

**`FunnelStage`** One step of the funnel.

- `id: SharedString`: Unique, and the same whenever the count changes.
- `label: SharedString`: Its name in the tooltip and in the line below the plot.
- `value: f64`: How many reached it. A stage with a negative or infinite count is left out.
- `color: Option<Hsla>`: Color of its part of the funnel. Without it, one of five from blue to teal by its place.
- `FunnelStage::new(id: impl Into<SharedString>, label: impl Into<SharedString>, value: f64)`: `id` is unique in the chart, `label` is shown, and `value` is how many reached the stage.
- `.color(impl Into<Hsla>)`: Color of its part of the funnel, one of five from blue to teal by default.

**`FunnelChartDirection`** Which way a funnel narrows.

- `Vertical` (default): From top to bottom.
- `Horizontal`: From left to right.

**`FunnelChartLabels`** The chart's texts, for translation. Names in braces are filled in.

- `label: SharedString`: Names the chart for screen readers unless it has an `aria_label`, "Conversion funnel" by default.
- `unit: SharedString`: Follows counts unless the chart has a `unit`, "people" by default.
- `empty: SharedString`: Shown in place of the plot when there are no stages, "No funnel data" by default.
- `stages: SharedString`: Name of the list of stages for screen readers, "Funnel stages" by default.
- `from_previous: SharedString`: In the tooltip of every stage but the first, "{percent} from previous stage" by default.
- `gained: SharedString`: In the tooltip of a stage with more than the one before it, "{value} gained" by default.
- `dropped: SharedString`: In the tooltip of a stage with less than the one before it or as much, "{value} dropped" by default.
- `of_start: SharedString`: Last line of a stage's tooltip, "{percent} of starting total" by default.
- `stage: SharedString`: Read out by screen readers for a stage, "{stage}: {value} {unit}, {percent} of starting total" by default.
- `range: SharedString`: First and last count, at the left of the summary. "{first} → {last} {unit}" by default.
- `overall: SharedString`: Before the conversion from first to last stage, at the right of the summary. "Overall conversion" by default.

</details>

## Heat Calendar

A year of days, colored by activity.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/heat-calendar.still.webp" width="640" alt="Heat Calendar, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/heat-calendar.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/heat-calendar.webp) · `beui::heat_calendar` · feature `heat-calendar` · difference 0.10, at worst 1.14

```rust
use beui::heat_calendar::HeatCalendar;
HeatCalendar::new("activity", [vec![0.2, 0.9, 0.], vec![0.5, 1., 0.4]])
    .weeks(2)
    .max_count(20.)
    .unit("ships")
    .end_date(jiff::civil::date(2026, 10, 7));
```

> Heat Calendar keeps its tooltip when a range is locked. beUI's fades in and counts again, against its own comment that the number stays.

<details><summary>All options</summary>

**`HeatCalendar`** Weeks of activity in strengths of one color, a column for each week.

Pointing at a day tells its count. A click anchors a range there, which then follows the pointer
and adds up its days, a second click ends it, and a third one or Escape clears it. Tab reaches
every day.

Without children it is a `HeatCalendarGrid` with a `HeatCalendarTooltip`, and a
`HeatCalendarLegend`. Give it these parts as children to arrange them otherwise, among
anything else.

Takes GPUI's style methods and children.

- `HeatCalendar::new(id: impl Into<ElementId>, values: impl IntoIterator<Item = Vec<f32>>)`: `values` from 0 to 1, for each week from the oldest one and in it for each day from Monday. Missing ones are 0.
- `.unit(impl Into<SharedString>)`: The noun after every count, "commits" by default.
- `.weeks(usize)`: The number of columns, 16 by default.
- `.max_count(f64)`: The count that a value of 1 stands for, 14 by default.
- `.end_date(Date)`: The last day, by default today in UTC.
- `.color(impl Into<Hsla>)`: The color at full strength, the theme's accent by default.
- `.selection(Option<HeatCalendarSelection>)`: Makes the selection controlled: this day or range, or `None` for none. One with a day outside the calendar doesn't show.
- `.default_selection(HeatCalendarSelection)`: What is selected at first. One with a day outside the calendar is dropped.
- `.on_selection_change(impl Fn(Option<HeatCalendarSelection>, &mut Window, &mut App))`: Called with the new selection, or `None` when it is cleared.
- `.format_date(impl Fn(Date, HeatCalendarDateStyle) -> S) where S: Into<SharedString>`: Writes every date. They are in English by default, whatever the user's language.
- `.labels(HeatCalendarLabels)`: Replaces the chart's own texts, which are in English by default. Dates come from `format_date`.

**`HeatCalendarGrid`** The days of a heat calendar. Its children, usually a
`HeatCalendarTooltip`, are placed on top. Goes inside a
`HeatCalendar`.

Takes GPUI's style methods and children.

- `HeatCalendarGrid::new()`: Only the days and the names of the months: the tooltip is a child of it. Panics when it is drawn outside a `HeatCalendar`.

**`HeatCalendarLegend`** The first and the last day of a heat calendar, and its levels, which filter the grid when they
are pointed at. Goes inside a `HeatCalendar`.

Takes GPUI's style methods.

- `HeatCalendarLegend::new()`: The first and last date at the left and the five colors at the right. Panics when it is drawn outside a `HeatCalendar`.

**`HeatCalendarTooltip`** Tells the count of a heat calendar's day, or the total of the selected range. Goes inside a
`HeatCalendar`.

Takes GPUI's style methods.

- `HeatCalendarTooltip::new()`: Shows the count and the date. Goes inside a `HeatCalendarGrid`, and panics when it is drawn outside a `HeatCalendar`.
- `.content(impl FnOnce(HeatCalendarTooltipData, &mut Window, &mut App) -> E) where E: IntoElement`: What it shows in place of the count and the date.

**`HeatCalendarCell`** A day in the grid.

- `week: usize`: The column, 0 for the oldest week.
- `day: usize`: The row, 0 for Monday.
- `HeatCalendarCell::new(week: usize, day: usize)`: `week` is the column, 0 for the oldest one, and `day` the row, 0 for Monday.

**`HeatCalendarSelection`** A selected day, or the days between two.

- `start: HeatCalendarCell`: The day that was clicked first.
- `end: Option<HeatCalendarCell>`: The day that was clicked second, before or after `start`.
- `HeatCalendarSelection::new(start: HeatCalendarCell)`: A range that starts at `start` and is still open: it follows the pointer until a click ends it.
- `.end(HeatCalendarCell)`: Ends the range at this day, which may be before its start.

**`HeatCalendarTooltipData`** The day or range that a heat calendar's tooltip is about.

- `date: Date`: The day that the tooltip hangs from.
- `count: f64`: That day's count.
- `total: f64`: The count of the whole range, 0 without one.
- `start_date: Date`: First day of the range, the same as `date` without one.
- `end_date: Date`: Last day of the range, the same as `date` without one. An open range reaches to the day under the pointer.
- `days: usize`: How many days the range has, 1 without one.

**`HeatCalendarDateStyle`** How much of a date a heat calendar writes.

- `Month`: The month above its first column: "Oct".
- `Short`: An end of a range: "Oct 7".
- `Long`: A day in the tooltip and for assistive technology: "Wed, Oct 7".

**`HeatCalendarLabels`** The chart's texts, for translation. Names in braces are filled in.

- `unit: SharedString`: Follows every count unless there is a `unit`, "commits" by default.
- `cell: SharedString`: Read out by screen readers for a day, "{count} {unit} on {date}" by default.
- `range: SharedString`: First and last date, in the legend and in the tooltip of a range. "{start} – {end}" by default.
- `days: SharedString`: Length of a range in its tooltip, "{days} days" by default.
- `less: SharedString`: Before the faintest color in the legend, "less" by default.
- `more: SharedString`: After the strongest color in the legend, "more" by default.
- `level: SharedString`: Read out by screen readers for a color in the legend, "Show activity level {level}" by default. `{level}` goes from 0 to 4.

</details>

## Line Chart

Lines or areas over categories.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/line-chart.still.webp" width="640" alt="Line Chart, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/line-chart.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/line-chart.webp) · `beui::line_chart` · feature `line-chart` · difference 0.59, at worst 0.76

```rust
use beui::{
    line_chart::{LineChart, LineChartSeries},
    prelude::*,
};
let visits = LineChartSeries::new("visits", "Visits", rgb(0x2563eb), [12., 30., 24.]);
LineChart::new("traffic", [visits], ["Mon", "Tue", "Wed"]).aria_label("Daily visits");
```

<details><summary>All options</summary>

**`LineChart`** Lines or areas over categories, which morph as the data changes. Pointing at the plot, or the
arrow keys, read out one category, and the legend hides lines.

It has a `LineChartPlot`, a `LineChartTooltip` and, for more than one line, a
`LineChartLegend`, unless it is given children.

Takes GPUI's style methods and children.

- `LineChart::new(id: impl Into<ElementId>, series: impl Into<Rc<[LineChartSeries]>>, categories: impl IntoIterator<Item = C>) where C: Into<SharedString>`: The values of `series` go with `categories` by their order. A category is known by its name, so of two with the same one only the first is drawn: times need a date, and an offset where clocks are set back.
- `.variant(LineChartVariant)`: Whether the space below the lines is filled, `LineChartVariant::Line` by default.
- `.curve(LineChartCurve)`: How points are joined, smoothly by default.
- `.domain(low: f64, high: f64)`: Fixes the ends of the value axis, which are round values around the visible lines by default.
- `.active(Option<impl Into<SharedString>>)`: Makes the inspected category controlled, by its name. The crosshair and the tooltip still only show while the plot is pointed at or has focus.
- `.default_active(impl Into<SharedString>)`: Name of the category that the arrow keys start from, the last one by default. The tooltip doesn't show until the plot is pointed at or gets focus.
- `.on_active_change(impl Fn(Option<&SharedString>, &mut Window, &mut App))`: Called with the name of the category that is now inspected. It stays when the pointer leaves, and `None` never comes.
- `.hidden_series(impl IntoIterator<Item = S>) where S: Into<SharedString>`: Makes the ids of the lines that the legend hides controlled.
- `.default_hidden_series(impl IntoIterator<Item = S>) where S: Into<SharedString>`: The ids of the lines that are hidden at first.
- `.on_hidden_series_change(impl Fn(&[SharedString], &mut Window, &mut App))`: Called with the ids of all hidden lines when the legend hides or shows one.
- `.format_value(impl Fn(f64) -> S) where S: Into<SharedString>`: Writes values in the tooltip and for assistive technology. Up to two decimals by default.
- `.format_tick(impl Fn(f64) -> S) where S: Into<SharedString>`: Writes values on the axis. Short, as in 1.2K, by default.
- `.aria_label(impl Into<SharedString>)`: Names the chart for screen readers, in place of the one in `labels`.
- `.loading(bool)`: Shows a placeholder in place of the lines, which draw in once this is `false`. Keep the chart mounted meanwhile.
- `.labels(LineChartLabels)`: Replaces the chart's own texts, which are in English by default.

**`LineChartPlot`** The lines of a chart with their axes. Goes inside a `LineChart`.

Takes GPUI's style methods.

- `LineChartPlot::new()`: 288px high with 2px lines, a grid and faded ends. Panics when it is drawn outside a `LineChart`.
- `.height(impl Into<Pixels>)`: Its height without the categories, 288px by default.
- `.stroke_width(impl Into<Pixels>)`: How thick the lines are, 2px by default.
- `.grid(bool)`: Whether lines cross the plot at the values on the axis, as they do by default.
- `.fade_edges(bool)`: Whether lines and areas fade out at the left and right end, as they do by default.

**`LineChartTooltip`** The values of the inspected category, beside its point. Goes inside a
`LineChart`, after its plot.

Takes GPUI's style methods.

- `LineChartTooltip::new()`: Shows the category and the value of each visible line. Panics when it is drawn outside a `LineChart`.
- `.side(LineChartTooltipSide)`: Which side of the point it is on, `LineChartTooltipSide::Auto` by default.
- `.content(impl FnOnce(LineChartTooltipData, &mut Window, &mut App) -> E) where E: IntoElement`: What it shows in place of the category and its values.

**`LineChartLegend`** The lines of a chart, each as a toggle that hides it. The axis rescales to what is left. Goes
inside a `LineChart`.

Takes GPUI's style methods.

- `LineChartLegend::new()`: Needed only for a chart with children of its own. Without them it has a legend for two lines or more. Panics when it is drawn outside a `LineChart`.

**`LineChartSeries`** One line, or the bars of one color.

- `id: SharedString`: Tells it apart from the others. Keep it when the values change, and the marks move to them.
- `name: SharedString`: What the legend, the tooltip and assistive technology call it.
- `color: Hsla`: The color of its marks, its legend entry and its dot in the tooltip.
- `values: Vec<Option<f64>>`: One for each category. `None` and what isn't a finite number leave a gap.
- `LineChartSeries::new(id: impl Into<SharedString>, name: impl Into<SharedString>, color: impl Into<Hsla>, values: impl IntoIterator<Item = V>) where V: Into<Option<f64>>`: `values` are `f64` or `Option<f64>`, one for each category in order. Other numbers don't convert: write `f64::from(value)`.

**`LineChartTooltipRow`** One series at the inspected category.

- `id: SharedString`: The `id` of the series.
- `name: SharedString`: The `name` of the series.
- `color: Hsla`: The `color` of the series.
- `value: Option<f64>`: `None` where the series has a gap.

**`LineChartTooltipData`** The inspected category, as `LineChartTooltip::content` gets it.

- `category: SharedString`: Name of the inspected category.
- `index: usize`: Its place among the categories, from 0. One that repeats an earlier name isn't counted.
- `rows: Vec<LineChartTooltipRow>`: The visible lines.

**`LineChartCurve`** How the points of a line are joined.

- `Monotone` (default): Smooth, without peaks or troughs that the data doesn't have.
- `Linear`: Straight from point to point.
- `Step`: Level, with a jump halfway between two points.

**`LineChartTooltipSide`** Where a line chart's tooltip goes.

- `Auto` (default): Right of the point, left of it near the right end, and above or below it in a plot that is too narrow for either.
- `Left`: Always left of the point, even where it leaves the plot.
- `Right`: Always right of the point, even where it leaves the plot.

**`LineChartVariant`** Whether a line chart fills the space below its lines.

- `Line` (default): Only the lines. The value axis needn't include zero.
- `Area`: Fills from each line down to zero, with a color that fades out. The value axis includes zero.

**`XYChartLabels`** The texts that charts with axes have in common, for translation. Names in braces are filled in.

- `no_data: SharedString`: Shown in the tooltip where a value is missing, "No data" by default.
- `missing: SharedString`: Spoken in place of a missing value. "no data" by default.
- `data_caption: SharedString`: Names the table that screen readers get in place of the drawing, "{label} data" by default.
- `category: SharedString`: Heads the first column of that table, "Category" by default.
- `total: SharedString`: Stands before the sum in the tooltip, "Total" by default.
- `series: SharedString`: Heads the column with the names of the series where a chart has one, "Series" by default.
- `series_value: SharedString`: Spoken for each series of the inspected category, "{name} {value}" by default.
- `total_value: SharedString`: Spoken after them for the sum, "Total {value}" by default.

**`LineChartLabels`** The chart's texts, for translation. Names in braces are filled in.

- `label: SharedString`: Names the chart for screen readers when it has no `aria_label`, "Line chart" by default.
- `loading: SharedString`: Shown over the placeholder while the chart loads, "Loading data" by default. Nothing shows when it is empty.
- `loading_status: SharedString`: Read out by screen readers while the chart loads if `loading` is empty, "Loading" by default.
- `inspect: SharedString`: Name of the plot for screen readers, where the arrow keys move from category to category. "{label}: inspect values" by default.
- `chart: XYChartLabels`: Texts that other charts with axes have too, such as the one for no data.

</details>

## Liquidity Heatmap

Liquidity by price and time.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/liquidity-heatmap.still.webp" width="640" alt="Liquidity Heatmap, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/liquidity-heatmap.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/liquidity-heatmap.webp) · `beui::liquidity_heatmap` · feature `liquidity-heatmap` · difference 0.87, at worst 2.36

```rust
use beui::{
    liquidity_heatmap::{LiquidityHeatmap, LiquiditySnapshot},
    prelude::*,
};
LiquidityHeatmap::new(
    "depth",
    [
        LiquiditySnapshot::new("1", "14:00", [(246., 120.), (245.5, 800.)]).price(245.7),
        LiquiditySnapshot::new("2", "14:02", [(246., 340.), (245.5, 610.)]).price(245.9),
    ],
)
.unit("SOL");
```

<details><summary>All options</summary>

**`LiquidityHeatmap`** How much waits in the order book at each price over time, brighter where there is more, with a
line at the market's price.

Without children it is a `LiquidityHeatmapPlot` above a `LiquidityHeatmapLegend`. Give it
these parts as children to arrange them otherwise. The cell under the pointer shows its numbers.
Tab reaches the plot, where the arrow keys, Home and End move from cell to cell.

Takes GPUI's style methods and children.

- `LiquidityHeatmap::new(id: impl Into<ElementId>, snapshots: impl Into<Rc<[LiquiditySnapshot]>>)`: `snapshots` from the oldest to the newest, with the same prices in each. Those whose id came before are left out, as are levels with a price that isn't above zero or a negative size.
- `.max_size(f64)`: The size from which cells are brightest. Set it for live data, so that colors keep their meaning. Without it the largest size is brightest.
- `.unit(impl Into<SharedString>)`: What sizes are in, "units" by default.
- `.aria_label(impl Into<SharedString>)`: Names the chart for assistive technology.
- `.format_price(impl Fn(f64) -> S) where S: Into<SharedString>`: Writes prices, with up to two decimals by default.
- `.format_size(impl Fn(f64) -> S) where S: Into<SharedString>`: Writes sizes, like 1.2K by default.
- `.labels(LiquidityHeatmapLabels)`: Replaces the English texts, on screen and for screen readers.

**`LiquidityHeatmapPlot`** The cells with their prices and times. It scrolls sideways where there is too little room. Goes
inside a `LiquidityHeatmap`.

Takes GPUI's style methods.

- `LiquidityHeatmapPlot::new()`: Reads the snapshots from the `LiquidityHeatmap` around it, and panics without one.

**`LiquidityHeatmapLegend`** Which colors stand for which sizes. Goes inside a `LiquidityHeatmap`.

Takes GPUI's style methods.

- `LiquidityHeatmapLegend::new()`: Reads its colors and sizes from the `LiquidityHeatmap` around it, and panics without one.

**`LiquiditySnapshot`** The orders resting in the book at one time.

- `id: SharedString`: Keep it when the snapshot changes, such as the time as a timestamp.
- `label: SharedString`: The time as shown, such as "14:05".
- `levels: Vec<(f64, f64)>`: Pairs of a price and the size resting there. Sizes at equal prices are added up.
- `price: Option<f64>`: What the market paid then, for the line. Without it the line has a gap.
- `LiquiditySnapshot::new(id: impl Into<SharedString>, label: impl Into<SharedString>, levels: impl IntoIterator<Item = (f64, f64)>)`: `levels` are pairs of a price and the size resting there.
- `.price(impl Into<Option<f64>>)`: What the market paid then, for the line.

**`LiquidityHeatmapLabels`** The chart's texts, for translation. Names in braces are filled in.

- `label: SharedString`: Names the chart for screen readers unless it has an `aria_label`. "Liquidity heatmap" by default.
- `unit: SharedString`: Stands after sizes unless the chart has a `unit`. "units" by default.
- `empty: SharedString`: Shown in place of the plot while no snapshot has a valid level. "No liquidity data" by default.
- `table: SharedString`: Name of the table of all cells that only screen readers get. "Liquidity by price and time" by default.
- `cell: SharedString`: What a screen reader says of a cell. "{time}, {price}: {size} {unit}" by default.
- `cell_empty: SharedString`: What a screen reader says of a cell whose snapshot has no size at that price. "{time}, {price}: No data" by default.
- `no_data: SharedString`: Stands in the tooltip in place of the size where there is none. "No data" by default.
- `market: SharedString`: The line in the tooltip with what the market paid then. "Market {price}" by default.
- `legend: SharedString`: The text beside the colors in a `LiquidityHeatmapLegend`. "Resting liquidity · {unit}" by default.

</details>

## Order Book

Bids and asks with their depth.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/order-book.still.webp" width="640" alt="Order Book, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/order-book.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/order-book.webp) · `beui::order_book` · feature `order-book` · difference 0.37, at worst 0.58

```rust
use beui::{order_book::OrderBook, prelude::*};
OrderBook::new(
    "sol",
    [(245.7, 194.), (245.55, 543.)],
    [(246., 284.), (246.15, 574.)],
)
.base_symbol("SOL");
```

<details><summary>All options</summary>

**`OrderBook`** The orders around the price of an asset. A bar behind each level shows the size up to it, and
levels whose size changes flash.

Without children it is an `OrderBookHeader`, the asks, an `OrderBookSpread`, the bids and an
`OrderBookBalance`. Give it these parts as children to arrange them otherwise, or to add an
`OrderBookDepthSummary`.

Takes GPUI's style methods and children.

- `OrderBook::new(id: impl Into<ElementId>, bids: impl IntoIterator<Item = B>, asks: impl IntoIterator<Item = A>) where B: Into<OrderBookLevel>, A: Into<OrderBookLevel>`: The book as it is now, in any order. Sizes at equal prices are added up, and levels whose price or size isn't above zero are left out.
- `.levels(usize)`: How many levels to show on each side, from the best price on. 9 by default.
- `.last_price(impl Into<Option<f64>>)`: The price of the last trade. Without one the middle between the best bid and the best ask is shown.
- `.aria_label(impl Into<SharedString>)`: Names the book for assistive technology.
- `.base_symbol(impl Into<SharedString>)`: The traded asset, shown next to sizes.
- `.quote_symbol(impl Into<SharedString>)`: What prices are in, "USD" by default.
- `.format_price(impl Fn(f64) -> S) where S: Into<SharedString>`: Writes prices, the spread and averages, with two decimals by default.
- `.format_size(impl Fn(f64) -> S) where S: Into<SharedString>`: Writes sizes and totals, like 1.2K by default.
- `.active(Option<ActiveLevel>)`: Makes the inspected level controlled. It and every better one on its side are tinted, and an `OrderBookDepthSummary` adds them up. A level that isn't in the book counts as none.
- `.default_active(ActiveLevel)`: The level inspected at first.
- `.on_active_change(impl Fn(Option<ActiveLevel>, &mut Window, &mut App))`: Called when the pointer or the focus reaches a level, and with `None` as it leaves.
- `.on_level_select(impl Fn(&DepthLevel, BookSide, &mut Window, &mut App))`: Called with a level and its side when its price is pressed, for example to fill in an order. Prices are buttons only with this, and the keyboard reaches no level without it.
- `.labels(OrderBookLabels)`: Replaces the English texts, on screen and for screen readers.

**`OrderBookBalance`** How the shown sizes divide into bids and asks, which says nothing about the rest of the
exchange's book. Goes inside an `OrderBook`.

Takes GPUI's style methods.

- `OrderBookBalance::new()`: Reads the book from the `OrderBook` around it, and panics without one.

**`OrderBookDepthSummary`** What an order would cost that fills every level up to the one under the pointer or with the
focus. Goes inside an `OrderBook`.

Takes GPUI's style methods.

- `OrderBookDepthSummary::new()`: Reads the book from the `OrderBook` around it, and panics without one.
- `.placeholder(impl IntoElement)`: Shown while no level is inspected, instead of a hint.
- `.readout(impl FnOnce(&DepthSummary) -> E) where E: IntoElement`: Shown for the inspected levels, instead of their average price, size and cost.

**`OrderBookHeader`** Names the columns. Goes inside an `OrderBook`.

Takes GPUI's style methods.

- `OrderBookHeader::new()`: Reads the book from the `OrderBook` around it, and panics without one.

**`OrderBookSpread`** The last price, or the middle of the book, and the distance between the best prices. Goes
inside an `OrderBook`.

Takes GPUI's style methods.

- `OrderBookSpread::new()`: Reads the book from the `OrderBook` around it, and panics without one.

**`OrderBookSide`** The levels of one side with the best price next to the other side: the asks end with it, the
bids start with it. Goes inside an `OrderBook`.

Takes GPUI's style methods.

- `OrderBookSide::new(side: BookSide)`: One of the two sides, which it reads from the `OrderBook` around it. Panics without one.

**`DepthLevel`** A level of the book together with everything before it.

- `price: f64`: The price of the level in the quote asset.
- `size: f64`: What rests at this price, with equal prices added up.
- `total: f64`: The sizes from the best price to this one, which the bar shows.

**`DepthSummary`** What it takes to fill an order up to the inspected level.

- `side: BookSide`: The side of the inspected level: asks are what it takes to buy, bids to sell.
- `levels: usize`: How many levels there are from the best price to the inspected one.
- `size: f64`: Their sizes together.
- `quote: f64`: What they cost together, in the quote asset.
- `average_price: f64`: The price of one unit on average.

**`OrderBookLevel`** Orders resting at one price. A pair of price and size converts into it.

Made from `(f64, f64)` with `.into()`.

- `price: f64`: In the quote asset, such as dollars. A level whose price isn't above zero is left out.
- `size: f64`: In the base asset, which is what is traded. A level whose size isn't above zero is left out.

**`ActiveLevel`** A level by its side and price, so that it stays the same one as the book changes.

- `side: BookSide`: Whether it is one of the bids or of the asks.
- `price: f64`: The price of the level in the quote asset, exactly as in the book.
- `ActiveLevel::new(side: BookSide, price: f64)`: `price` has to be exactly that of a level in the book, or it stands for none.

**`BookSide`** Which orders of a book are meant.

- `Bid`: Orders to buy.
- `Ask`: Orders to sell.

**`OrderBookLabels`** The book's texts, for translation. Names in braces are filled in.

- `label: SharedString`: Names the book for screen readers unless it has an `aria_label`. "Order book" by default.
- `price: SharedString`: Heading of the prices, shown in capitals with the quote symbol after it. "Price" by default.
- `size: SharedString`: Heading of the sizes, shown in capitals with the base symbol after it. "Size" by default.
- `total: SharedString`: Heading of the sizes added up from the best price on, shown in capitals. "Total" by default.
- `cumulative_total: SharedString`: Heading of the added up sizes in the tables that only screen readers get. "Cumulative total" by default.
- `asks_table: SharedString`: Name of the asks for screen readers. "Asks · sell orders" by default.
- `bids_table: SharedString`: Name of the bids for screen readers. "Bids · buy orders" by default.
- `no_asks: SharedString`: Shown in place of the asks when there are none. "No asks" by default.
- `no_bids: SharedString`: Shown in place of the bids when there are none. "No bids" by default.
- `reference_price: SharedString`: What screen readers say before the price between the sides. "Reference price:" by default.
- `spread_unavailable: SharedString`: Shown in place of the spread while a side is empty. "Spread unavailable" by default.
- `crossed_book: SharedString`: Shown in place of the spread when the best bid is above the best ask. "Crossed book" by default.
- `spread: SharedString`: The distance between the best prices, as a price and as a share of the price halfway. "Spread {spread} · {percent}%" by default.
- `bids: SharedString`: Stands before the bids' share in an `OrderBookBalance`. "Bids" by default.
- `asks: SharedString`: Stands before the asks' share in an `OrderBookBalance`. "Asks" by default.
- `visible_depth: SharedString`: Stands between the shares in an `OrderBookBalance`. "Visible depth" by default.
- `depth_placeholder: SharedString`: The hint in an `OrderBookDepthSummary` while no level is inspected. "Hover a level to see the cost of filling up to it" by default.
- `average: SharedString`: Stands before the average price in an `OrderBookDepthSummary`. "Avg" by default.

</details>

## Price Target Fan

A price and where analysts expect it.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/price-target-fan.still.webp" width="640" alt="Price Target Fan, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/price-target-fan.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/price-target-fan.webp) · `beui::price_target_fan` · feature `price-target-fan` · difference 0.53, at worst 1.53

```rust
use beui::price_target_fan::{PriceTarget, PriceTargetFan};
use jiff::civil::date;
PriceTargetFan::new(
    "targets",
    178.52,
    [
        PriceTarget::new("High", 232., 9),
        PriceTarget::new("Mean", 205., 34),
        PriceTarget::new("Low", 168., 6),
    ],
)
.history([
    (date(2026, 7, 14), 180.5),
    (date(2026, 8, 14), 177.3),
    (date(2026, 9, 14), 178.52),
])
.horizon("Sep 2027");
```

> Returns Calendar and Price Target Fan darken the values in their tooltips on a light page. The chart sets --ink-l for this, but its tooltip is portaled out of the chart, so Chrome shows the bright color.

> Candlestick Chart and Price Target Fan scale to cheap prices and small volumes. beUI pads its scales by at least 0.0001 and 0.5, which flattens a coin at 0.00000123 or a stock under a few dollars, against its own comment.

<details><summary>All options</summary>

**`PriceTargetFan`** The history of a price up to now, and the targets that analysts set, which fan out from there.

Pointing at the history tells the price of a day. Pointing at a target puts it in the header,
which shows the mean otherwise. Tab reaches the history, whose days the arrow keys walk
through, and then each target.

Without children it is a `PriceTargetFanHeader` and a `PriceTargetFanPlot`. Give it these
parts as children to arrange them otherwise, among anything else.

Takes GPUI's style methods and children.

- `PriceTargetFan::new(id: impl Into<ElementId>, current: f64, targets: [PriceTarget; 3])`: `current` is the price of the last trade. `targets` are the high, the mean and the low one, in that order. One without a positive price is drawn at the current one.
- `.aria_label(impl Into<SharedString>)`: Names the chart for assistive technology.
- `.history(impl IntoIterator<Item = (Date, f64)>)`: Prices by day, oldest first. A day that doesn't follow the one before it is left out, and so is one without a positive price.
- `.start(impl Into<SharedString>)`: Names the first day below the chart, in place of its month.
- `.middle(impl Into<SharedString>)`: Names the day in the middle of the history, in place of its month.
- `.horizon(impl Into<SharedString>)`: When the targets are to be reached, such as "Sep 2027": below them and in their tooltips. Without it, "Target" is below them.
- `.active(Option<PriceTargetFanActive>)`: The inspected day or target, for controlled use. `None` inspects nothing.
- `.default_active(PriceTargetFanActive)`: The day or target that is inspected at first.
- `.on_active_change(impl Fn(Option<&PriceTargetFanActive>, &mut Window, &mut App))`: Called with the day or target that is now inspected, or `None` when the pointer or the focus leaves.
- `.labels(PriceTargetFanLabels)`: The chart's texts in another language. English by default.

**`PriceTargetFanHeader`** The price of the inspected target, or else of the mean one, and how far it is from now. Its
children replace that. Goes inside a `PriceTargetFan`.

Takes GPUI's style methods and children.

- `PriceTargetFanHeader::new()`: Shows the price of the inspected target or of the mean one, until it gets children.

**`PriceTargetFanAxes`** The lines at round prices, the dates, and the mark for now. Goes inside a
`PriceTargetFanSvg`.

- `PriceTargetFanAxes::new()`: Panics when it is drawn outside a `PriceTargetFan`.

**`PriceTargetFanPlot`** Holds the drawing of a price target fan and, on top of it, the tooltip. Its children replace
these. Goes inside a `PriceTargetFan`.

Takes GPUI's style methods and children.

- `PriceTargetFanPlot::new()`: Holds a `PriceTargetFanSvg` and a `PriceTargetFanTooltip`, until it gets children.

**`PriceTargetFanSvg`** The drawing, which takes the pointer. Its children are the layers from bottom to top, by
default all there are. Goes inside a `PriceTargetFanPlot`.

Takes GPUI's style methods and children.

- `PriceTargetFanSvg::new()`: Draws the axes, the history, the targets, the last trade and the cursor, until it gets children.

**`PriceTargetFanCursor`** The line and dot at the inspected day, which follow the pointer along the history. Goes inside
a `PriceTargetFanSvg`.

- `PriceTargetFanCursor::new()`: Panics when it is drawn outside a `PriceTargetFan`.

**`PriceTargetFanHistory`** The line of the past prices, which draws itself up to now. Goes inside a
`PriceTargetFanSvg`.

- `PriceTargetFanHistory::new()`: Panics when it is drawn outside a `PriceTargetFan`.

**`PriceTargetFanNow`** The dot at the last trade, which sends out a ring now and then. Goes inside a
`PriceTargetFanSvg`.

- `PriceTargetFanNow::new()`: Panics when it is drawn outside a `PriceTargetFan`.

**`PriceTargetFanTargets`** The targets and the curves to them. Goes inside a
`PriceTargetFanSvg`.

- `PriceTargetFanTargets::new()`: Panics when it is drawn outside a `PriceTargetFan`.

**`PriceTargetFanTooltip`** Tells the price of a day or what a target is about. Goes inside a
`PriceTargetFanPlot`.

Takes GPUI's style methods.

- `PriceTargetFanTooltip::new()`: Shows the day or target that is pointed at. Panics when it is drawn outside a `PriceTargetFan`.
- `.content(impl FnOnce(&PriceTargetFanTooltipData, &mut Window, &mut App) -> E) where E: IntoElement`: What it shows in place of the title and the metrics.

**`PriceTarget`** A price that analysts expect, one of the three of a `PriceTargetFan`.

- `key: SharedString`: Its name, such as "High", shown as "High target".
- `price: f64`: The price in dollars, written beside the target as it is, so round it first. One that isn't positive is drawn at the current price.
- `analysts: usize`: How many analysts expect it.
- `color: Option<Hsla>`: Color of the target, its curve and its percentage. `None` is the theme's success, accent or warning color, from high to low.
- `PriceTarget::new(key: impl Into<SharedString>, price: f64, analysts: usize)`: `key` is a name such as "High", which has to differ from the other two. `price` is in dollars, and `analysts` is how many expect it, shown in the tooltip.
- `.color(impl Into<Hsla>)`: Colors the target, its curve and its percentage. By default the high one is the theme's success color, the mean one its accent and the low one its warning color.

**`PriceTargetFanMetric`** A line of the tooltip.

- `label: SharedString`: What the value is, such as "Price", from the chart's `PriceTargetFanLabels`.
- `value: SharedString`: The value as it is written, such as "$205.00", "34" or "+14.8%".

**`PriceTargetFanTooltipData`** The day or target that a price target fan's tooltip is about.

- `title: SharedString`: The day, or the target and when it is to be reached.
- `metrics: Vec<PriceTargetFanMetric>`: The price, and for a target also how many analysts expect it.
- `accent: Option<(PriceTargetFanMetric, Hsla)>`: How far a target is from the current price, and its color.

**`PriceTargetFanActive`** What a price target fan's readouts are about.

- `History(Date)`: The price on a day of the history.
- `Target(SharedString)`: The target with this key.

**`PriceTargetFanLabels`** The chart's texts, for translation. Names in braces are filled in.

- `label: SharedString`: Names the chart unless it has an `aria_label`. "Price target · 12 months" by default.
- `chart: SharedString`: Name of the drawing for screen readers, "{label}: mean {mean}, now {current}" by default. `{label}` is the name of the whole chart.
- `target: SharedString`: A target's name in the header and in its tooltip, "{key} target" by default. `{key}` is `PriceTarget::key`.
- `target_button: SharedString`: Name of a target for screen readers, "{key} target {price}, {analysts} analysts" by default.
- `history: SharedString`: Name of the price line for screen readers, "Price history" by default.
- `price: SharedString`: Beside the price in the tooltip of a day or a target, "Price" by default.
- `analysts: SharedString`: Beside the number of analysts in the tooltip of a target, "Analysts" by default.
- `vs_now: SharedString`: Beside the percentage in the tooltip of a target, "vs now" by default.
- `now: SharedString`: Below the chart where the history ends and the targets fan out, "Now" by default.
- `horizon: SharedString`: Below the targets, unless there is a `horizon`. "Target" by default.

</details>

## Returns Calendar

Returns by month and year.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/returns-calendar.still.webp" width="640" alt="Returns Calendar, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/returns-calendar.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/returns-calendar.webp) · `beui::returns_calendar` · feature `returns-calendar` · difference 0.53, at worst 0.62

```rust
use beui::returns_calendar::ReturnsCalendar;
ReturnsCalendar::new(
    "returns",
    [
        (
            2025,
            vec![
                1.2, -0.4, 3.1, 0.8, 2.2, -1.9, 0.3, 4.4, -2.6, 1.7, 0.9, 2.8,
            ],
        ),
        (2026, vec![-3.2, 5.1, 0.6]),
    ],
);
```

> Returns Calendar and Price Target Fan darken the values in their tooltips on a light page. The chart sets --ink-l for this, but its tooltip is portaled out of the chart, so Chrome shows the bright color.

> Returns Calendar keeps its tooltip when a range is locked, and its focus ring at full strength on a dimmed month. beUI fades the tooltip in again and dims the ring with the month.

<details><summary>All options</summary>

**`ReturnsCalendar`** Monthly returns, a row for each year with its compounded total at the end.

Pointing at a month or a total tells its value. A click anchors a range there, which then
follows the pointer and compounds its months, a second click ends it, and a third one or Escape
clears it. Tab reaches every cell.

Without children it is a `ReturnsCalendarGrid` with a `ReturnsCalendarTooltip`. Give it
these parts as children to arrange them otherwise, among anything else.

Takes GPUI's style methods and children.

- `ReturnsCalendar::new(id: impl Into<ElementId>, years: impl IntoIterator<Item = (i32, Vec<f64>)>)`: `years` from the top, each with its returns in percent from January. Missing ones and what isn't a finite number are 0.
- `.selection(Option<ReturnsCalendarSelection>)`: The selected cell or range, for controlled use. `None` selects nothing.
- `.default_selection(ReturnsCalendarSelection)`: The cell or range that is selected at first. None by default.
- `.on_selection_change(impl Fn(Option<ReturnsCalendarSelection>, &mut Window, &mut App))`: Called with the new selection, or `None` when it is cleared.
- `.labels(ReturnsCalendarLabels)`: The chart's texts in another language. English by default.

**`ReturnsCalendarGrid`** The cells of a returns calendar. Its children, usually a
`ReturnsCalendarTooltip`, are placed on top. Goes inside a
`ReturnsCalendar`.

Takes GPUI's style methods and children.

- `ReturnsCalendarGrid::new()`: Draws the cells without a tooltip. Panics when it is drawn outside a `ReturnsCalendar`.

**`ReturnsCalendarTooltip`** Tells a month's or a year's return, or that of the selected range. Goes inside a
`ReturnsCalendar`.

Takes GPUI's style methods.

- `ReturnsCalendarTooltip::new()`: Shows the cell that is pointed at, or the selected range. Panics when it is drawn outside a `ReturnsCalendar`.
- `.content(impl FnOnce(ReturnsCalendarTooltipData, &mut Window, &mut App) -> E) where E: IntoElement`: What it shows in place of the label, the value and the note.

**`ReturnsCalendarCell`** A month in the grid, or a year's total.

- `year: usize`: The row, 0 for the first year.
- `month: usize`: The column: 0 for January to 11 for December, or `TOTAL`.
- `ReturnsCalendarCell::TOTAL`: The column of a year's total, in place of a month.
- `ReturnsCalendarCell::new(year: usize, month: usize)`: `year` is the row, 0 for the first one, and not a year such as 2026. `month` is 0 for January to 11 for December.
- `ReturnsCalendarCell::total(year: usize)`: The total of the year in this row, 0 for the first one.

**`ReturnsCalendarSelection`** A selected cell, or the months or years between two.

- `start: ReturnsCalendarCell`: The cell that was clicked first.
- `end: Option<ReturnsCalendarCell>`: The cell that was clicked second, before or after `start`. Like that one, it is a month or a total.
- `ReturnsCalendarSelection::new(start: ReturnsCalendarCell)`: Selects one cell, as the first click does. `end` makes it a range.
- `.end(ReturnsCalendarCell)`: Makes it the range from the start to this cell, which may come before it. Both have to be months or both totals, or nothing is selected.

**`ReturnsCalendarTooltipData`** The cell or range that a returns calendar's tooltip is about.

- `label: SharedString`: The month, the year or the range by name.
- `value: f64`: The return in percent, compounded over a range.
- `note: Option<SharedString>`: How long a range is, or that a value is a whole year's.

**`ReturnsCalendarLabels`** The chart's texts, for translation. Names in braces are filled in.

- `year: SharedString`: Above the column of totals, "Year" by default.
- `month_names: [SharedString; 12]`: The names of the months in tooltips and for screen readers, "Jan" to "Dec" by default.
- `month_initials: [SharedString; 12]`: The names of the months above their columns, "J" to "D" by default.
- `month_cell: SharedString`: What a screen reader says of a month, "{month} {year} {value}%" by default.
- `year_cell: SharedString`: What a screen reader says of a total, "{year} {value}% for the year" by default.
- `years: SharedString`: In the tooltip of a range of totals, "{count} years" by default.
- `months: SharedString`: In the tooltip of a range of months, "{count} months" by default.
- `for_year: SharedString`: In the tooltip of a single total, "for the year" by default.

</details>

## Sankey Chart

Flows between stages.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/sankey-chart.still.webp" width="640" alt="Sankey Chart, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/sankey-chart.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/sankey-chart.webp) · `beui::sankey_chart` · feature `sankey-chart` · difference 0.58, at worst 0.72

```rust
use beui::{
    prelude::*,
    sankey_chart::{SankeyChart, SankeyLink, SankeyNode},
};
SankeyChart::new(
    "visits",
    [
        SankeyNode::new("search", "Search"),
        SankeyNode::new("ads", "Ads"),
        SankeyNode::new("landing", "Landing page").color(rgb(0x64748b)),
        SankeyNode::new("signup", "Signed up"),
        SankeyNode::new("left", "Left"),
    ],
    [
        SankeyLink::new("search", "landing", 640.),
        SankeyLink::new("ads", "landing", 210.),
        SankeyLink::new("landing", "signup", 190.),
        SankeyLink::new("landing", "left", 660.),
    ],
)
.aria_label("Where visits come from and end");
```

> Sankey Chart takes its real width at once. In beUI the links start from a 640px layout and spring into place, against its own comment.

<details><summary>All options</summary>

**`SankeyChart`** Weighted flows between nodes, in columns from sources to outcomes.

The links decide which column a node is in. A column keeps the order the nodes were given in,
so order them to avoid crossings. Links that would close a loop are left out.

Without children it is a `SankeyChartPlot` and a `SankeyChartTooltip`. Give it these parts
as children to arrange them otherwise, among anything else. Pointing at a node or a flow lights
up what belongs to it. Tab reaches the nodes, and the arrow keys move between them.

Takes GPUI's style methods and children.

- `SankeyChart::new(id: impl Into<ElementId>, nodes: impl IntoIterator<Item = SankeyNode>, links: impl IntoIterator<Item = SankeyLink>)`: `id` is unique among its siblings. Links to an unknown node or without a positive value are left out, and so are nodes without a link.
- `.aria_label(impl Into<SharedString>)`: Names the chart for assistive technology.
- `.format_value(impl Fn(f64) -> S) where S: Into<SharedString>`: Writes values beside the nodes and in the tooltip. Up to two decimals by default.
- `.colors(impl IntoIterator<Item = C>) where C: Into<Hsla>`: Replaces the colors of nodes that have none, which take them in turn.
- `.node_width(impl Into<Pixels>)`: How wide the bars of the nodes are, 12px by default.
- `.node_padding(impl Into<Pixels>)`: The space between the nodes of a column, 16px by default. Crowded columns get less.
- `.active(Option<impl Into<SharedString>>)`: The id of the node or link that is lit up, for controlled use, or `None`. A link's id is `source:target` unless it has its own.
- `.default_active(impl Into<SharedString>)`: The id of the node or link that is lit up at first. None by default.
- `.on_active_change(impl Fn(Option<&SharedString>, &mut Window, &mut App))`: Called with the id of the node or link that is now lit up, or `None` when the pointer or the focus leaves.
- `.labels(SankeyChartLabels)`: The chart's texts in another language. English by default.

**`SankeyChartPlot`** The nodes and links of a sankey chart, 320px high by default. Goes inside a
`SankeyChart`.

Takes GPUI's style methods.

- `SankeyChartPlot::new()`: Writes values under the names. Panics when it is drawn outside a `SankeyChart`.
- `.show_values(bool)`: Whether each node's value is written under its name where there is room, as it is by default.

**`SankeyChartTooltip`** Tells what flows through a node or along a link. Goes inside a
`SankeyChart`.

Takes GPUI's style methods.

- `SankeyChartTooltip::new()`: Shows the node or flow that is lit up. Panics when it is drawn outside a `SankeyChart`.
- `.side(Side)`: The side it prefers, `Side::Top` by default.
- `.content(impl FnOnce(SankeyActive<'_>, &mut Window, &mut App) -> E) where E: IntoElement`: What it shows in place of the names and values.

**`SankeyLink`** A flow between two nodes.

- `id: Option<SharedString>`: Names the link to the chart, `source:target` for `None`. Of links with the same id the first one shows, but those without one add up.
- `source: SharedString`: The id of the node it leaves.
- `target: SharedString`: The id of the node it enters.
- `value: f64`: How much flows. Without a positive value it is left out.
- `SankeyLink::new(source: impl Into<SharedString>, target: impl Into<SharedString>, value: f64)`: `source` and `target` are the ids of nodes, and `value` is how much flows. Links between the same two nodes add up.
- `.id(impl Into<SharedString>)`: Names the link for `SankeyChart::active`, "source:target" by default. Links with their own ids aren't added up.

**`SankeyNode`** Something that flows come from or go to.

- `id: SharedString`: What links refer to. Of nodes with the same id the first one shows.
- `label: SharedString`: Its name beside the bar and in tooltips.
- `color: Option<Hsla>`: Color of its bar and its end of the flows. `None` takes one of the chart's colors in turn.
- `description: Option<SharedString>`: Another line in the tooltip, which screen readers say as well. None by default.
- `SankeyNode::new(id: impl Into<SharedString>, label: impl Into<SharedString>)`: `id` is what links refer to, and `label` is the name on the chart.
- `.color(impl Into<Hsla>)`: Colors its bar and its end of the flows. By default it takes one of the chart's `colors` in turn.
- `.description(impl Into<SharedString>)`: Another line in the tooltip, which screen readers say as well.

**`SankeyPlacedLink`** A flow with its share.

- `id: SharedString`: The `SankeyLink::id`, or "source:target" for a link without one.
- `value: f64`: How much flows, added up for links between the same nodes.
- `share: f64`: How much of its source's value it is, from 0 to 1.

**`SankeyPlacedNode`** A node with its totals.

- `id: SharedString`: The `SankeyNode::id`.
- `label: SharedString`: The `SankeyNode::label`.
- `color: Hsla`: Its own color, or the one it took from the chart's.
- `description: Option<SharedString>`: The `SankeyNode::description`, if it has one.
- `value: f64`: The larger one of what comes in and what goes out.
- `in_value: f64`: The sum of the flows into it, 0 for a source.
- `out_value: f64`: The sum of the flows out of it, 0 for an outcome.
- `depth: usize`: Its column, 0 for the first.

**`SankeyActive`** What of a sankey chart is lit up.

- `Node(&SankeyPlacedNode)`: A node, and with it all flows that enter or leave it.
- `Link { link: &SankeyPlacedLink, source: &SankeyPlacedNode, target: &SankeyPlacedNode }`: A flow, with the nodes at its ends.

**`SankeyChartLabels`** The chart's texts, for translation. Names in braces are filled in.

- `label: SharedString`: Names the chart unless it has an `aria_label`. "Sankey chart" by default.
- `table_caption: SharedString`: Name of the table that screen readers get beside the drawing, "{label} data" by default.
- `flow: SharedString`: Heads the first column of the table for screen readers, which names each flow. "Flow" by default.
- `value: SharedString`: Heads the second column of the table for screen readers, how much flows. "Value" by default.
- `share_of_source: SharedString`: Heads the third column of the table for screen readers, each flow's part of its source. "Share of source" by default.
- `flow_row: SharedString`: Names a flow in the table for screen readers, "{source} to {target}" by default.
- `nodes: SharedString`: Name of the drawing for screen readers, "{label} nodes" by default.
- `node_flows: SharedString`: Spoken for a node that flows both enter and leave, "in {in}, out {out}" by default.
- `tooltip_flows: SharedString`: In the tooltip of a node that flows both enter and leave, "In {in} · Out {out}" by default.
- `from: SharedString`: Heads the flows into a node in its tooltip, "From" by default.
- `to: SharedString`: Heads the flows out of a node in its tooltip, "To" by default.
- `more: SharedString`: Stands for the flows after the four largest in a node's tooltip, "{count} more" by default.
- `link_share: SharedString`: A flow's part of its source in its tooltip, "{share} of {source}" by default.
- `no_flows: SharedString`: Shown in place of the drawing when there are nodes but no links between them, "No flows to show" by default.
- `empty: SharedString`: Shown in place of the drawing when there are no nodes, "No sankey data" by default.

</details>

## Sparkline

A small line without axes, for a card or a table.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/sparkline.still.webp" width="640" alt="Sparkline, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/sparkline.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/sparkline.webp) · `beui::sparkline` · feature `sparkline` · difference 0.26, at worst 0.38

```rust
use beui::{prelude::*, sparkline::Sparkline};
Sparkline::new("revenue", "Revenue, last 5 days", [12., 14., 11., 18., 21.])
    .color(rgb(0x2563eb))
    .show_delta(true);
```

> Sparkline's line, dot and badge show the same sample with reduced motion. In beUI the line stays one sample behind.

<details><summary>All options</summary>

**`Sparkline`** A trend as small as a line of text, for tables and cards. New values move the line and the dot
at its end. As wide as its container.

Takes GPUI's style methods.

- `Sparkline::new(id: impl Into<ElementId>, label: impl Into<SharedString>, data: impl IntoIterator<Item = V>) where V: Into<Option<f64>>`: `label` says what `data` is, such as "Revenue, last 30 days", for assistive technology. `None` and what isn't a finite number leave a gap. Each pixel shows the highest and the lowest of its values, so thousands are fine.
- `.labels(impl IntoIterator<Item = L>) where L: Into<SharedString>`: Names the samples in order, such as with their dates. They only show when it is `interactive`.
- `.variant(SparklineVariant)`: Whether to fill the space below the line. `SparklineVariant::Line` by default, which doesn't.
- `.curve(SparklineCurve)`: How samples are joined, smoothly by default.
- `.color(impl Into<Hsla>)`: Color of the line, its dot and what is below it. The color of the text around it by default.
- `.height(impl Into<Pixels>)`: How tall the line's box is, 32px by default.
- `.stroke_width(impl Into<Pixels>)`: How thick the line is, 1.5px by default.
- `.show_delta(bool)`: Says in percent how the last sample compares to the first.
- `.invert_delta(bool)`: Colors a fall green and a rise red, for what is better when it is low. Does nothing without `show_delta`.
- `.interactive(bool)`: Reads out single samples to the pointer and the arrow keys. It is one stop for Tab then.
- `.format_value(impl Fn(f64) -> S) where S: Into<SharedString>`: Writes values in the readout and for assistive technology. Up to two decimals by default.
- `.messages(SparklineMessages)`: Its texts in another language, for the readout and screen readers. English by default.

**`SparklineMessages`** The sparkline's texts, for translation. Names in braces are filled in.

- `inspect: SharedString`: Name of an `interactive` sparkline's control for screen readers, "{label}: inspect samples" by default.
- `sample: SharedString`: Names a sample without a label, "Sample {index}" by default. The first one is 1.
- `sample_value: SharedString`: Spoken for the inspected sample, "{name}: {value}" by default.
- `range: SharedString`: Spoken after the sparkline's label, "from {first} to {last}" by default.
- `up: SharedString`: Spoken when the last sample is higher than the first, "up {percent}%" by default.
- `down: SharedString`: Spoken when the last sample is lower than the first, "down {percent}%" by default.
- `chart: XYChartLabels`: Texts that all charts share, of which this uses `no_data` in the readout and `missing` for screen readers.

**`SparklineCurve`** How the points of a line are joined.

- `Monotone` (default): Smooth, without peaks or troughs that the data doesn't have.
- `Linear`: Straight from point to point.
- `Step`: Level, with a jump halfway between two points.

**`SparklineVariant`** Whether the space below a `Sparkline` is filled.

- `Line` (default): Only the line, nothing below it.
- `Area`: Fills down to the bottom edge, with a color that fades out.

**`XYChartLabels`** The texts that charts with axes have in common, for translation. Names in braces are filled in.

- `no_data: SharedString`: Shown in the tooltip where a value is missing, "No data" by default.
- `missing: SharedString`: Spoken in place of a missing value. "no data" by default.
- `data_caption: SharedString`: Names the table that screen readers get in place of the drawing, "{label} data" by default.
- `category: SharedString`: Heads the first column of that table, "Category" by default.
- `total: SharedString`: Stands before the sum in the tooltip, "Total" by default.
- `series: SharedString`: Heads the column with the names of the series where a chart has one, "Series" by default.
- `series_value: SharedString`: Spoken for each series of the inspected category, "{name} {value}" by default.
- `total_value: SharedString`: Spoken after them for the sum, "Total {value}" by default.

</details>

## Status Bar

Up and down over time, as for a service.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/status-bar.still.webp" width="640" alt="Status Bar, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/status-bar.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/status-bar.webp) · `beui::status_bar` · feature `status-bar` · difference 0.18, at worst 0.55

```rust
use beui::{
    prelude::*,
    status_bar::{StatusBar, StatusBarDatum},
};
StatusBar::new(
    "api",
    [
        StatusBarDatum::new("oct-6", "Oct 6", "operational"),
        StatusBarDatum::new("oct-7", "Oct 7", "outage").description("Down for 4 minutes."),
    ],
)
.aria_label("API status");
```

> Status Bar keeps a pixel for each bar while there is room. In beUI the gaps leave nothing of a few hundred bars.

<details><summary>All options</summary>

**`StatusBar`** A history of states as a row of bars, each with a tooltip.

Without children it is a `StatusBarPlot`, a `StatusBarTooltip` and a `StatusBarLegend`.
Give it these parts as children to arrange them otherwise, among anything else. Tab reaches the
plot, whose periods the arrow keys walk through.

Takes GPUI's style methods and children.

- `StatusBar::new(id: impl Into<ElementId>, data: impl IntoIterator<Item = StatusBarDatum>)`: `id` is unique among its siblings. `data` is in the order to show it, usually the oldest first.
- `.status(StatusBarStatus)`: Adds one state. The first one takes the place of the default ones.
- `.statuses(impl IntoIterator<Item = StatusBarStatus>)`: Replaces the default states. A period whose status isn't among them shows in gray, named by the status's id.
- `.aria_label(impl Into<SharedString>)`: Names the chart for assistive technology.
- `.active(Option<impl Into<SharedString>>)`: The id of the inspected period, for controlled use. `None` inspects nothing.
- `.default_active(impl Into<SharedString>)`: The id of the period that is inspected at first. None by default.
- `.on_active_change(impl Fn(Option<&SharedString>, &mut Window, &mut App))`: Called with the id of the period that is now inspected.
- `.labels(StatusBarLabels)`: The chart's texts and the names of the default states in another language. English by default.

**`StatusBarPlot`** The bars of a status bar. Goes inside a `StatusBar`.

Takes GPUI's style methods and children.

- `StatusBarPlot::new()`: Draws bars 32px high, with the first and the last period named below. Panics when it is drawn outside a `StatusBar`.
- `.bar_height(impl Into<Pixels>)`: How tall the bars are, 32px by default. The pointer finds them in 44px in any case.
- `.bar_radius(impl Into<Pixels>)`: How round the bars' corners are. By default their ends are half circles.
- `.show_labels(bool)`: Whether the first and the last period are named below, as they are by default.

**`StatusBarLegend`** Names a status bar's states. Goes inside a `StatusBar`.

Takes GPUI's style methods and children.

- `StatusBarLegend::new()`: Lists all states, also those that no period has, until it gets children. Panics when it is drawn outside a `StatusBar`.
- `.show_counts(bool)`: Says after each name how many periods have that status.

**`StatusBarTooltip`** Says what the inspected period of a status bar was like. Goes inside a `StatusBar`.

Takes GPUI's style methods.

- `StatusBarTooltip::new()`: Shows the inspected period above its bar. Panics when it is drawn outside a `StatusBar`.
- `.side(Side)`: The side it prefers, `Side::Top` by default.
- `.content(impl FnOnce(StatusBarTooltipData<'_>, &mut Window, &mut App) -> E) where E: IntoElement`: What it shows in place of the period, the status and the description.

**`StatusBarDatum`** One period of the history.

- `id: SharedString`: Tells the period apart. Keep it when the status changes. Of periods with the same id the first one shows.
- `label: SharedString`: The period, date or event, as it should read.
- `status: SharedString`: The id of its `StatusBarStatus`, such as "operational". An unknown one shows in gray under its id.
- `description: Option<SharedString>`: Shown under the status in the tooltip, such as an incident note.
- `StatusBarDatum::new(id: impl Into<SharedString>, label: impl Into<SharedString>, status: impl Into<SharedString>)`: `id` tells the period apart, `label` is its name as it should read, and `status` is the id of a `StatusBarStatus`, such as "outage".
- `.description(impl Into<SharedString>)`: Shown under the status in the tooltip, such as an incident note. Screen readers say it too.

**`StatusBarStatus`** A state that a period can be in.

- `id: SharedString`: What `StatusBarDatum::status` refers to.
- `label: SharedString`: Its name in the legend and the tooltip.
- `color: Hsla`: The color of its bars, and of its marks in the legend and the tooltip.
- `StatusBarStatus::new(id: impl Into<SharedString>, label: impl Into<SharedString>, color: impl Into<Hsla>)`: `id` is what periods refer to, `label` is its name in the legend and the tooltip, and `color` is that of its bars.
- `StatusBarStatus::defaults(cx: &App) -> [Self; 5]`: The states a chart knows unless it is given others: `operational`, `degraded`, `outage`, `maintenance` and `unknown`.

**`StatusBarTooltipData`** The inspected period, as `StatusBarTooltip::content` gets it.

- `datum: &StatusBarDatum`: The period, with its label and description.
- `status: &StatusBarStatus`: The period's state, with its name and color. For an unknown id it is gray and named by that id.
- `index: usize`: Its place among the periods, 0 for the first.

**`StatusBarLabels`** The chart's texts, for translation. Names in braces are filled in.

- `label: SharedString`: Names the chart unless it has an `aria_label`. "Status history" by default.
- `table_caption: SharedString`: Name of the table that screen readers get beside the bars, "{label} data" by default.
- `period: SharedString`: Heads the first column of the table for screen readers, "Period" by default.
- `status: SharedString`: Heads the second column of the table for screen readers, "Status" by default.
- `details: SharedString`: Heads the third column of the table for screen readers, the descriptions. "Details" by default.
- `legend: SharedString`: Name of the legend for screen readers, "Status legend" by default.
- `inspect: SharedString`: Name of the bars for screen readers, "{label}: inspect period" by default.
- `empty: SharedString`: Shown in place of the bars when there is no data, "No status data" by default.
- `operational: SharedString`: Name of the default green state, "Operational" by default.
- `degraded: SharedString`: Name of the default amber state, "Degraded" by default.
- `outage: SharedString`: Name of the default red state, "Outage" by default.
- `maintenance: SharedString`: Name of the default blue state, "Maintenance" by default.
- `unknown: SharedString`: Name of the default gray state, "No data" by default.

</details>

## Treemap

Shares as tiles.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/treemap.still.webp" width="640" alt="Treemap, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/treemap.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/treemap.webp) · `beui::treemap` · feature `treemap` · difference 0.52, at worst 0.99

```rust
use beui::{
    prelude::*,
    treemap::{Treemap, TreemapNode},
};
Treemap::new(
    "disk",
    [
        TreemapNode::group(
            "media",
            "Media",
            [
                TreemapNode::leaf("photos", "Photos", 48.),
                TreemapNode::leaf("music", "Music", 12.),
            ],
        ),
        TreemapNode::leaf("apps", "Apps", 31.).color(rgb(0x0f766e)),
    ],
)
.format_value(|value| format!("{value} GB"))
.aria_label("Disk usage");
```

<details><summary>All options</summary>

**`Treemap`** Parts of a whole as tiles whose areas stand for their values, side by side with their group.

Without children it is a `TreemapPlot`, a `TreemapTooltip` and a `TreemapLegend`. Give it
these parts as children to arrange them otherwise, among anything else. Tiles move and grow when
the data changes. Tab reaches the tiles, and the arrow keys move between them.

Takes GPUI's style methods and children.

- `Treemap::new(id: impl Into<ElementId>, data: impl IntoIterator<Item = TreemapNode>)`: `data` is the outermost nodes, which take the chart's colors in turn. `id` is unique among its siblings.
- `.aria_label(impl Into<SharedString>)`: Names the chart for assistive technology. "Treemap" by default, from the `labels`.
- `.format_value(impl Fn(f64) -> S) where S: Into<SharedString>`: Writes values in the tiles, the tooltip and the legend. Up to two decimals by default.
- `.colors(impl IntoIterator<Item = C>) where C: Into<Hsla>`: Replaces the colors of the outermost nodes that have none, which take them in turn.
- `.text_color(impl Into<Hsla>)`: The color of the texts in tiles that have none, white by default.
- `.active(Option<impl Into<SharedString>>)`: The id of the tile that is lit up and in the tooltip, for controlled use. `None` is none. It only shows while the pointer or the focus is in the chart.
- `.default_active(impl Into<SharedString>)`: The id of the tile that is inspected at first. It hardly shows, as the pointer and the focus bring a tile of their own.
- `.on_active_change(impl Fn(Option<&SharedString>, &mut Window, &mut App))`: Called with the id of a tile when the pointer or the focus comes to it, but not when they leave.
- `.labels(TreemapLabels)`: Replaces the chart's texts, which are English by default.

**`TreemapLegend`** Names a treemap's outermost nodes. Goes inside a `Treemap`.

Takes GPUI's style methods.

- `TreemapLegend::new()`: A dot and a name for each outermost node. Drawing it panics outside a `Treemap`.
- `.show_values(bool)`: Writes each value after its name.

**`TreemapPlot`** The tiles of a treemap, 320px high by default. Goes inside a `Treemap`.

Takes GPUI's style methods.

- `TreemapPlot::new()`: Tiles with their name and value, as far as there is room. Drawing it panics outside a `Treemap`.
- `.tile(impl Fn(&TreemapItem, &mut Window, &mut App) -> E) where E: IntoElement`: What every tile shows in place of its name and value. It is cut off at the tile's edges.

**`TreemapTooltip`** Tells what a tile stands for. Goes inside a `Treemap`.

Takes GPUI's style methods.

- `TreemapTooltip::new()`: Says a tile's groups, name, value, share and description. Drawing it panics outside a `Treemap`.
- `.side(Side)`: The side it prefers, `Side::Top` by default.
- `.content(impl FnOnce(&TreemapItem, &mut Window, &mut App) -> E) where E: IntoElement`: What it shows in place of the names, the value and the share.

**`TreemapItem`** A leaf of a treemap with all that it inherits.

- `id: SharedString`: The id of the `TreemapNode`.
- `label: SharedString`: The name of the `TreemapNode`, without its groups.
- `value: f64`: The value the tile stands for, always above zero in a tile or a tooltip.
- `share: f64`: How much of the whole it is, from 0 to 1.
- `color: Hsla`: The color of the tile, its own or an inherited one.
- `text_color: Hsla`: The color of the text on the tile, its own or an inherited one.
- `description: Option<SharedString>`: The node's own line for the tooltip.
- `path: Vec<SharedString>`: The names of its groups, outermost first, and its own.

**`TreemapNode`** A part of the whole: one tile, or a group of them.

- `id: SharedString`: Tells the node from all others in the chart, also those in other groups. Keep it when the value changes. Of nodes with the same id the first one shows.
- `label: SharedString`: The name on the tile, or of a group in the tooltip and, if it is an outermost one, the legend.
- `color: Option<Hsla>`: The color of the tile, or of a group's tiles that have none. By default that of the group around it, or one of the chart's.
- `text_color: Option<Hsla>`: The color of the text on the tile, or on a group's tiles that have none. By default that of the group around it, or the chart's.
- `description: Option<SharedString>`: Another line in the tooltip, which is also read out with the tile. A group's shows nowhere.
- `TreemapNode::leaf(id: impl Into<SharedString>, label: impl Into<SharedString>, value: f64)`: A tile whose area stands for `value`. Without a positive value it has none.
- `TreemapNode::group(id: impl Into<SharedString>, label: impl Into<SharedString>, children: impl IntoIterator<Item = TreemapNode>)`: A rectangle of tiles that weighs as much as they do together.
- `.color(impl Into<Hsla>)`: Sets the color of the tile, or of a group's tiles that have none.
- `.text_color(impl Into<Hsla>)`: Sets the color of the text on the tile, or on a group's tiles that have none.
- `.description(impl Into<SharedString>)`: Adds a line to the tile's tooltip, which is also read out. On a group it does nothing.

**`TreemapLabels`** The chart's texts, for translation. Names in braces are filled in.

- `label: SharedString`: Name of the chart for screen readers without an `aria_label`, "Treemap" by default.
- `table_caption: SharedString`: Name of the table with all values, which only screen readers find, "{label} data" by default.
- `item: SharedString`: Heading of the names in the table for screen readers, "Item" by default. It is never read out, as each row begins with the name itself.
- `value: SharedString`: Read out before a value in the table for screen readers, "Value" by default.
- `share: SharedString`: Read out before a share in the table for screen readers, "Share of total" by default.
- `details: SharedString`: Read out before a description in the table for screen readers, "Details" by default.
- `legend: SharedString`: Name of the legend for screen readers, "Treemap legend" by default.
- `tiles: SharedString`: Name of the group of tiles for screen readers, "Treemap tiles" by default.
- `of_total: SharedString`: Read out with each tile, "{share}% of total" by default.
- `no_positive: SharedString`: Shown in place of the tiles when no value is above zero, "No positive values" by default.
- `empty: SharedString`: Shown in place of the tiles when there is no data, "No treemap data" by default.

</details>

## Volume Profile

Volume at each price.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/volume-profile.still.webp" width="640" alt="Volume Profile, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/volume-profile.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/volume-profile.webp) · `beui::volume_profile` · feature `volume-profile` · difference 0.26, at worst 0.64

```rust
use beui::{
    prelude::*,
    volume_profile::{VolumeProfile, VolumeProfileBin},
};
let bins = [12., 40., 31.].into_iter().enumerate().map(|(i, volume)| {
    let low = 100. + i as f64;
    VolumeProfileBin::new(format!("{low}"), low, low + 1., volume)
});
VolumeProfile::new("session", bins)
    .aria_label("Today's volume")
    .unit("BTC");
```

<details><summary>All options</summary>

**`VolumeProfile`** How much was traded at each price, from the lowest at the bottom to the highest at the top. It
marks the price with the most volume, the point of control, and the value area around it.

It has a `VolumeProfilePlot`, a `VolumeProfileTooltip` and a `VolumeProfileSummary`,
unless it is given children.

Takes GPUI's style methods and children.

- `VolumeProfile::new(id: impl Into<ElementId>, data: impl IntoIterator<Item = VolumeProfileBin>)`: `data` in any order. The ranges can differ in size and leave gaps. Those that aren't valid, overlap a lower one or repeat its id are left out.
- `.aria_label(impl Into<SharedString>)`: Names the chart for assistive technology. "Volume profile" by default, from the `labels`.
- `.unit(impl Into<SharedString>)`: Said after volumes, such as "BTC". "units" by default, from the `labels`.
- `.format_price(impl Fn(f64) -> S) where S: Into<SharedString>`: Writes prices. Up to two decimals by default.
- `.format_volume(impl Fn(f64) -> S) where S: Into<SharedString>`: Writes volumes. Up to two decimals by default.
- `.value_area(impl Into<Option<f64>>)`: The part of the volume that the value area should have, 0.7 by default, or `None` to leave it out. It takes whole ranges, so it may have less, and always has the point of control.
- `.color(impl Into<Hsla>)`: The color of the bars, blue by default.
- `.poc_color(impl Into<Hsla>)`: The color of the point of control, amber by default.
- `.active(Option<impl Into<SharedString>>)`: The id of the range that is lit up and in the tooltip, for controlled use. `None` is none. It only shows while the pointer or the focus is on the bars.
- `.default_active(impl Into<SharedString>)`: The id of the range where the keyboard starts. It only shows once the bars have the focus.
- `.on_active_change(impl Fn(Option<&SharedString>, &mut Window, &mut App))`: Called with the id of a range when the pointer or a key comes to it, but not when the pointer leaves.
- `.labels(VolumeProfileLabels)`: Replaces the chart's texts, which are English by default.

**`VolumeProfilePlot`** The bars of a volume profile with their axes. Goes inside a
`VolumeProfile`.

Takes GPUI's style methods and children.

- `VolumeProfilePlot::new()`: Bars with prices on the left and volumes below. Drawing it panics outside a `VolumeProfile`.
- `.height(impl Into<Pixels>)`: Its height without the volumes below it, 320px by default.
- `.axes(bool)`: Whether it has prices on the left and volumes below, as it does by default.

**`VolumeProfileSummary`** The total volume, the point of control and the value area of a volume profile. Goes inside a
`VolumeProfile`.

Takes GPUI's style methods.

- `VolumeProfileSummary::new()`: Shows nothing while there is no data. Drawing it panics outside a `VolumeProfile`.

**`VolumeProfileTooltip`** The prices, the volume and the share of the inspected bar. It follows the pointer, and stays at
the bar for the keyboard. Goes inside a `VolumeProfile`.

Takes GPUI's style methods.

- `VolumeProfileTooltip::new()`: Says the prices, the volume, the share and the level. Drawing it panics outside a `VolumeProfile`.
- `.side(Side)`: The side of the pointer it prefers, `Side::Top` by default.
- `.content(impl FnOnce(&VolumeProfileRow, &mut Window, &mut App) -> E) where E: IntoElement`: What it shows in place of the figures.

**`VolumeProfileBin`** What was traded in one range of prices.

- `id: SharedString`: Tells it apart from the others. Keep it when the volume changes, and the bar moves to it.
- `price_low: f64`: Where the range starts. A bin that starts below the end of the one before is left out.
- `price_high: f64`: Where the range ends. It has to be above `price_low`, or the bin is left out.
- `volume: f64`: How much was traded in the range, in a unit of your choice. A bin with less than 0 is left out.
- `VolumeProfileBin::new(id: impl Into<SharedString>, price_low: f64, price_high: f64, volume: f64)`: `id` is unique in the profile. `price_high` has to be above `price_low`, and `volume` can't be negative.

**`VolumeProfileRow`** A bin and what the profile makes of it.

- `bin: VolumeProfileBin`: The bin as it was given.
- `price: f64`: The middle of its prices.
- `share: f64`: Its part of the total volume, from 0 to 1.
- `is_poc: bool`: Whether it has the most volume: the point of control.
- `in_value_area: bool`: Whether it is one of the ranges around the point of control that hold most of the volume.

**`VolumeProfileLabels`** The chart's texts, for translation. Names in braces are filled in.

- `label: SharedString`: Name of the chart for screen readers without an `aria_label`, "Volume profile" by default.
- `unit: SharedString`: Said after volumes when there is no `unit`, "units" by default.
- `empty: SharedString`: Shown in place of the bars when there is no data, "No volume data" by default.
- `inspect: SharedString`: Name of the bars for screen readers, "{label}: inspect price level" by default.
- `caption: SharedString`: Name of the table with all values, which only screen readers find, "{label} data" by default.
- `price_range: SharedString`: Heading of the prices in the table for screen readers, "Price range" by default. It is never read out, as each row begins with the prices themselves.
- `volume: SharedString`: Read out before a volume in the table for screen readers, "Volume ({unit})" by default.
- `share: SharedString`: Read out before a share in the table for screen readers, "Share" by default.
- `level: SharedString`: Read out in the table for screen readers before where a range is, such as "Inside value area". "Level" by default.
- `range: SharedString`: How a range of prices is read out, "{low} to {high}" by default.
- `amount: SharedString`: How a volume is read out, and written as the total in the summary, "{volume} {unit}" by default.
- `share_of_total: SharedString`: Read out with the inspected bar, "{share} of total volume" by default. The share has its percent sign.
- `poc: SharedString`: Name of the price with the most volume, in the tooltip and the summary, "Point of control" by default.
- `poc_badge: SharedString`: On the line through the point of control, "POC" by default.
- `inside: SharedString`: In the tooltip of a range in the value area, "Inside value area" by default.
- `outside: SharedString`: Read out in the table for screen readers for a range that isn't in the value area, "Outside value area" by default.
- `total_volume: SharedString`: Above the total in the summary, "Total volume" by default.
- `value_area: SharedString`: Above the value area in the summary, "Value area · {target}% target" by default.
- `share_of_volume: SharedString`: Below the value area in the summary, "{share} of volume" by default. The share has its percent sign.

</details>

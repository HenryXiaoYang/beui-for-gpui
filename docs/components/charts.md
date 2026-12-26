<!-- Written by parity/pages.mjs -->
# Charts

[Motion](motion.md) · [Micro interactions](micro-interactions.md) · [Blocks](blocks.md) · [Agents and chat](agents.md) · **Charts** · [Casino](casino.md) · [Sounds](sounds.md)

This library is on the left, beUI in Chrome on the right. Click a picture to play it. The numbers are
[explained here](../../README.md#how-close-it-is).

## Bar Chart

Grouped, stacked and horizontal bars that grow in, rescale and reorder with springs.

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

## Bump Chart

Animated rankings with curved paths, interactive rank dots, and tooltips.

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

## Candlestick Chart

Live OHLC candles with volume, a last-price line, and a crosshair readout.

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

## Composition Chart

Stacked bar and area shares with period tooltips and a compact interactive legend.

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

## Donut Chart

Rounded share segments with a linked center readout and legend.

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

## Dot Histogram

Every event as one dot, piled by value. Drag across the pile to select a range, then watch the selected dots fly into a timeline by year.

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

## Funnel Chart

Vertical and horizontal funnels with curved stages and animated number tooltips.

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

## Heat Calendar

Composable activity calendar with Grid, Legend, and Tooltip parts, controlled range selection, and UTC calendar dates. Supply weekly intensities to visualize activity and total a selected span.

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

## Line Chart

Line and area charts that morph with your data, with a snapping crosshair and value tooltips.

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

## Liquidity Heatmap

Animated liquidity bands across price and time, with a price trace and depth tooltips.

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

## Order Book

Animated order book with bid and ask depth, spread, and volume balance.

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

## Price Target Fan

Composable price target chart with Header, Plot, SVG, Axes, History, Targets, Now, Cursor, and Tooltip parts. Supply dated price history and targets; scrub with a pointer or keyboard and customize the active readout.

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

## Returns Calendar

Composable monthly returns calendar with Grid and Tooltip parts, controlled month or year selections, and compounded totals. Supply your own years and monthly percentages.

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

## Sankey Chart

Weighted flows between stages that draw in and morph with your data.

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

## Sparkline

A compact inline trend for stat cards and tables, with a change badge and optional readout.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/sparkline.still.webp" width="640" alt="Sparkline, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/sparkline.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/sparkline.webp) · `beui::sparkline` · feature `sparkline` · difference 0.26, at worst 0.38

```rust
use beui::{prelude::*, sparkline::Sparkline};
Sparkline::new("revenue", "Revenue, last 5 days", [12., 14., 11., 18., 21.])
    .color(rgb(0x2563eb))
    .show_delta(true);
```

> Sparkline's line, dot and badge show the same sample with reduced motion. In beUI the line stays one sample behind.

## Status Bar

Animated status history with rounded bars and period tooltips.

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

## Treemap

Proportional tiles that morph with your data, with value and share tooltips.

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

## Volume Profile

Animated volume by price, with point of control and value area highlights.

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

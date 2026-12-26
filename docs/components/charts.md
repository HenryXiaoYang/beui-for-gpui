<!-- Written by parity/pages.mjs -->
# Charts

[Motion](motion.md) · [Micro interactions](micro-interactions.md) · [Blocks](blocks.md) · [Agents and chat](agents.md) · **Charts** · [Casino](casino.md) · [Sounds](sounds.md)

This library is on the left, beUI in Chrome on the right. Click a picture to play it. The numbers are
[explained here](../../README.md#how-close-it-is).

## Bar Chart

Grouped, stacked and horizontal bars that grow in, rescale and reorder with springs.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/bar-chart.still.webp" width="640" alt="Bar Chart, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/bar-chart.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/bar-chart.webp) · `beui::bar_chart` · feature `bar-chart` · difference 0.27, at worst 0.79

## Bump Chart

Animated rankings with curved paths, interactive rank dots, and tooltips.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/bump-chart.still.webp" width="640" alt="Bump Chart, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/bump-chart.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/bump-chart.webp) · `beui::bump_chart` · feature `bump-chart` · difference 0.42, at worst 1.58

## Candlestick Chart

Live OHLC candles with volume, a last-price line, and a crosshair readout.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/candlestick-chart.still.webp" width="640" alt="Candlestick Chart, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/candlestick-chart.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/candlestick-chart.webp) · `beui::candlestick_chart` · feature `candlestick-chart` · difference 0.28, at worst 0.33

> Candlestick Chart and Price Target Fan scale to cheap prices and small volumes. beUI pads its scales by at least 0.0001 and 0.5, which flattens a coin at 0.00000123 or a stock under a few dollars, against its own comment.

## Composition Chart

Stacked bar and area shares with period tooltips and a compact interactive legend.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/composition-chart.still.webp" width="640" alt="Composition Chart, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/composition-chart.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/composition-chart.webp) · `beui::composition_chart` · feature `composition-chart` · difference 0.35, at worst 0.78

## Donut Chart

Rounded share segments with a linked center readout and legend.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/donut-chart.still.webp" width="640" alt="Donut Chart, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/donut-chart.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/donut-chart.webp) · `beui::donut_chart` · feature `donut-chart` · difference 0.21, at worst 0.60

## Dot Histogram

Every event as one dot, piled by value. Drag across the pile to select a range, then watch the selected dots fly into a timeline by year.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/dot-histogram.still.webp" width="640" alt="Dot Histogram, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/dot-histogram.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/dot-histogram.webp) · `beui::dot_histogram` · feature `dot-histogram` · difference 0.24, at worst 1.26

> Dot Histogram: the card stays at the hovered column on the first hover. beUI's own card springs away to the corner until another column is hovered, against its own comment; seen in plain Chrome by the charts agent.

## Funnel Chart

Vertical and horizontal funnels with curved stages and animated number tooltips.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/funnel-chart.still.webp" width="640" alt="Funnel Chart, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/funnel-chart.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/funnel-chart.webp) · `beui::funnel_chart` · feature `funnel-chart` · difference 0.36, at worst 8.36

## Heat Calendar

Composable activity calendar with Grid, Legend, and Tooltip parts, controlled range selection, and UTC calendar dates. Supply weekly intensities to visualize activity and total a selected span.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/heat-calendar.still.webp" width="640" alt="Heat Calendar, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/heat-calendar.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/heat-calendar.webp) · `beui::heat_calendar` · feature `heat-calendar` · difference 0.10, at worst 1.14

> Heat Calendar keeps its tooltip when a range is locked. beUI's fades in and counts again, against its own comment that the number stays.

## Line Chart

Line and area charts that morph with your data, with a snapping crosshair and value tooltips.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/line-chart.still.webp" width="640" alt="Line Chart, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/line-chart.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/line-chart.webp) · `beui::line_chart` · feature `line-chart` · difference 0.59, at worst 0.76

## Liquidity Heatmap

Animated liquidity bands across price and time, with a price trace and depth tooltips.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/liquidity-heatmap.still.webp" width="640" alt="Liquidity Heatmap, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/liquidity-heatmap.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/liquidity-heatmap.webp) · `beui::liquidity_heatmap` · feature `liquidity-heatmap` · difference 0.87, at worst 2.36

## Order Book

Animated order book with bid and ask depth, spread, and volume balance.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/order-book.still.webp" width="640" alt="Order Book, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/order-book.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/order-book.webp) · `beui::order_book` · feature `order-book` · difference 0.37, at worst 0.58

## Price Target Fan

Composable price target chart with Header, Plot, SVG, Axes, History, Targets, Now, Cursor, and Tooltip parts. Supply dated price history and targets; scrub with a pointer or keyboard and customize the active readout.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/price-target-fan.still.webp" width="640" alt="Price Target Fan, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/price-target-fan.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/price-target-fan.webp) · `beui::price_target_fan` · feature `price-target-fan` · difference 0.53, at worst 1.53

> Returns Calendar and Price Target Fan darken the values in their tooltips on a light page. The chart sets --ink-l for this, but its tooltip is portaled out of the chart, so Chrome shows the bright color.

> Candlestick Chart and Price Target Fan scale to cheap prices and small volumes. beUI pads its scales by at least 0.0001 and 0.5, which flattens a coin at 0.00000123 or a stock under a few dollars, against its own comment.

## Returns Calendar

Composable monthly returns calendar with Grid and Tooltip parts, controlled month or year selections, and compounded totals. Supply your own years and monthly percentages.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/returns-calendar.still.webp" width="640" alt="Returns Calendar, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/returns-calendar.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/returns-calendar.webp) · `beui::returns_calendar` · feature `returns-calendar` · difference 0.53, at worst 0.62

> Returns Calendar and Price Target Fan darken the values in their tooltips on a light page. The chart sets --ink-l for this, but its tooltip is portaled out of the chart, so Chrome shows the bright color.

> Returns Calendar keeps its tooltip when a range is locked, and its focus ring at full strength on a dimmed month. beUI fades the tooltip in again and dims the ring with the month.

## Sankey Chart

Weighted flows between stages that draw in and morph with your data.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/sankey-chart.still.webp" width="640" alt="Sankey Chart, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/sankey-chart.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/sankey-chart.webp) · `beui::sankey_chart` · feature `sankey-chart` · difference 0.58, at worst 0.72

> Sankey Chart takes its real width at once. In beUI the links start from a 640px layout and spring into place, against its own comment.

## Sparkline

A compact inline trend for stat cards and tables, with a change badge and optional readout.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/sparkline.still.webp" width="640" alt="Sparkline, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/sparkline.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/sparkline.webp) · `beui::sparkline` · feature `sparkline` · difference 0.26, at worst 0.38

> Sparkline's line, dot and badge show the same sample with reduced motion. In beUI the line stays one sample behind.

## Status Bar

Animated status history with rounded bars and period tooltips.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/status-bar.still.webp" width="640" alt="Status Bar, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/status-bar.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/status-bar.webp) · `beui::status_bar` · feature `status-bar` · difference 0.18, at worst 0.55

> Status Bar keeps a pixel for each bar while there is room. In beUI the gaps leave nothing of a few hundred bars.

## Treemap

Proportional tiles that morph with your data, with value and share tooltips.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/treemap.still.webp" width="640" alt="Treemap, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/treemap.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/treemap.webp) · `beui::treemap` · feature `treemap` · difference 0.52, at worst 0.99

## Volume Profile

Animated volume by price, with point of control and value area highlights.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/volume-profile.still.webp" width="640" alt="Volume Profile, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/volume-profile.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/volume-profile.webp) · `beui::volume_profile` · feature `volume-profile` · difference 0.26, at worst 0.64

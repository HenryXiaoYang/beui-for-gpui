//! beUI's `tooltip-content.tsx`.

use super::{Format, XYChartLabels};
use crate::{number::NumberTicker, prelude::*};
use std::time::Duration;

/// One series at the inspected category.
#[derive(Clone, Debug, PartialEq)]
pub struct XYTooltipRow {
    /// The `id` of the series.
    pub id: SharedString,
    /// The `name` of the series.
    pub name: SharedString,
    /// The `color` of the series.
    pub color: Hsla,
    /// `None` where the series has a gap.
    pub value: Option<f64>,
}

/// The line height of 11px text in `text-xs`, which sets it as a ratio.
const LINE: f32 = 11. * 4. / 3.;

#[derive(IntoElement)]
pub(crate) struct TooltipContent {
    pub title: SharedString,
    pub rows: Vec<XYTooltipRow>,
    pub format: Format,
    pub total: Option<f64>,
    /// As small as what it says, for a readout that follows the pointer.
    pub compact: bool,
    pub labels: XYChartLabels,
}

impl RenderOnce for TooltipContent {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let format = self.format;
        let ticker = |value: f64| {
            let written = format(value);
            NumberTicker::new("value", value)
                // As the owner writes it, with its fractions and units.
                .format(move |_| written)
                .start_on_view(false)
                .duration(Duration::from_millis(200))
                .stagger(Duration::ZERO)
        };
        let gap = if self.compact { 4. } else { 6. };
        let line = || div().flex().items_center().gap_2().type_px(11., LINE);
        let no_data = self.labels.no_data;
        let count = self.rows.len();
        let height = (count as f32 * (LINE + gap) - gap).max(0.);
        // Placed one by one, because rows in a flow would each be rounded to device pixels.
        let rows = self.rows.into_iter().enumerate().map(|(index, row)| {
            let value = match row.value {
                Some(value) => ticker(value).into_any_element(),
                None => text(no_data.clone()).tabular().into_any_element(),
            };
            let name = text(row.name).truncate().id("name");
            line()
                .id(row.id)
                .child(div().flex_none().h_2p5().w_1().rounded_full().bg(row.color))
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .pr_3()
                        .text_color(theme.muted_foreground)
                        .child(name),
                )
                .child(div().flex_none().mono().child(value))
                .absolute()
                .left_0()
                .right_0()
                .top(px(index as f32 * (LINE + gap)))
        });
        let root = div().max_w_full();
        let root = if self.compact {
            root.min_w(px(144.))
        } else {
            root.w_56()
        };
        root.child(
            div()
                .mb(px(if self.compact { 6. } else { 8. }))
                .type_xs()
                .medium()
                .child(text(self.title).id("title")),
        )
        .child(div().relative().h(px(height)).children(rows))
        .children(self.total.map(|total| {
            line()
                .id("total")
                .mt(px(gap + 2.))
                .border_t_1()
                .border_color(theme.border)
                .pt_1p5()
                .child(
                    div()
                        .flex_1()
                        .text_color(theme.muted_foreground)
                        .child(text(self.labels.total).id("name")),
                )
                .child(div().mono().medium().child(ticker(total)))
        }))
    }
}

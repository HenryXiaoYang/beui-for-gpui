//! What the tooltip says.

use super::{Model, model::Column};
use crate::{format::to_fixed, number::NumberTicker, prelude::*};
use std::time::Duration;

/// The line height of 11px text in `text-xs`, which sets it as a ratio.
const LINE: f32 = 11. * 4. / 3.;
/// From one row to the next.
const STEP: f32 = LINE + 8.;

pub(super) fn content(model: &Model, column: &Column) -> impl IntoElement + use<> {
    let root = div().w(px(288.)).max_w_full().min_w_0().child(
        div()
            .mb_2()
            .type_xs()
            .medium()
            .child(text(column.id.clone())),
    );
    if !column.valid {
        return root.child(Incomplete(model.labels.incomplete.clone()));
    }
    let rows = model.data.series.iter().zip(&column.segments);
    let rows = rows.map(|(series, segment)| {
        let value = segment.value.unwrap_or(0.);
        let written = (model.format_value)(value);
        let share = to_fixed(segment.share, 1);
        let ticker = |id: &'static str, value: f64, written: SharedString| {
            NumberTicker::new(id, value)
                // As the owner writes it, with its fractions and units.
                .format(move |_| written)
                .start_on_view(false)
                .duration(Duration::from_millis(200))
                .stagger(Duration::ZERO)
        };
        Row {
            id: series.id.clone(),
            color: series.color,
            name: series.name.clone(),
            value: ticker("value", value, written),
            share: ticker("share", segment.share, share.into()).suffix("%"),
        }
    });
    // Placed one by one, because rows in a flow would each be rounded to device pixels.
    let rows = rows.enumerate().map(|(index, row)| {
        div()
            .absolute()
            .left_0()
            .right_0()
            .top(px(index as f32 * STEP))
            .child(row)
    });
    let height = model.data.series.len() as f32 * STEP - 8.;
    root.child(div().relative().h(px(height)).children(rows))
}

#[derive(IntoElement)]
struct Incomplete(SharedString);

impl RenderOnce for Incomplete {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .type_xs()
            .text_color(cx.theme().muted_foreground)
            .child(text(self.0))
    }
}

#[derive(IntoElement)]
struct Row {
    id: SharedString,
    color: Hsla,
    name: SharedString,
    value: NumberTicker,
    share: NumberTicker,
}

impl RenderOnce for Row {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .id(self.id)
            .flex()
            .items_center()
            .gap_2()
            .type_px(11., LINE)
            .child(div().flex_none().size_1p5().rounded_full().bg(self.color))
            .child(div().min_w_0().flex_1().child(text(self.name).truncate()))
            .child(
                div()
                    .flex_none()
                    .max_w(px(112.))
                    .overflow_hidden()
                    .text_color(cx.theme().muted_foreground)
                    .child(self.value),
            )
            .child(
                div()
                    .flex_none()
                    .w_12()
                    .flex()
                    .justify_end()
                    .mono()
                    .child(self.share),
            )
    }
}

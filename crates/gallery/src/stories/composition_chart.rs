use beui::{
    composition_chart::{CompositionChart, CompositionChartView, CompositionSeries},
    format::NumberFormat,
    prelude::*,
};
use jiff::{ToSpan as _, civil::date};

pub fn story(_: &mut Window, cx: &mut App) -> AnyElement {
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap_10()
        .child(chart("bar", CompositionChartView::Bar))
        .child(
            div()
                .border_t_1()
                .border_color(cx.theme().border)
                .pt_10()
                .child(chart("area", CompositionChartView::Area)),
        )
        .into_any_element()
}

fn chart(id: &'static str, view: CompositionChartView) -> CompositionChart {
    let periods = (0..36).map(|day| {
        let day = date(2026, 8, 1) + i64::from(day).days();
        day.strftime("%b %-d").to_string()
    });
    CompositionChart::new(id, series(), periods)
        .view(view)
        .aria_label("Illustrative acquisition channel shares")
        .format_value(|value| format!("{} visits", NumberFormat::new().format(value)))
}

/// Illustrative acquisition data. The library itself never makes up observations.
fn series() -> impl Iterator<Item = CompositionSeries> {
    let rows = [
        ("organic", "Organic search", 0x2563eb, 46., -0.45),
        ("direct", "Direct", 0x38bdf8, 24., 0.12),
        ("referral", "Referrals", 0x0d9488, 10., 0.32),
        ("social", "Social", 0xfbbf24, 12., 0.06),
        ("email", "Email", 0xf472b6, 5., 0.09),
        ("other", "Other", 0xa1a1aa, 3., 0.02),
    ];
    rows.into_iter()
        .enumerate()
        .map(|(i, (id, name, color, base, trend))| {
            let values = (0..36).map(move |day| {
                let day = f64::from(day);
                let wave = (day * 1.7 + i as f64 * 2.).sin() * f64::min(base / 3., 5.);
                beui::format::round((base + day * trend + wave) * 120.)
            });
            CompositionSeries::new(id, name, rgb(color), values)
        })
}

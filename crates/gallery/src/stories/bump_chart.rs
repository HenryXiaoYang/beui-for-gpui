use beui::{
    bump_chart::{BumpChart, BumpChartLegend, BumpChartPlot, BumpChartSeries},
    button::{Button, ButtonSize, ButtonVariant},
    font,
    prelude::*,
};

const PERIODS: [&str; 6] = ["Apr", "May", "Jun", "Jul", "Aug", "Sep"];
const PRODUCTS: [(&str, &str, u32); 5] = [
    ("studio", "Studio", 0x0285f7),
    ("canvas", "Canvas", 0x0d9488),
    ("layers", "Layers", 0xf59e0b),
    ("orbit", "Orbit", 0x16a34a),
    ("frame", "Frame", 0xf43f5e),
];
/// Illustrative rankings.
const RANKS: [[u32; 6]; 5] = [
    [4, 3, 2, 3, 2, 1],
    [1, 1, 3, 2, 1, 2],
    [3, 2, 1, 1, 3, 3],
    [2, 4, 5, 4, 5, 4],
    [5, 5, 4, 5, 4, 5],
];

/// Every period has each rank once.
fn shuffled(cx: &mut App) -> [[u32; 6]; 5] {
    let mut out = [[0; 6]; 5];
    for period in 0..PERIODS.len() {
        let mut ranks = [1, 2, 3, 4, 5];
        for i in (1..ranks.len()).rev() {
            let j = (beui::env::random(cx) * (i + 1) as f32) as usize;
            ranks.swap(i, j);
        }
        for (row, rank) in out.iter_mut().zip(ranks) {
            row[period] = rank;
        }
    }
    out
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let ranks = window.use_keyed_state("ranks", cx, |_, _| RANKS);
    let series = PRODUCTS.iter().zip(*ranks.read(cx));
    let series = series.map(|((id, name, color), ranks)| {
        BumpChartSeries::new(*id, *name, ranks).color(rgb(*color))
    });
    let series: Vec<_> = series.collect();
    let small = || div().text_color(theme.muted_foreground);
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap_6()
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_4()
                .px_2()
                .child(
                    div()
                        .child(
                            div()
                                .font_family(font::DISPLAY)
                                .type_sm()
                                .medium()
                                .child(text("The leaderboard")),
                        )
                        .child(
                            small()
                                .mt_1()
                                .type_xs()
                                .child(text("Five products. Six months. Every move.")),
                        ),
                )
                .child(
                    Button::new("shuffle")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .flex_none()
                        .gap_2()
                        .child(lucide::SHUFFLE.size_3p5())
                        .label("Shuffle rankings")
                        .on_click(move |_, _, cx| {
                            let next = shuffled(cx);
                            ranks.write(cx, next);
                        }),
                ),
        )
        .child(
            BumpChart::new("leaderboard", series, PERIODS)
                .aria_label("Illustrative product rankings, April to September")
                .child(BumpChartPlot::new())
                .child(BumpChartLegend::new()),
        )
        .child(
            small()
                .type_ratio(11.)
                .flex()
                .justify_center()
                .child(text("Inspect a dot for details · Select to pin a product")),
        )
        .into_any_element()
}

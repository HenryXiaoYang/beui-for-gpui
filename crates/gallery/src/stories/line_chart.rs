use beui::{
    button::{Button, ButtonSize, ButtonVariant},
    format::to_fixed,
    line_chart::{LineChart, LineChartSeries, LineChartVariant},
    prelude::*,
    tabs::{Tab, Tabs, TabsVariant},
};
use std::time::Duration;

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

struct Stage {
    variant: SharedString,
    seed: u64,
    loading: bool,
}

/// Illustrative revenue, the same for the same seed.
fn make_series(seed: u64) -> [LineChartSeries; 3] {
    let mut state = seed;
    let mut walk = |start: f64, drift: f64| {
        let mut value = start;
        MONTHS.map(|_| {
            state = state * 16807 % 2147483647;
            let random = state as f64 / 2147483647.;
            value = (value + drift + (random - 0.45) * 9.).max(4.);
            (value * 10.).round() / 10.
        })
    };
    [
        LineChartSeries::new("this-year", "This year", rgb(0x2563eb), walk(38., 2.4)),
        LineChartSeries::new("last-year", "Last year", rgb(0xa1a1aa), walk(32., 1.2)),
        LineChartSeries::new(
            "target",
            "Target",
            rgb(0x0d9488),
            (0..12).map(|i| 36. + f64::from(i) * 2.5),
        ),
    ]
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let stage = window.use_keyed_state("line-chart-stage", cx, |_, _| Stage {
        variant: "area".into(),
        seed: 7,
        loading: false,
    });
    let (variant, seed, loading) = {
        let stage = stage.read(cx);
        (stage.variant.clone(), stage.seed, stage.loading)
    };
    let (pick, renew, reload) = (stage.clone(), stage.clone(), stage);
    let next = |seed: u64| seed * 48271 % 2147483647;
    let tab = |value: &'static str, label: &'static str| {
        Tab::new(value, label)
            .indicator_color(theme.background)
            .selected_color(theme.foreground)
    };
    let button = |id: &'static str, label: &'static str| {
        Button::new(id)
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .label(label)
            .disabled(loading)
    };
    let tabs = Tabs::new("variant")
        .variant(TabsVariant::Pill)
        .aria_label("Chart style")
        .value(variant.clone())
        .on_change(move |value, _, cx| {
            pick.update(cx, |stage, cx| {
                stage.variant = value.clone();
                cx.notify();
            });
        })
        .tab(tab("line", "Line"))
        .tab(tab("area", "Area"));
    let heading = div()
        .flex()
        .flex_col()
        .gap_1()
        .child(div().type_sm().medium().child(text("Monthly revenue")))
        .child(
            div()
                .type_xs()
                .text_color(theme.muted_foreground)
                .child(text("Demo data, in thousands of dollars")),
        );
    let controls = div()
        .flex()
        .items_center()
        .gap_2()
        .child(tabs)
        .child(button("new-data", "New data").on_click(move |_, _, cx| {
            renew.update(cx, |stage, cx| {
                stage.seed = next(stage.seed);
                cx.notify();
            });
        }))
        .child(button("reload", "Reload").on_click(move |_, _, cx| {
            // In place of a request: show that it loads, then new data.
            reload.update(cx, |stage, cx| {
                stage.loading = true;
                cx.notify();
                cx.spawn(async move |stage, cx| {
                    let timer = cx.background_executor().timer(Duration::from_millis(1800));
                    timer.await;
                    stage
                        .update(cx, |stage, cx| {
                            stage.seed = next(stage.seed);
                            stage.loading = false;
                            cx.notify();
                        })
                        .ok();
                })
                .detach();
            });
        }));
    div()
        .w_full()
        .max_w(px(768.))
        .flex()
        .flex_col()
        .gap_5()
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_3()
                .child(heading)
                .child(controls),
        )
        .child(
            LineChart::new("revenue", make_series(seed), MONTHS)
                .variant(if variant == "area" {
                    LineChartVariant::Area
                } else {
                    LineChartVariant::Line
                })
                .loading(loading)
                .aria_label("Illustrative monthly revenue")
                .format_value(|value| format!("${}K", to_fixed(value, 1)))
                .format_tick(|value| match value {
                    0. => "$0".to_owned(),
                    value => format!("${value}K"),
                }),
        )
        .into_any_element()
}

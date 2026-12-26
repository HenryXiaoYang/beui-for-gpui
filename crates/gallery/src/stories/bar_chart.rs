use beui::{
    bar_chart::{BarChart, BarChartLayout, BarChartOrientation, BarChartSeries, BarChartSort},
    button::{Button, ButtonSize, ButtonVariant},
    prelude::*,
    tabs::{Tab, Tabs, TabsVariant},
};

const REGIONS: [&str; 6] = [
    "North America",
    "Europe",
    "Asia Pacific",
    "Latin America",
    "Middle East",
    "Africa",
];

struct Stage {
    layout: SharedString,
    orientation: SharedString,
    sorted: bool,
    seed: u64,
}

/// Illustrative revenue, the same for the same seed.
fn make_series(seed: u64) -> [BarChartSeries; 3] {
    let mut state = seed;
    let mut row = |base: f64| {
        [1., 0.85, 0.7, 0.4, 0.3, 0.2].map(|scale| {
            state = state * 16807 % 2147483647;
            let random = state as f64 / 2147483647.;
            (base * scale * (0.55 + random)).round()
        })
    };
    [
        BarChartSeries::new("subscriptions", "Subscriptions", rgb(0x2563eb), row(120.)),
        BarChartSeries::new("services", "Services", rgb(0x38bdf8), row(70.)),
        BarChartSeries::new("marketplace", "Marketplace", rgb(0x0d9488), row(45.)),
    ]
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let stage = window.use_keyed_state("bar-chart-stage", cx, |_, _| Stage {
        layout: "grouped".into(),
        orientation: "vertical".into(),
        sorted: false,
        seed: 11,
    });
    let (layout, orientation, sorted, seed) = {
        let stage = stage.read(cx);
        let (layout, orientation) = (stage.layout.clone(), stage.orientation.clone());
        (layout, orientation, stage.sorted, stage.seed)
    };
    let set = |change: fn(&mut Stage, &SharedString)| {
        let stage = stage.clone();
        move |value: &SharedString, _: &mut Window, cx: &mut App| {
            stage.update(cx, |stage, cx| {
                change(stage, value);
                cx.notify();
            });
        }
    };
    let tab = |value: &'static str, label: &'static str| {
        Tab::new(value, label)
            .indicator_color(theme.background)
            .selected_color(theme.foreground)
    };
    let layouts = Tabs::new("layout")
        .variant(TabsVariant::Pill)
        .aria_label("Layout")
        .value(layout.clone())
        .on_change(set(|stage, value| stage.layout = value.clone()))
        .tab(tab("grouped", "Grouped"))
        .tab(tab("stacked", "Stacked"));
    let orientations = Tabs::new("orientation")
        .variant(TabsVariant::Pill)
        .aria_label("Orientation")
        .value(orientation.clone())
        .on_change(set(|stage, value| stage.orientation = value.clone()))
        .tab(tab("vertical", "Vertical"))
        .tab(tab("horizontal", "Horizontal"));
    let button = |id: &'static str, label: &'static str| {
        Button::new(id)
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .label(label)
    };
    let sort = set(|stage, _| stage.sorted = !stage.sorted);
    let renew = set(|stage, _| stage.seed = stage.seed * 48271 % 2147483647);
    let none = SharedString::default();
    let nothing = none.clone();
    div()
        .w_full()
        .max_w(px(768.))
        .flex()
        .flex_col()
        .gap_5()
        .child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(div().type_sm().medium().child(text("Revenue by region")))
                        .child(
                            div()
                                .type_xs()
                                .text_color(theme.muted_foreground)
                                .child(text("Demo data, in thousands of dollars")),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(layouts)
                        .child(orientations)
                        .child(
                            button("sort", "Sort by total")
                                .when(sorted, |this| {
                                    this.bg(theme.muted).text_color(theme.foreground)
                                })
                                .on_click(move |_, window, cx| sort(&none, window, cx)),
                        )
                        .child(
                            button("new-data", "New data")
                                .on_click(move |_, window, cx| renew(&nothing, window, cx)),
                        ),
                ),
        )
        .child(
            BarChart::new(orientation.clone(), make_series(seed), REGIONS)
                .layout(if layout == "stacked" {
                    BarChartLayout::Stacked
                } else {
                    BarChartLayout::Grouped
                })
                .orientation(if orientation == "horizontal" {
                    BarChartOrientation::Horizontal
                } else {
                    BarChartOrientation::Vertical
                })
                .sort(if sorted {
                    BarChartSort::Descending
                } else {
                    BarChartSort::None
                })
                .aria_label("Illustrative revenue by region")
                .format_value(|value| format!("${value}K"))
                .format_tick(|value| match value {
                    0. => "$0".to_owned(),
                    value => format!("${value}K"),
                }),
        )
        .into_any_element()
}

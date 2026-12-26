use beui::{
    format::NumberFormat,
    prelude::*,
    tabs::{Tab, Tabs},
    treemap::{Treemap, TreemapLegend, TreemapNode, TreemapPlot, TreemapTooltip},
};

// Illustrative portfolio values only.
const GROUPS: [(&str, &str, u32, [&str; 3]); 4] = [
    (
        "technology",
        "Technology",
        0x3454b5,
        ["AAPL", "MSFT", "NVDA"],
    ),
    ("healthcare", "Healthcare", 0x087e6c, ["LLY", "UNH", "JNJ"]),
    ("finance", "Finance", 0x7c3db5, ["JPM", "V", "BAC"]),
    ("energy", "Energy", 0xa35318, ["XOM", "CVX", "SHEL"]),
];
const QUARTERS: [(&str, &str, [u32; 12]); 3] = [
    (
        "q1",
        "Q1",
        [210, 190, 130, 128, 85, 45, 80, 95, 30, 74, 62, 44],
    ),
    (
        "q2",
        "Q2",
        [170, 220, 175, 108, 50, 60, 90, 75, 56, 68, 69, 34],
    ),
    (
        "q3",
        "Q3",
        [260, 205, 155, 100, 95, 46, 140, 150, 0, 40, 50, 25],
    ),
];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let quarter = window.use_keyed_state("quarter", cx, |_, _| SharedString::from("q1"));
    let selected = quarter.read(cx).clone();
    let values = QUARTERS
        .iter()
        .find(|(id, ..)| *id == selected.as_ref())
        .map_or([0; 12], |(_, _, values)| *values);
    let data =
        GROUPS
            .iter()
            .zip(values.chunks(3))
            .map(|((id, label, color, companies), values)| {
                let leaves = companies.iter().zip(values).map(|(company, value)| {
                    TreemapNode::leaf(*company, *company, f64::from(*value) * 1000.)
                });
                TreemapNode::group(*id, *label, leaves).color(rgb(*color))
            });
    let tabs = QUARTERS.iter().fold(
        Tabs::new("quarters")
            .value(selected.clone())
            .on_change(move |value, _, cx| quarter.write(cx, value.clone()))
            .aria_label("Portfolio quarter")
            .list_style(|style| style.bg(theme.muted)),
        |tabs, (id, label, _)| {
            tabs.tab(
                Tab::new(*id, *label)
                    .indicator_color(theme.background)
                    .selected_color(theme.foreground)
                    .min_h_8()
                    .px_3()
                    .py_1p5()
                    .type_xs(),
            )
        },
    );
    let wide = window.viewport_size().width >= px(640.);
    div()
        .w_full()
        .max_w(px(672.))
        .min_w_0()
        .pt_2()
        // In beUI the last part has a margin below it as well.
        .pb_6()
        .child(
            div()
                .mb_5()
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(div().type_sm().medium().child(text("Portfolio allocation")))
                        .child(
                            div()
                                .type_xs()
                                .text_color(theme.muted_foreground)
                                .child(text("Demo data")),
                        ),
                )
                .child(div().flex_none().child(tabs)),
        )
        .child(
            Treemap::new("allocation", data)
                .aria_label("Portfolio allocation")
                .format_value(|value| {
                    NumberFormat::new()
                        .currency("$")
                        .compact()
                        .max_decimals(1)
                        .format(value)
                })
                .child(TreemapPlot::new().h(px(if wide { 320. } else { 288. })))
                .child(TreemapTooltip::new())
                .child(TreemapLegend::new()),
        )
        .into_any_element()
}

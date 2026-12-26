use beui::{
    donut_chart::{DonutChart, DonutChartCenter, DonutChartLegend, DonutChartPlot, DonutSegment},
    format::NumberFormat,
    prelude::*,
};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    // Illustrative figures only.
    let segments = [
        DonutSegment::new("team", "Team", rgb(0x2563eb), 42_900.),
        DonutSegment::new("business", "Business", rgb(0x38bdf8), 31_250.),
        DonutSegment::new("enterprise", "Enterprise", rgb(0x0d9488), 22_600.),
        DonutSegment::new("starter", "Starter", rgb(0xfbbf24), 18_400.),
    ];
    let state = window.use_keyed_state("selected", cx, |_, _| None::<SharedString>);
    let selected = state.read(cx).clone();
    let name = segments
        .iter()
        .find(|segment| Some(&segment.id) == selected.as_ref())
        .map(|segment| segment.name.clone());
    let line = match name {
        Some(name) => format!("Filtering by {name}"),
        None => "Select a plan to filter".to_string(),
    };
    let wide = window.viewport_size().width >= px(640.);
    let plot = DonutChartPlot::new().child(DonutChartCenter::new().total_label("Monthly revenue"));
    let layout = div()
        .flex()
        .gap_6()
        .map(|this| {
            if wide {
                this.items_center()
            } else {
                this.flex_col()
            }
        })
        .child(
            div()
                .min_w_0()
                .map(|this| {
                    if wide {
                        this.w(px(240.))
                    } else {
                        this.w_full()
                    }
                })
                .child(plot),
        )
        .child(
            div()
                .min_w_0()
                .when(wide, |this| this.flex_1())
                .child(DonutChartLegend::new()),
        );
    div()
        .w_full()
        .max_w(px(576.))
        .flex()
        .flex_col()
        .gap_3()
        .child(
            DonutChart::new("revenue", segments)
                .format_value(|value| NumberFormat::new().currency("$").decimals(0).format(value))
                .aria_label("Monthly revenue by plan")
                .selected(selected)
                .on_select(move |id, _, cx| {
                    state.update(cx, |selected, cx| {
                        *selected = (selected.as_ref() != Some(id)).then(|| id.clone());
                        cx.notify();
                    })
                })
                .child(layout),
        )
        .child(
            div()
                .px_1()
                .type_xs()
                .text_color(cx.theme().muted_foreground)
                .child(text(line)),
        )
        .into_any_element()
}

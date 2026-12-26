use beui::{
    plinko::Plinko,
    prelude::*,
    tabs::{Tab, Tabs, TabsVariant},
};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let rows = window.use_keyed_state("rows", cx, |_, _| SharedString::from("12"));
    // The score and the number of balls.
    let score = window.use_keyed_state("score", cx, |_, _| (0., 0));
    let (total, drops) = *score.read(cx);
    let theme = *cx.theme();
    let current = rows.read(cx).clone();
    let count = current.parse().unwrap_or(12);
    let mut tabs = Tabs::new("tabs").value(current).variant(TabsVariant::Pill);
    for rows in ["8", "12", "16"] {
        tabs = tabs.tab(Tab::new(rows, format!("{rows} rows")));
    }
    div()
        .flex()
        .flex_col()
        .items_center()
        .w_full()
        .max_w(px(576.))
        .gap_3()
        .child(tabs.on_change(move |value, _, cx| {
            let value = value.clone();
            rows.update(cx, |rows, cx| {
                *rows = value;
                cx.notify();
            });
        }))
        .child(
            div()
                .w_full()
                .text_center()
                .type_sm()
                .text_color(theme.muted_foreground)
                .child(
                    rich_text([
                        span("Score "),
                        span(total.to_string())
                            .weight(gpui::FontWeight::MEDIUM)
                            .color(theme.foreground),
                        span(format!(
                            " \u{b7} {drops} {}",
                            if drops == 1 { "ball" } else { "balls" }
                        )),
                    ])
                    .tabular(),
                ),
        )
        .child(
            Plinko::new("plinko")
                .rows(count)
                .on_land(move |_, value, _, cx| {
                    let value = value.number().unwrap_or(0.);
                    score.update(cx, |(total, drops), cx| {
                        *total += value;
                        *drops += 1;
                        cx.notify();
                    });
                }),
        )
        .into_any_element()
}

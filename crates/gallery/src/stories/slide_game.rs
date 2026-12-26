use beui::{format::to_fixed, prelude::*, slide_game::SlideGame};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let profit = window.use_keyed_state("profit", cx, |_, _| 0f64);
    let theme = *cx.theme();
    let sum = *profit.read(cx);
    let sign = if sum >= 0. { "+" } else { "−" };
    let shown = format!("{sign}${}", to_fixed(sum.abs(), 2));
    let score = rich_text([
        span("Session profit "),
        span(shown)
            .weight(gpui::FontWeight::MEDIUM)
            .color(theme.foreground),
    ]);
    div()
        .flex()
        .flex_col()
        .items_center()
        .w_full()
        .max_w(px(768.))
        .gap_3()
        .child(
            div()
                .w_full()
                .text_center()
                .type_sm()
                .text_color(theme.muted_foreground)
                .child(score.tabular()),
        )
        .child(
            SlideGame::new("slide").on_result(move |result, target, bet, _, cx| {
                let won = if result >= target {
                    bet * (target - 1.)
                } else {
                    -bet
                };
                profit.update(cx, |profit, cx| {
                    *profit += won;
                    cx.notify();
                });
            }),
        )
        .into_any_element()
}

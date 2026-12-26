use beui::{
    crash::{CrashBalloon, format_multiplier},
    prelude::*,
};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let best = window.use_keyed_state("best", cx, |_, _| 0f64);
    let theme = *cx.theme();
    let score = rich_text([
        span("Best cash out "),
        span(format_multiplier(*best.read(cx)))
            .weight(gpui::FontWeight::MEDIUM)
            .color(theme.foreground),
    ]);
    div()
        .flex()
        .flex_col()
        .items_center()
        .w_full()
        .max_w(px(448.))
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
            CrashBalloon::new("crash").on_cash_out(move |multiplier, _, cx| {
                best.update(cx, |best, cx| {
                    *best = best.max(multiplier);
                    cx.notify();
                });
            }),
        )
        .into_any_element()
}

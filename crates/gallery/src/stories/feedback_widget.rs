use beui::{feedback_widget::FeedbackWidget, prelude::*};
use std::time::Duration;

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let attempts = window.use_keyed_state("attempts", cx, |_, _| 0);
    let bar = |strength| {
        div()
            .h_2p5()
            .rounded_full()
            .bg(alpha(theme.muted_foreground, strength))
    };
    let page = div()
        .relative()
        .h_80()
        .w_full()
        .max_w(px(448.))
        .rounded_2xl()
        .border_1()
        .border_color(theme.border)
        .bg(theme.background)
        .child(
            div()
                .border_b_1()
                .border_color(theme.border)
                .px_5()
                .py_3()
                .child(bar(0.2).w_24()),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .p_5()
                .child(bar(0.15).w(gpui::relative(0.75)))
                .child(bar(0.15).w(gpui::relative(0.5)))
                .child(
                    div()
                        .h_24()
                        .w_full()
                        .rounded_2xl()
                        .bg(alpha(theme.muted_foreground, 0.06)),
                )
                .child(bar(0.15).w(gpui::relative(2. / 3.))),
        )
        .child(FeedbackWidget::new("feedback").on_submit(move |_, _, cx| {
            let attempts = attempts.clone();
            cx.spawn(async move |cx| {
                let timer = cx.background_executor().timer(Duration::from_millis(900));
                timer.await;
                let first = attempts.update(cx, |attempts, _| {
                    *attempts += 1;
                    *attempts == 1
                });
                if first {
                    Err("Preview submission failed")
                } else {
                    Ok(())
                }
            })
        }));
    page.into_any_element()
}

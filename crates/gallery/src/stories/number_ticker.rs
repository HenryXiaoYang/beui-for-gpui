use beui::{
    number::{NumberFormat, NumberTicker},
    prelude::*,
    text::tracking,
};
use std::time::Duration;

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    let users = window.use_keyed_state("users", cx, |_, cx: &mut gpui::Context<f64>| {
        cx.spawn(async move |users, cx| {
            loop {
                let timer = cx.background_executor().timer(Duration::from_millis(2500));
                timer.await;
                let more = users.update(cx, |users, cx| {
                    *users += f64::from((beui::env::random(cx) * 50.).floor());
                    cx.notify();
                });
                if more.is_err() {
                    break;
                }
            }
        })
        .detach();
        48273.
    });
    let caption = |line: &'static str| div().type_xs().text_color(muted).child(text(line));
    let preview = div()
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .child(caption("Active users"))
        .child(
            NumberTicker::new("ticker", *users.read(cx))
                .format(|value| NumberFormat::new().format(value))
                .tracking(tracking::TIGHT)
                .type_4xl()
                .semibold(),
        )
        .child(caption("live · updates every 2.5s"));
    // What the preview doesn't show.
    let more = div()
        .absolute()
        .left(px(8.))
        .top(px(196.))
        .flex()
        .gap_6()
        .child(
            NumberTicker::new("price", 1234.5)
                .decimals(2)
                .grouped(true)
                .prefix("$")
                .suffix(" USD")
                .blur(true),
        )
        .child(
            NumberTicker::new("padded", 7.)
                .pad(4)
                .animate_on_mount(false),
        );
    div()
        .size_full()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .child(preview)
        .child(more)
        .into_any_element()
}

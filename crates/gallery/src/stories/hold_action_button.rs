use beui::{
    expanding_arrow_button::{HoldActionButton, HoldFill},
    prelude::*,
};
use std::time::Duration;

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let confirmed = window.use_keyed_state("confirmed", cx, |_, _| false);
    let caption = if *confirmed.read(cx) {
        "Action confirmed"
    } else {
        "Release early to cancel"
    };
    let confirm = move |_: &mut Window, cx: &mut App| {
        confirmed.update(cx, |confirmed, cx| {
            *confirmed = true;
            cx.notify();
            cx.spawn(async move |confirmed, cx| {
                let timer = cx.background_executor().timer(Duration::from_millis(1800));
                timer.await;
                confirmed
                    .update(cx, |confirmed, cx| {
                        *confirmed = false;
                        cx.notify();
                    })
                    .ok();
            })
            .detach();
        });
    };
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_3()
        .child(
            HoldActionButton::new("vertical")
                .label("Hold for vertical fill")
                .on_hold_complete(confirm.clone()),
        )
        .child(
            HoldActionButton::new("horizontal")
                .fill(HoldFill::Horizontal)
                .label("Hold for horizontal fill")
                .on_hold_complete(confirm),
        )
        .child(
            div()
                .h_4()
                .type_xs()
                .text_color(cx.theme().muted_foreground)
                .child(text(caption)),
        )
        .into_any_element()
}

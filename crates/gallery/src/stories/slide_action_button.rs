use beui::{expanding_arrow_button::SlideActionButton, prelude::*};
use std::time::Duration;

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let continued = window.use_keyed_state("continued", cx, |_, _| false);
    let caption = if *continued.read(cx) {
        "Action completed"
    } else {
        "Drag the arrow to the end"
    };
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .child(
            SlideActionButton::new("continue")
                .label("Slide to continue")
                .complete_label("Ready")
                .on_complete(move |_, cx| {
                    continued.update(cx, |continued, cx| {
                        *continued = true;
                        cx.notify();
                        cx.spawn(async move |continued, cx| {
                            let timer = cx.background_executor().timer(Duration::from_millis(1800));
                            timer.await;
                            continued
                                .update(cx, |continued, cx| {
                                    *continued = false;
                                    cx.notify();
                                })
                                .ok();
                        })
                        .detach();
                    });
                }),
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

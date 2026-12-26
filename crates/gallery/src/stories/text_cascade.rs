use beui::{prelude::*, text_animation::TextCascade};
use std::time::Duration;

const PHRASES: [&str; 3] = ["Install skills", "Open settings", "Ship updates"];
const INTERVAL: Duration = Duration::from_millis(2400);

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let phrase = window.use_keyed_state("phrase", cx, |_, cx| {
        cx.spawn(async move |phrase, cx| {
            loop {
                cx.background_executor().timer(INTERVAL).await;
                let next = phrase.update(cx, |phrase: &mut usize, cx| {
                    *phrase += 1;
                    cx.notify();
                });
                if next.is_err() {
                    break;
                }
            }
        })
        .detach();
        0
    });
    let phrase = *phrase.read(cx);
    div()
        .flex()
        .w_full()
        .justify_center()
        .type_lg()
        .medium()
        .child(TextCascade::new("phrase", PHRASES[phrase % PHRASES.len()]))
        .into_any_element()
}

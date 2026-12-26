use beui::{
    button::{ButtonState, ButtonVariant, StatefulButton},
    prelude::*,
};
use gpui::Entity;
use std::time::Duration;

/// Works for a while, says how it went, and is idle again.
fn run(state: &Entity<ButtonState>, outcome: ButtonState, cx: &mut App) {
    state.update(cx, |state, cx| {
        *state = ButtonState::Loading;
        cx.notify();
        cx.spawn(async move |state, cx| {
            for (ms, next) in [(1400, outcome), (1800, ButtonState::Idle)] {
                let timer = cx.background_executor().timer(Duration::from_millis(ms));
                timer.await;
                let update = state.update(cx, |state, cx| {
                    *state = next;
                    cx.notify();
                });
                if update.is_err() {
                    return;
                }
            }
        })
        .detach();
    });
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let ok = window.use_keyed_state("ok", cx, |_, _| ButtonState::Idle);
    let err = window.use_keyed_state("err", cx, |_, _| ButtonState::Idle);
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_3()
        .child(
            StatefulButton::new("save")
                .state(*ok.read(cx))
                .label("Save changes")
                .loading_text("Saving")
                .success_text("Saved")
                .icon(lucide::ARROW_RIGHT)
                .on_click(move |_, _, cx| run(&ok, ButtonState::Success, cx)),
        )
        .child(
            StatefulButton::new("submit")
                .state(*err.read(cx))
                .variant(ButtonVariant::Secondary)
                .label("Submit")
                .loading_text("Submitting")
                .error_text("Failed")
                .on_click(move |_, _, cx| run(&err, ButtonState::Error, cx)),
        )
        .into_any_element()
}

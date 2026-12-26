use beui::{
    delete_button::{DeleteButton, DeleteButtonHandle},
    prelude::*,
};
use gpui::{Div, Stateful, Task};
use std::time::Duration;

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let handle = window.use_keyed_state("handle", cx, |_, _| DeleteButtonHandle::default());
    let handle = handle.read(cx).clone();
    // Presses the bin, then the tick, then lets the spinner and the check play out.
    let (tick, stage) = autoplay(1500, window, cx);
    if tick {
        handle.press(window, cx);
    }
    stage
        .child(DeleteButton::new("delete").sound().handle(&handle))
        .into_any_element()
}

#[derive(Default)]
struct Autoplay {
    focused: bool,
    paused: bool,
    due: bool,
    timer: Option<Task<()>>,
}

/// The preview's `useAutoplay`: whether to take the next step, and the stage that pauses it while
/// the pointer or the focus is in it.
fn autoplay(milliseconds: u64, window: &mut Window, cx: &mut App) -> (bool, Stateful<Div>) {
    let state = window.use_keyed_state("autoplay", cx, |_, _| Autoplay::default());
    let focus = window.use_keyed_state("stage-focus", cx, |_, cx| cx.focus_handle());
    let focus = focus.read(cx).clone();
    let focused = focus.contains_focused(window, cx);
    let still = motion::reduced_motion(cx);
    let due = state.update(cx, |state, cx| {
        if state.focused != focused {
            state.focused = focused;
            state.paused = focused;
        }
        if state.paused || still {
            state.timer = None;
        } else if state.timer.is_none() {
            state.timer = Some(cx.spawn(async move |this, cx| {
                loop {
                    let interval = Duration::from_millis(milliseconds);
                    cx.background_executor().timer(interval).await;
                    let next = this.update(cx, |state, cx| {
                        state.due = true;
                        cx.notify();
                    });
                    if next.is_err() {
                        break;
                    }
                }
            }));
        }
        std::mem::take(&mut state.due)
    });
    let stage = div()
        .id("stage")
        .track_focus(&focus)
        .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
        .on_hover(move |hovered, _, cx| {
            state.update(cx, |state, cx| {
                state.paused = *hovered;
                cx.notify();
            })
        });
    (due, stage)
}

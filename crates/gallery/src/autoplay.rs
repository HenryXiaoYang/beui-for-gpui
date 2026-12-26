use beui::prelude::*;
use gpui::{Context, Div, Stateful, Task};
use std::time::Duration;

#[derive(Default)]
struct Autoplay {
    focused: bool,
    paused: bool,
    /// Whether the interval has passed since the last frame.
    due: bool,
    timer: Option<Task<()>>,
}

impl Autoplay {
    fn pause(&mut self, paused: bool, interval: Duration, cx: &mut Context<Self>) {
        self.paused = paused || motion::reduced_motion(cx);
        self.timer = (!self.paused).then(|| {
            cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(interval).await;
                    let next = this.update(cx, |this, cx| {
                        this.due = true;
                        cx.notify();
                    });
                    if next.is_err() {
                        break;
                    }
                }
            })
        });
    }
}

/// The previews' `useAutoplay`: whether to take the next step, and the stage that pauses it while
/// the pointer or the focus is in it.
pub fn autoplay(interval: f32, window: &mut Window, cx: &mut App) -> (bool, Stateful<Div>) {
    let interval = Duration::from_secs_f32(interval);
    let state = window.use_keyed_state("autoplay", cx, |_, cx| {
        let mut state = Autoplay::default();
        state.pause(false, interval, cx);
        state
    });
    let focus = window.use_keyed_state("stage-focus", cx, |_, cx| cx.focus_handle());
    let focus = focus.read(cx).clone();
    let focused = focus.contains_focused(window, cx);
    let tick = state.update(cx, |state, cx| {
        if state.focused != focused {
            state.focused = focused;
            state.pause(focused, interval, cx);
        }
        std::mem::take(&mut state.due) && !state.paused
    });
    let stage = div()
        .id("stage")
        .track_focus(&focus)
        .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
        .on_hover(move |hovered, _, cx| {
            state.update(cx, |state, cx| state.pause(*hovered, interval, cx))
        });
    (tick, stage)
}

use beui::{
    poll_vote::{PollOption, PollVote},
    prelude::*,
};
use gpui::{Div, Stateful, Task};
use std::time::Duration;

/// Vote, move the vote, clear; then vote again.
const STEPS: [Option<&str>; 6] = [
    None,
    Some("springs"),
    Some("both"),
    None,
    Some("curves"),
    None,
];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let step = window.use_keyed_state("step", cx, |_, _| 0);
    let (tick, stage) = autoplay(1800, window, cx);
    if tick {
        step.update(cx, |step, _| *step = (*step + 1) % STEPS.len());
    }
    let value = STEPS[*step.read(cx)];
    stage
        .w(px(288.))
        .child(
            PollVote::new("poll")
                .sound()
                .options([
                    PollOption::new("springs", "Springs", 42),
                    PollOption::new("curves", "Easing curves", 27),
                    PollOption::new("both", "Both, it depends", 31),
                ])
                .value(value.map(Into::into))
                .on_value_change(move |next, _, cx| {
                    let next = STEPS.iter().position(|step| *step == Some(next.as_ref()));
                    step.write(cx, next.unwrap_or(0));
                }),
        )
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

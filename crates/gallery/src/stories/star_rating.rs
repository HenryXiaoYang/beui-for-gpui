use beui::{prelude::*, star_rating::StarRating};
use gpui::{Div, Stateful, Task};
use std::time::Duration;

/// Up and down the row, so that both the wave and the drain show.
const SEQUENCE: [usize; 5] = [4, 2, 5, 3, 1];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let rating = window.use_keyed_state("rating", cx, |_, _| 0);
    let (tick, stage) = autoplay(1800, window, cx);
    if tick {
        rating.update(cx, |rating, _| {
            let next = SEQUENCE.iter().position(|value| value == rating);
            *rating = SEQUENCE[next.map_or(0, |at| (at + 1) % SEQUENCE.len())];
        });
    }
    let value = *rating.read(cx);
    stage
        // The line of text that an inline element sits on goes 4px below it.
        .pb_1()
        .child(
            StarRating::new("stars")
                .sound()
                .value(value)
                .on_value_change(move |value, _, cx| rating.write(cx, value))
                .size(28.),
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

use beui::{like_button::LikeButton, prelude::*};
use gpui::{Context, Entity, Task};
use std::time::Duration;

/// The preview's `useAutoplay`: plays unless the pointer or the focus is on it.
struct Autoplay {
    value: bool,
    focused: bool,
    timer: Option<Task<()>>,
}

impl Autoplay {
    fn play(&mut self, play: bool, cx: &mut Context<Self>) {
        self.timer = play.then(|| {
            cx.spawn(async move |this, cx| {
                loop {
                    let timer = cx.background_executor().timer(Duration::from_millis(2000));
                    timer.await;
                    let next = this.update(cx, |this, cx| {
                        this.value = !this.value;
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

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let still = motion::reduced_motion(cx);
    let state: Entity<Autoplay> = window.use_keyed_state("state", cx, |_, cx| {
        let mut autoplay = Autoplay {
            value: false,
            focused: false,
            timer: None,
        };
        autoplay.play(!still, cx);
        autoplay
    });
    let focus = window
        .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    let focused = focus.contains_focused(window, cx);
    state.update(cx, |state, cx| {
        if state.focused != focused {
            state.focused = focused;
            state.play(!focused && !still, cx);
        }
    });
    let value = state.read(cx).value;
    let hovered = state.clone();
    div()
        .id("stage")
        .on_hover(move |inside, _, cx| {
            hovered.update(cx, |state, cx| state.play(!inside && !still, cx))
        })
        .child(
            LikeButton::new("like")
                .track_focus(&focus)
                .sound()
                .count(128)
                .liked(value)
                .on_liked_change(move |value, _, cx| {
                    state.update(cx, |state, cx| {
                        state.value = value;
                        cx.notify();
                    })
                }),
        )
        .into_any_element()
}

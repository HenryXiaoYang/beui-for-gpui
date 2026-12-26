use beui::{
    prelude::*,
    upvote_button::{UpvoteButton, UpvoteButtonOrientation::Horizontal},
};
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
        if play == self.timer.is_some() {
            return;
        }
        self.timer = play.then(|| {
            cx.spawn(async move |this, cx| {
                loop {
                    let timer = cx.background_executor().timer(Duration::from_millis(2200));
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
    let preview = div()
        .id("stage")
        .on_hover(move |inside, _, cx| {
            hovered.update(cx, |state, cx| state.play(!inside && !still, cx))
        })
        .child(
            UpvoteButton::new("upvote", 482)
                .track_focus(&focus)
                .sound(true)
                .voted(value)
                .on_voted_change(move |value, _, cx| {
                    state.update(cx, |state, cx| {
                        state.value = value;
                        cx.notify();
                    })
                }),
        );
    let cell = |width: f32| div().w(px(width)).flex_none().flex().items_center();
    div()
        .flex()
        .items_center()
        .child(cell(80.).child(preview))
        .child(cell(110.).child(UpvoteButton::new("horizontal", 9).orientation(Horizontal)))
        .child(
            cell(110.).child(
                UpvoteButton::new("disabled", 99)
                    .orientation(Horizontal)
                    .default_voted(true)
                    .disabled(true),
            ),
        )
        .into_any_element()
}

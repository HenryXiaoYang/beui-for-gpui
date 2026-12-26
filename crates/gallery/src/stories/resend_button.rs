use beui::{
    prelude::*,
    resend_button::{ResendButton, ResendButtonHandle, ResendButtonLabels},
};
use gpui::{Context, Entity, Task};
use std::time::Duration;

#[derive(Default)]
struct Preview {
    button: ResendButtonHandle,
    focused: bool,
    timer: Option<Task<()>>,
}

impl Preview {
    /// The preview's `useAutoplay`: plays unless the pointer or the focus is on it.
    fn play(&mut self, play: bool, window: &mut Window, cx: &mut Context<Self>) {
        if play == self.timer.is_some() {
            return;
        }
        let button = self.button.clone();
        self.timer = play.then(|| {
            window.spawn(cx, async move |cx| {
                loop {
                    let timer = cx.background_executor().timer(Duration::from_millis(2000));
                    timer.await;
                    // It only resends once the short cooldown ends.
                    if cx.update(|window, cx| button.press(window, cx)).is_err() {
                        break;
                    }
                }
            })
        });
    }
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let still = motion::reduced_motion(cx);
    let state: Entity<Preview> = window.use_keyed_state("state", cx, |window, cx| {
        let mut preview = Preview::default();
        preview.play(!still, window, cx);
        preview
    });
    let focus = window
        .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    let focused = focus.contains_focused(window, cx);
    state.update(cx, |state, cx| {
        if state.focused != focused {
            state.focused = focused;
            state.play(!focused && !still, window, cx);
        }
    });
    let button = ResendButton::new("resend")
        .track_focus(&focus)
        .handle(&state.read(cx).button)
        .sound()
        .seconds(5)
        .on_resend(|_, cx| {
            let sending = cx.background_executor().timer(Duration::from_millis(700));
            Some(cx.background_spawn(async move {
                sending.await;
                Ok(())
            }))
        });
    let preview = div()
        .id("stage")
        .on_hover(move |inside, window, cx| {
            state.update(cx, |state, cx| state.play(!inside && !still, window, cx))
        })
        .child(button);
    let cell = |child: AnyElement| {
        div()
            .flex()
            .flex_none()
            .w(px(180.))
            .h(px(60.))
            .items_center()
            .justify_center()
            .child(child)
    };
    let labels = ResendButtonLabels {
        cooldown: "Again in {time} min".into(),
        ..ResendButtonLabels::default()
    };
    let instant = ResendButton::new("instant")
        .seconds(90)
        .start_on_mount(false)
        .labels(labels);
    let disabled = ResendButton::new("disabled").seconds(600).disabled(true);
    div()
        .child(
            div()
                .flex()
                .child(cell(preview.into_any_element()))
                .child(cell(instant.into_any_element())),
        )
        .child(cell(disabled.into_any_element()))
        .into_any_element()
}

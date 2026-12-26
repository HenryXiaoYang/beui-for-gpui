use beui::{
    prelude::*,
    send_button::{ButtonHandle, SendButton},
};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let handle = window.use_keyed_state("handle", cx, |_, _| ButtonHandle::default());
    let handle = handle.read(cx).clone();
    let (tick, stage) = crate::autoplay::autoplay(1.5, window, cx);
    if tick {
        handle.press(window, cx);
    }
    stage
        .child(SendButton::new("send").sound(true).handle(&handle))
        .into_any_element()
}

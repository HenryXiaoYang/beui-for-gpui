use beui::{
    prelude::*,
    refresh_button::{RefreshButton, RefreshButtonHandle},
};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let handle = window.use_keyed_state("handle", cx, |_, _| RefreshButtonHandle::default());
    let handle = handle.read(cx).clone();
    let (tick, stage) = crate::autoplay::autoplay(1.5, window, cx);
    if tick {
        handle.press(window, cx);
    }
    stage
        .child(RefreshButton::new("refresh").sound().handle(&handle))
        .into_any_element()
}

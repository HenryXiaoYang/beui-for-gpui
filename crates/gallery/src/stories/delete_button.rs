use crate::autoplay::autoplay;
use beui::{
    delete_button::{ButtonHandle, DeleteButton},
    prelude::*,
};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let handle = window.use_keyed_state("handle", cx, |_, _| ButtonHandle::default());
    let handle = handle.read(cx).clone();
    // Presses the bin, then the tick, then lets the spinner and the check play out.
    let (tick, stage) = autoplay(1.5, window, cx);
    if tick {
        handle.press(window, cx);
    }
    let preview = stage.child(DeleteButton::new("delete").sound(true).handle(&handle));
    // What the preview doesn't show.
    let variant = div()
        .absolute()
        .left_2()
        .top(px(76.))
        .child(DeleteButton::new("disabled").disabled(true));
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(preview)
        .child(variant)
        .into_any_element()
}

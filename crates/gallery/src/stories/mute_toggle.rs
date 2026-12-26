use crate::autoplay::autoplay;
use beui::{mute_toggle::MuteToggle, prelude::*};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let muted = window.use_keyed_state("muted", cx, |_, _| false);
    let (tick, stage) = autoplay(1.6, window, cx);
    if tick {
        muted.update(cx, |muted, _| *muted = !*muted);
    }
    let value = *muted.read(cx);
    let preview = stage.child(
        MuteToggle::new("mute")
            .sound(true)
            .muted(value)
            .on_muted_change(move |value, _, cx| muted.write(cx, value)),
    );
    // What the preview doesn't show.
    let variant = div().absolute().left_2().top(px(72.)).child(
        MuteToggle::new("disabled")
            .default_muted(true)
            .disabled(true),
    );
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(preview)
        .child(variant)
        .into_any_element()
}

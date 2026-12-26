use beui::{bookmark_button::BookmarkButton, prelude::*};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let saved = window.use_keyed_state("saved", cx, |_, _| false);
    let (tick, stage) = crate::autoplay::autoplay(2., window, cx);
    if tick {
        saved.update(cx, |saved, _| *saved = !*saved);
    }
    stage
        .child(
            BookmarkButton::new("saved")
                .sound()
                .saved(*saved.read(cx))
                .on_saved_change(move |next, _, cx| {
                    saved.update(cx, |saved, cx| {
                        *saved = next;
                        cx.notify();
                    })
                }),
        )
        .into_any_element()
}

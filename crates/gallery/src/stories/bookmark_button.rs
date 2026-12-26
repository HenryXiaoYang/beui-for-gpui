use beui::{bookmark_button::BookmarkButton, prelude::*};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let saved = window.use_keyed_state("saved", cx, |_, _| false);
    let (tick, stage) = crate::autoplay::autoplay(2., window, cx);
    if tick {
        saved.update(cx, |saved, _| *saved = !*saved);
    }
    let preview = stage.child(
        BookmarkButton::new("saved")
            .sound(true)
            .saved(*saved.read(cx))
            .on_saved_change(move |next, _, cx| {
                saved.update(cx, |saved, cx| {
                    *saved = next;
                    cx.notify();
                })
            }),
    );
    let more = div()
        .absolute()
        .left_2()
        .top(px(84.))
        .flex()
        .gap_2()
        .child(BookmarkButton::new("icon").icon_only(true))
        .child(
            BookmarkButton::new("disabled")
                .default_saved(true)
                .disabled(true),
        )
        .child(
            BookmarkButton::new("icon-saved")
                .default_saved(true)
                .icon_only(true),
        );
    div()
        .size_full()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .child(preview)
        .child(more)
        .into_any_element()
}

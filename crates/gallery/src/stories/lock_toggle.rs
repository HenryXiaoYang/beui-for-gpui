use beui::{lock_toggle::LockToggle, prelude::*};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let locked = window.use_keyed_state("locked", cx, |_, _| true);
    let (tick, stage) = crate::autoplay::autoplay(1.6, window, cx);
    if tick {
        locked.update(cx, |locked, _| *locked = !*locked);
    }
    let preview = stage.child(
        LockToggle::new("locked")
            .sound(true)
            .locked(*locked.read(cx))
            .on_locked_change(move |next, _, cx| {
                locked.update(cx, |locked, cx| {
                    *locked = next;
                    cx.notify();
                })
            }),
    );
    // The variants that the preview doesn't show.
    let variants = div()
        .absolute()
        .left_2()
        .top(px(160.))
        .flex()
        .gap_2()
        .child(LockToggle::new("icon").icon_only(true))
        .child(
            LockToggle::new("disabled")
                .disabled(true)
                .default_locked(false),
        );
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(preview)
        .child(variants)
        .into_any_element()
}

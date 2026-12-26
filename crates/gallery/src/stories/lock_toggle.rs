use beui::{lock_toggle::LockToggle, prelude::*};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let locked = window.use_keyed_state("locked", cx, |_, _| true);
    let (tick, stage) = crate::autoplay::autoplay(1.6, window, cx);
    if tick {
        locked.update(cx, |locked, _| *locked = !*locked);
    }
    stage
        .child(
            LockToggle::new("locked")
                .sound()
                .locked(*locked.read(cx))
                .on_locked_change(move |next, _, cx| {
                    locked.update(cx, |locked, cx| {
                        *locked = next;
                        cx.notify();
                    })
                }),
        )
        .into_any_element()
}

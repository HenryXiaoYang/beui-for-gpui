use beui::{notification_bell::NotificationBell, prelude::*};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let state = window.use_keyed_state("state", cx, |_, _| 0);
    let (tick, stage) = crate::autoplay::autoplay(1.4, window, cx);
    if tick {
        state.update(cx, |state, _| {
            *state = if *state < 3 { *state + 1 } else { 0 }
        });
    }
    let preview = stage.child(
        NotificationBell::new("bell")
            .sound(true)
            .count(*state.read(cx))
            .on_count_change(move |count, _, cx| state.write(cx, count)),
    );
    // What the preview doesn't show.
    let more = div()
        .absolute()
        .left_2()
        .top(px(152.))
        .flex()
        .gap_2()
        .child(
            NotificationBell::new("many")
                .default_count(12)
                .disabled(true),
        )
        .child(
            NotificationBell::new("more")
                .default_count(120)
                .max(99)
                .disabled(true),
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

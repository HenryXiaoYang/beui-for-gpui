use beui::{like_button::LikeButton, prelude::*};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let state = window.use_keyed_state("state", cx, |_, _| false);
    let (tick, stage) = crate::autoplay::autoplay(2., window, cx);
    if tick {
        state.update(cx, |state, _| *state = !*state);
    }
    let preview = stage.child(
        LikeButton::new("like")
            .sound(true)
            .count(128)
            .liked(*state.read(cx))
            .on_liked_change(move |liked, _, cx| state.write(cx, liked)),
    );
    // What the preview doesn't show.
    let more = div()
        .absolute()
        .left_2()
        .top(px(156.))
        .flex()
        .gap_2()
        .child(LikeButton::new("off").count(3).disabled(true))
        .child(LikeButton::new("liked").default_liked(true).disabled(true));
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

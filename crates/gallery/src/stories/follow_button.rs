use beui::{follow_button::FollowButton, prelude::*};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let following = window.use_keyed_state("following", cx, |_, _| false);
    let (tick, stage) = crate::autoplay::autoplay(2.8, window, cx);
    if tick {
        following.update(cx, |following, _| *following = !*following);
    }
    stage
        .child(
            FollowButton::new("following")
                .sound(true)
                .following(*following.read(cx))
                .on_following_change(move |next, _, cx| {
                    following.update(cx, |following, cx| {
                        *following = next;
                        cx.notify();
                    })
                }),
        )
        .into_any_element()
}

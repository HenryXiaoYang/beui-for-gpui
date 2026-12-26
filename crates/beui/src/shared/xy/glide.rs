//! `useSpring`.

use crate::{motion::Animatable, prelude::*};

/// `target`, followed as `useSpring` does, which sets off a frame after its target has moved.
/// With `jump` it is there at once.
pub(crate) fn glide<T: Animatable>(
    id: impl Into<ElementId>,
    target: T,
    jump: bool,
    transition: Transition,
    window: &mut Window,
    cx: &mut App,
) -> T {
    let now = motion::now(cx);
    window.with_id(id, |window| {
        let state =
            window.use_keyed_state("target", cx, |_, _| (target.clone(), target.clone(), now));
        let (at, waiting) = state.update(cx, |(at, next, since), _| {
            if now > *since {
                *at = next.clone();
            }
            if *next != target {
                (*next, *since) = (target.clone(), now);
            }
            if jump {
                *at = target;
            }
            (at.clone(), *at != *next)
        });
        if waiting {
            window.request_animation_frame();
        }
        let transition = if jump { Transition::NONE } else { transition };
        animated("value", at, transition, window, cx)
    })
}

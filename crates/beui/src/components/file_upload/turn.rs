//! `AnimatePresence mode="wait"`.

use crate::prelude::*;

/// What shows while one thing is replaced by another, which waits until the first has left.
pub(super) struct Turn<K> {
    pub shown: K,
    /// 0 when gone, 1 when fully there.
    pub progress: f32,
    pub leaving: bool,
}

pub(super) fn turn<K: Clone + PartialEq + 'static>(
    id: impl Into<ElementId>,
    key: K,
    transition: Transition,
    window: &mut Window,
    cx: &mut App,
) -> Turn<K> {
    window.with_id(id, |window| {
        let state = window.use_keyed_state("shown", cx, |_, _| (key.clone(), false));
        let (mut shown, mut leaving) = state.read(cx).clone();
        let away = shown != key;
        let target = if away { 0. } else { 1. };
        let mut progress = animated_from("progress", 1., target, transition, window, cx);
        leaving = away || leaving && progress < 1.;
        if away && progress == 0. {
            (shown, leaving) = (key, false);
            progress = animated_from("progress", 1., 1., transition, window, cx);
        }
        state.update(cx, |state, _| *state = (shown.clone(), leaving));
        Turn {
            shown,
            progress,
            leaving,
        }
    })
}

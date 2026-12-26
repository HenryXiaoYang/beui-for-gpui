//! A window for the tests of agent components.

use crate::prelude::*;
use gpui::{Context, Global, Modifiers, Render, TestAppContext, VisualTestContext};
use std::time::Duration;

type Draw<S> = fn(&S, &mut Window, &mut App) -> AnyElement;

struct Stage<S>(Draw<S>, std::marker::PhantomData<S>);

impl<S: Clone + Global> Render for Stage<S> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = cx.global::<S>().clone();
        let page = (self.0)(&state, window, cx);
        crate::interaction::browser_focus(div().size_full().child(page), window, cx)
    }
}

/// For tests that only need a window.
#[derive(Clone)]
pub(crate) struct Blank;

impl Global for Blank {}

/// Shows what `draw` makes of `state`, which is a global from then on.
pub(crate) fn stage<S: Clone + Global>(
    state: S,
    draw: Draw<S>,
    cx: &mut TestAppContext,
) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(state);
    });
    let (_, cx) = cx.add_window_view(move |_, _| Stage(draw, std::marker::PhantomData));
    frames(cx, 1);
    cx
}

pub(crate) fn frames(cx: &mut VisualTestContext, count: usize) {
    for _ in 0..count {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

pub(crate) fn click(cx: &mut VisualTestContext, x: f32, y: f32) {
    let at = point(px(x), px(y));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_click(at, Modifiers::default());
    frames(cx, 1);
}

/// Presses and releases keys, one after the other.
pub(crate) fn press(cx: &mut VisualTestContext, keys: &'static str) {
    for key in keys.split(' ') {
        cx.simulate_keystrokes(key);
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse(key).unwrap(),
        });
        frames(cx, 1);
    }
}

pub(crate) fn change<S: Global>(cx: &mut App, change: impl FnOnce(&mut S)) {
    change(cx.global_mut::<S>());
    cx.refresh_windows();
}

//! What the tests of components share: a window with something in it, time that passes, and input.

// Each component uses only some of this.
#![cfg_attr(not(feature = "all"), allow(dead_code))]

use crate::prelude::*;
use gpui::{
    Context, Global, KeyUpEvent, Keystroke, Modifiers, MouseButton, Render, TestAppContext,
    VisualTestContext,
};
use std::time::Duration;

type Page = Box<dyn Fn(&mut Window, &mut App) -> AnyElement>;

struct Stage(Page);

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        (self.0)(window, cx)
    }
}

/// What was reported, and a value for what is shown to go by.
#[derive(Default)]
pub(crate) struct Test {
    log: Vec<String>,
    pub(crate) state: usize,
}

impl Global for Test {}

/// Shows what `page` returns in an active window, of `width` and `height` if given, and lets two
/// frames pass.
pub(crate) fn window<E: IntoElement>(
    size: Option<[f32; 2]>,
    page: impl Fn(&mut Window, &mut App) -> E + 'static,
    cx: &mut TestAppContext,
) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Test::default());
    });
    let page: Page = Box::new(move |window, cx| page(window, cx).into_any_element());
    let (_, cx) = cx.add_window_view(move |_, _| Stage(page));
    if let Some([width, height]) = size {
        cx.simulate_resize(gpui::size(px(width), px(height)));
    }
    cx.update(|window, _| window.activate_window());
    frames(cx, 2);
    cx
}

/// The [`window`] most tests need, with what `draw` returns at its top left and Tab as in a browser.
pub(crate) fn stage(
    draw: impl Fn(&App) -> AnyElement + 'static,
    cx: &mut TestAppContext,
) -> &mut VisualTestContext {
    let page = move |window: &mut Window, cx: &mut App| {
        let page = div().size_full().flex().flex_col().items_start();
        crate::interaction::browser_focus(page.child(draw(cx)), window, cx)
    };
    window(Some([800., 480.]), page, cx)
}

pub(crate) fn log(cx: &mut App, line: impl ToString) {
    cx.global_mut::<Test>().log.push(line.to_string());
}

/// What was logged since the last call.
pub(crate) fn lines(cx: &mut VisualTestContext) -> String {
    cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Test>().log).join(" "))
}

/// Changes [`Test::state`].
pub(crate) fn set(cx: &mut VisualTestContext, state: usize) {
    cx.update(|window, cx| {
        cx.global_mut::<Test>().state = state;
        window.refresh();
    });
    frames(cx, 2);
}

/// Lets `count` frames of 16ms pass. Returns in how many of them something waited for the next one.
pub(crate) fn frames(cx: &mut VisualTestContext, count: usize) -> usize {
    let mut busy = 0;
    for _ in 0..count {
        cx.executor().advance_clock(Duration::from_millis(16));
        busy += usize::from(cx.update(|window, cx| window.simulate_next_frame(cx)) > 0);
        cx.run_until_parked();
    }
    busy
}

/// Lets whole frames pass for `ms`. Returns whether something waited for the next one in the last.
pub(crate) fn pass(cx: &mut VisualTestContext, ms: u64) -> bool {
    (0..ms.div_ceil(16)).fold(false, |_, _| frames(cx, 1) > 0)
}

pub(crate) fn move_to(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_mouse_move(point(px(x), px(y)), None, Modifiers::default());
    frames(cx, 1);
}

/// Puts the left button down there, a frame before it comes up with [`release`].
pub(crate) fn press(cx: &mut VisualTestContext, x: f32, y: f32) {
    let at = point(px(x), px(y));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    frames(cx, 1);
}

pub(crate) fn release(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_mouse_up(point(px(x), px(y)), MouseButton::Left, Modifiers::default());
    frames(cx, 1);
}

pub(crate) fn click(cx: &mut VisualTestContext, x: f32, y: f32) {
    press(cx, x, y);
    release(cx, x, y);
}

/// Presses a key and lets it go, before anything is drawn. Enter and Space click a focused button as
/// they come up, which GPUI's `simulate_keystrokes` leaves out.
pub(crate) fn stroke(cx: &mut VisualTestContext, key: &'static str) {
    cx.simulate_keystrokes(key);
    let keystroke = Keystroke::parse(key).expect("a key");
    cx.simulate_event(KeyUpEvent { keystroke });
}

/// A [`stroke`] and a frame.
pub(crate) fn key(cx: &mut VisualTestContext, key: &'static str) {
    stroke(cx, key);
    frames(cx, 1);
}

/// Several keys, with a space between them, and a frame after each.
pub(crate) fn keys(cx: &mut VisualTestContext, keys: &'static str) {
    keys.split(' ').for_each(|one| key(cx, one));
}

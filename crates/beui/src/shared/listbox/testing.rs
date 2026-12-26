//! A window to try Combobox and Multi Select in.

use crate::prelude::*;
use gpui::{
    Context, FocusHandle, Global, Keystroke, Modifiers, MouseButton, Render, TestAppContext,
    VisualTestContext,
};
use std::{cell::Cell, rc::Rc, time::Duration};

/// The component goes at 20, 20 and is 300 wide. Another tab stop follows it.
struct Stage {
    draw: fn(&mut App) -> AnyElement,
    after: FocusHandle,
}

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = div()
            .size_full()
            .p_5()
            .child(div().w(px(300.)).child((self.draw)(cx)))
            .child(div().id("after").size_5().track_focus(&self.after));
        crate::interaction::browser_focus(page, window, cx)
    }
}

/// What happened, and what the page shows.
#[derive(Default)]
pub(crate) struct Log {
    pub lines: Vec<String>,
    pub disabled: bool,
    pub controlled: bool,
    pub rows: usize,
    pub drawn: Rc<Cell<usize>>,
    pub after: Option<FocusHandle>,
}

impl Global for Log {}

pub(crate) fn log(cx: &mut App, line: impl Into<String>) {
    cx.global_mut::<Log>().lines.push(line.into());
}

pub(crate) fn stage(
    draw: fn(&mut App) -> AnyElement,
    log: Log,
    cx: &mut TestAppContext,
) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        let after = cx.focus_handle().tab_stop(true);
        cx.set_global(Log {
            after: Some(after),
            ..log
        });
    });
    let (_, cx) = cx.add_window_view(move |_, cx| Stage {
        draw,
        after: cx.global::<Log>().after.clone().expect("set above"),
    });
    cx.simulate_resize(size(px(640.), px(480.)));
    // Focus is only reported in the active window.
    cx.update(|window, _| window.activate_window());
    frames(cx, 2);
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
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    frames(cx, 2);
}

pub(crate) fn keys(cx: &mut VisualTestContext, keys: &'static str) {
    for key in keys.split(' ') {
        cx.simulate_keystrokes(key);
        // Enter and Space click a focused button as they come up.
        let keystroke = Keystroke::parse(key).expect("a key");
        cx.simulate_event(gpui::KeyUpEvent { keystroke });
        frames(cx, 1);
    }
    frames(cx, 1);
}

/// What happened since the last call.
pub(crate) fn lines(cx: &mut VisualTestContext) -> String {
    cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Log>().lines).join(", "))
}

pub(crate) fn after_focused(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| {
        let after = cx.global::<Log>().after.as_ref();
        after.is_some_and(|after| after.is_focused(window))
    })
}

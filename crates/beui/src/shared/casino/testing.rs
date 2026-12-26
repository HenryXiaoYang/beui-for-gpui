//! A window with one game in it, for the tests of the games.

use crate::prelude::*;
use gpui::{
    Context, Global, KeyUpEvent, Keystroke, Render, Task, TestAppContext, VisualTestContext,
    private::anyhow,
};
use std::time::Duration;

pub(crate) type Draw = fn() -> AnyElement;

struct Stage(Draw);

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let log = cx.global::<Log>();
        let (gone, width) = (log.gone, log.width);
        let page = div()
            .size_full()
            .when(!gone, |this| this.child(div().w(width).child((self.0)())));
        crate::interaction::browser_focus(page, window, cx)
    }
}

pub(crate) struct Log {
    lines: Vec<String>,
    /// Takes the game out of the window.
    pub gone: bool,
    pub width: Pixels,
}

impl Global for Log {}

pub(crate) fn log(cx: &mut App, line: impl Into<String>) {
    cx.global_mut::<Log>().lines.push(line.into());
}

pub(crate) fn stage(draw: Draw, cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Log {
            lines: Vec::new(),
            gone: false,
            width: px(760.),
        });
    });
    let (_, cx) = cx.add_window_view(move |_, _| Stage(draw));
    cx.simulate_resize(size(px(800.), px(700.)));
    seconds(cx, 0.05);
    cx
}

/// Lets time pass, frame by frame.
pub(crate) fn seconds(cx: &mut VisualTestContext, seconds: f32) {
    for _ in 0..(seconds / 0.016).ceil() as usize {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

/// Presses keys one after the other, with a frame after each.
pub(crate) fn keys(cx: &mut VisualTestContext, keys: &'static str) {
    for key in keys.split(' ') {
        cx.simulate_keystrokes(key);
        let keystroke = Keystroke::parse(key).expect("a key");
        cx.simulate_event(KeyUpEvent { keystroke });
        seconds(cx, 0.016);
    }
}

/// What happened since the last call.
pub(crate) fn lines(cx: &mut VisualTestContext) -> String {
    cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Log>().lines).join(", "))
}

pub(crate) fn change(cx: &mut VisualTestContext, change: impl FnOnce(&mut Log)) {
    cx.update(|_, cx| {
        change(cx.global_mut::<Log>());
        cx.refresh_windows();
    });
    seconds(cx, 0.05);
}

pub(crate) use crate::aria::testing::tree;

/// An answer that takes `wait` seconds.
pub(crate) fn later<T: 'static>(
    wait: f32,
    answer: gpui::Result<T>,
    cx: &mut App,
) -> Task<gpui::Result<T>> {
    let timer = cx
        .background_executor()
        .timer(Duration::from_secs_f32(wait));
    cx.spawn(async move |_| {
        timer.await;
        answer
    })
}

/// One that never comes. Logs when nobody waits for it any more.
pub(crate) fn never<T: 'static>(cx: &mut App) -> Task<gpui::Result<T>> {
    struct Dropped(gpui::AsyncApp);
    impl Drop for Dropped {
        fn drop(&mut self) {
            let cx = self.0.clone();
            self.0
                .spawn(async move |_| cx.update(|cx| log(cx, "let go")))
                .detach();
        }
    }
    cx.spawn(async move |cx| {
        let _dropped = Dropped(cx.clone());
        std::future::pending().await
    })
}

pub(crate) fn failure<T>() -> gpui::Result<T> {
    Err(anyhow::anyhow!("no answer"))
}

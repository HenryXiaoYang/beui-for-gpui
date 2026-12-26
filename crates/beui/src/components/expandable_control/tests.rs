use super::*;
use gpui::{
    Context, Global, KeyUpEvent, Keystroke, Modifiers, MouseButton, Render, TestAppContext,
    VisualTestContext,
};
use std::time::Duration;

struct Stage(fn() -> AnyElement);

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = div().size_full().flex().flex_col().items_start();
        crate::interaction::browser_focus(page.child((self.0)()), window, cx)
    }
}

#[derive(Default)]
struct Log(Vec<String>);

impl Global for Log {}

fn log(cx: &mut App, line: impl ToString) {
    cx.global_mut::<Log>().0.push(line.to_string());
}

/// What happened since the last call.
fn lines(cx: &mut VisualTestContext) -> String {
    cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Log>().0).join(" "))
}

fn stage(draw: fn() -> AnyElement, cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Log::default());
    });
    let (_, cx) = cx.add_window_view(move |_, _| Stage(draw));
    cx.simulate_resize(size(px(800.), px(480.)));
    cx.update(|window, _| window.activate_window());
    frames(cx, 2);
    cx
}

fn frames(cx: &mut VisualTestContext, count: usize) {
    for _ in 0..count {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn press(cx: &mut VisualTestContext, x: f32, y: f32) {
    let at = point(px(x), px(y));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    frames(cx, 1);
}

fn release(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_mouse_up(point(px(x), px(y)), MouseButton::Left, Modifiers::default());
    frames(cx, 1);
}

fn key(cx: &mut VisualTestContext, key: &'static str) {
    cx.simulate_keystrokes(key);
    let keystroke = Keystroke::parse(key).expect("a key");
    cx.simulate_event(KeyUpEvent { keystroke });
    frames(cx, 1);
}

#[gpui::test]
fn controls_toggle_and_actions_collapse(cx: &mut TestAppContext) {
    let cx = stage(
        || {
            div()
                .flex()
                .flex_col()
                .items_start()
                .child(
                    ExpandableButton::new("button")
                        .icon(lucide::BELL)
                        .label("Notifications")
                        .on_expanded_change(|open, _, cx| log(cx, open)),
                )
                .child(
                    ExpandableChip::new("chip")
                        .label("React")
                        .action(lucide::X, "Remove")
                        .default_expanded(true)
                        .on_action(|_, cx| log(cx, "action"))
                        .on_expanded_change(|open, _, cx| log(cx, open)),
                )
                .into_any_element()
        },
        cx,
    );
    // Rapidly, while it is still moving.
    for _ in 0..3 {
        press(cx, 20., 22.);
        release(cx, 20., 22.);
    }
    assert_eq!(lines(cx), "true false true");
    frames(cx, 80);
    // The chip's label is about 37 pixels wide, and its action follows.
    press(cx, 70., 64.);
    release(cx, 70., 64.);
    assert_eq!(lines(cx), "action false");
    frames(cx, 80);
    key(cx, "enter");
    assert_eq!(lines(cx), "true", "the chip got the focus back");
}

#[gpui::test]
fn controlled_and_disabled_controls_stay(cx: &mut TestAppContext) {
    let cx = stage(
        || {
            div()
                .flex()
                .flex_col()
                .items_start()
                .child(
                    ExpandableButton::new("controlled")
                        .expanded(false)
                        .on_expanded_change(|open, _, cx| log(cx, open)),
                )
                .child(
                    ExpandableButton::new("disabled")
                        .disabled(true)
                        .on_expanded_change(|_, _, cx| log(cx, "never")),
                )
                .into_any_element()
        },
        cx,
    );
    for y in [22., 22., 66.] {
        press(cx, 20., y);
        release(cx, 20., y);
    }
    assert_eq!(lines(cx), "true true");
}

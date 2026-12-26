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
fn a_loading_button_cannot_be_pressed(cx: &mut TestAppContext) {
    let cx = stage(
        || {
            let button = |id, state| {
                StatefulButton::new(id)
                    .state(state)
                    .label("Save")
                    .on_click(move |_, _, cx| log(cx, id))
            };
            div()
                .flex()
                .flex_col()
                .items_start()
                .child(button("idle", ButtonState::Idle))
                .child(button("loading", ButtonState::Loading))
                .child(button("error", ButtonState::Error))
                .into_any_element()
        },
        cx,
    );
    for y in [20., 60., 100.] {
        press(cx, 30., y);
        release(cx, 30., y);
    }
    assert_eq!(lines(cx), "idle error");
}

#[gpui::test]
fn labels_that_change_every_frame_are_fine(cx: &mut TestAppContext) {
    thread_local!(static NTH: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });
    let cx = stage(
        || {
            let nth = NTH.get();
            let states = [
                ButtonState::Loading,
                ButtonState::Idle,
                ButtonState::Success,
                ButtonState::Error,
            ];
            StatefulButton::new("save")
                .state(states[nth % 4])
                .label(["", "Save", "e\u{301}\u{1F468}\u{200D}\u{1F469}"][nth % 3])
                .icon(lucide::ARROW_RIGHT)
                .into_any_element()
        },
        cx,
    );
    for nth in 0..60 {
        NTH.set(nth);
        cx.update(|window, _| window.refresh());
        frames(cx, 1);
    }
}

#[gpui::test]
fn links_follow_enter_but_not_space(cx: &mut TestAppContext) {
    let cx = stage(
        || {
            ButtonLink::new("docs", "https://beui.dev")
                .label("Docs")
                .on_click(|_, _, cx| log(cx, "followed"))
                .into_any_element()
        },
        cx,
    );
    press(cx, 30., 20.);
    release(cx, 30., 20.);
    assert_eq!(lines(cx), "followed");
    key(cx, "space");
    assert_eq!(lines(cx), "");
    key(cx, "enter");
    assert_eq!(lines(cx), "followed");
}

#[gpui::test]
fn a_magnetic_button_can_be_pressed_where_it_went(cx: &mut TestAppContext) {
    let cx = stage(
        || {
            MagneticButton::new("pull")
                .strength(0.5)
                .label("Pull")
                .on_click(|_, _, cx| log(cx, "pressed"))
                .into_any_element()
        },
        cx,
    );
    let edge = point(px(65.), px(36.));
    cx.simulate_mouse_move(edge, None, Modifiers::default());
    frames(cx, 60);
    // Past its box in the layout, which ends at 40.
    press(cx, 65., 45.);
    release(cx, 65., 45.);
    assert_eq!(lines(cx), "pressed");
}

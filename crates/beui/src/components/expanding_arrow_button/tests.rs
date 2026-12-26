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
fn holding_completes_once_and_leaving_gives_up(cx: &mut TestAppContext) {
    let cx = stage(
        || {
            HoldActionButton::new("hold")
                .label("Hold")
                .on_hold_complete(|_, cx| log(cx, "done"))
                .into_any_element()
        },
        cx,
    );
    press(cx, 50., 30.);
    frames(cx, 60);
    release(cx, 50., 30.);
    frames(cx, 120);
    assert_eq!(lines(cx), "", "let go too early");

    press(cx, 50., 30.);
    let outside = point(px(700.), px(400.));
    cx.simulate_mouse_move(outside, MouseButton::Left, Modifiers::default());
    frames(cx, 120);
    release(cx, 700., 400.);
    assert_eq!(lines(cx), "", "left the button");

    press(cx, 50., 30.);
    frames(cx, 300);
    assert_eq!(lines(cx), "done");
    release(cx, 50., 30.);

    cx.simulate_keystrokes("space");
    frames(cx, 120);
    assert_eq!(lines(cx), "done", "held by keyboard");
}

#[gpui::test]
fn sliding_completes_past_the_threshold_and_resets(cx: &mut TestAppContext) {
    let cx = stage(
        || {
            SlideActionButton::new("slide")
                .label("Slide")
                .on_complete(|_, cx| log(cx, "done"))
                .into_any_element()
        },
        cx,
    );
    let slide = |cx: &mut VisualTestContext, to: f32| {
        press(cx, 30., 30.);
        let to = point(px(to), px(30.));
        cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
        frames(cx, 1);
        release(cx, to.x.into(), 30.);
        frames(cx, 2);
    };
    slide(cx, 32.);
    slide(cx, 150.);
    frames(cx, 100);
    assert_eq!(lines(cx), "", "let go halfway");
    slide(cx, 270.);
    assert_eq!(lines(cx), "done");
    key(cx, "enter");
    assert_eq!(lines(cx), "", "still completed");
    frames(cx, 150);
    key(cx, "enter");
    assert_eq!(lines(cx), "done", "ready again");
}

#[gpui::test]
fn a_thumb_is_caught_on_its_way_back(cx: &mut TestAppContext) {
    let cx = stage(
        || {
            SlideActionButton::new("slide")
                .label("Slide")
                .on_complete(|_, cx| log(cx, "done"))
                .into_any_element()
        },
        cx,
    );
    let drag = |cx: &mut VisualTestContext, to: f32| {
        let to = point(px(to), px(30.));
        cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
        frames(cx, 1);
    };
    press(cx, 30., 30.);
    drag(cx, 200.);
    release(cx, 200., 30.);
    frames(cx, 3);
    press(cx, 170., 30.);
    frames(cx, 60);
    // Far enough only from where it was caught, not from the start of the track.
    drag(cx, 270.);
    release(cx, 270., 30.);
    frames(cx, 2);
    assert_eq!(lines(cx), "done");
}

#[gpui::test]
fn disabled_ones_take_nothing(cx: &mut TestAppContext) {
    let cx = stage(
        || {
            let arrow = ExpandingArrowButton::new("arrow")
                .label("Go")
                .disabled(true);
            let hold = HoldActionButton::new("hold").label("Hold").disabled(true);
            div()
                .flex()
                .flex_col()
                .child(arrow.on_click(|_, _, cx| log(cx, "clicked")))
                .child(
                    hold.hold_duration(Duration::ZERO)
                        .on_hold_complete(|_, cx| log(cx, "held")),
                )
                .into_any_element()
        },
        cx,
    );
    for y in [30., 94.] {
        press(cx, 100., y);
        frames(cx, 10);
        release(cx, 100., y);
        key(cx, "enter");
    }
    assert_eq!(lines(cx), "");
}

#[gpui::test]
fn odd_content_is_fine(cx: &mut TestAppContext) {
    let cx = stage(
        || {
            div()
                .child(ExpandingArrowButton::new("empty"))
                .child(ExpandingArrowButton::new("long").label("word ".repeat(80)))
                .child(HoldActionButton::new("hold").hold_duration(Duration::ZERO))
                .child(SlideActionButton::new("thin").w(px(20.)))
                .into_any_element()
        },
        cx,
    );
    for y in [30., 94., 158., 222.] {
        press(cx, 10., y);
        release(cx, 10., y);
    }
    frames(cx, 60);
}

#[test]
fn arrows_spread_out_and_start_at_the_padding_when_crowded() {
    assert_eq!(arrow_offset(0, PILL), 12.);
    assert_eq!(arrow_offset(1, PILL), 32.);
    let right = 276. - arrow_offset(4, 276.) - CHEVRON[0];
    assert!((arrow_offset(0, 276.) - right).abs() < 1e-3);
}

#[gpui::test]
fn a_screen_reader_knows_a_disabled_button(cx: &mut TestAppContext) {
    let tree = crate::aria::testing::read(cx, || {
        ExpandingArrowButton::new("go").label("Go").disabled(true)
    });
    assert_eq!(tree, "Button \"Go\" disabled\n");
}

use super::*;
use gpui::{Context, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext};
use std::{cell::RefCell, time::Duration};

/// 300 by 200 pixels in the corner of the window.
struct Stage {
    value: Option<f32>,
    disabled: bool,
    log: Rc<RefCell<Vec<f32>>>,
}

impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let log = self.log.clone();
        let mut slider = BeforeAfterSlider::new("slider")
            .disabled(self.disabled)
            .on_change(move |value, _, _| log.borrow_mut().push(value));
        if let Some(value) = self.value {
            slider = slider.value(value);
        }
        div().w(px(300.)).child(slider)
    }
}

type Log = Rc<RefCell<Vec<f32>>>;

fn stage(
    value: Option<f32>,
    cx: &mut TestAppContext,
) -> (gpui::Entity<Stage>, Log, &mut VisualTestContext) {
    cx.update(crate::init);
    let log = Log::default();
    let given = log.clone();
    let (view, cx) = cx.add_window_view(|_, _| Stage {
        value,
        disabled: false,
        log: given,
    });
    frames(cx, 4);
    (view, log, cx)
}

fn frames(cx: &mut VisualTestContext, count: usize) {
    for _ in 0..count {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn down(cx: &mut VisualTestContext, x: f32) {
    cx.simulate_mouse_down(
        point(px(x), px(50.)),
        MouseButton::Left,
        Modifiers::default(),
    );
    frames(cx, 1);
}

fn drag(cx: &mut VisualTestContext, x: f32) {
    let at = point(px(x), px(50.));
    cx.simulate_mouse_move(at, Some(MouseButton::Left), Modifiers::default());
    frames(cx, 1);
}

fn up(cx: &mut VisualTestContext, x: f32) {
    cx.simulate_mouse_up(
        point(px(x), px(50.)),
        MouseButton::Left,
        Modifiers::default(),
    );
    frames(cx, 1);
}

#[gpui::test]
fn a_grab_keeps_its_point_and_a_press_goes_there(cx: &mut TestAppContext) {
    let (_, log, cx) = stage(None, cx);
    // Ten pixels right of the divider.
    down(cx, 160.);
    drag(cx, 190.);
    drag(cx, 900.);
    up(cx, 900.);
    drag(cx, 30.);
    assert_eq!(log.take(), [60., 100.]);
    down(cx, 30.);
    up(cx, 30.);
    assert_eq!(log.take(), [10.]);
}

#[gpui::test]
fn keys_work_after_a_press(cx: &mut TestAppContext) {
    let (_, log, cx) = stage(None, cx);
    down(cx, 150.);
    up(cx, 150.);
    cx.simulate_keystrokes("right shift-right end end home");
    assert_eq!(log.take(), [51., 61., 100., 0.]);
}

#[gpui::test]
fn a_controlled_one_only_asks(cx: &mut TestAppContext) {
    let (view, log, cx) = stage(Some(20.), cx);
    down(cx, 240.);
    up(cx, 240.);
    cx.simulate_keystrokes("right right");
    assert_eq!(log.take(), [80., 21., 21.]);
    view.update(cx, |stage, cx| {
        stage.disabled = true;
        cx.notify();
    });
    frames(cx, 1);
    down(cx, 240.);
    up(cx, 240.);
    cx.simulate_keystrokes("right");
    assert!(log.take().is_empty());
}

fn key(name: &'static str) -> KeyDownEvent {
    KeyDownEvent {
        keystroke: gpui::Keystroke::parse(name).unwrap(),
        is_held: false,
        prefer_character_input: false,
    }
}

#[test]
fn keys_step_and_jump() {
    for (name, expected) in [
        ("right", Some(51.)),
        ("shift-left", Some(40.)),
        ("pageup", Some(60.)),
        ("home", Some(0.)),
        ("ctrl-right", None),
        ("a", None),
    ] {
        assert_eq!(key_target(&key(name), 50.), expected, "{name}");
    }
    assert_eq!(clean(101.), 100.);
    assert_eq!(clean(33.3333), 33.33);
}

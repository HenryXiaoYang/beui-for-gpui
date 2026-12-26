use super::*;
use gpui::{
    Context, Global, KeyUpEvent, Keystroke, Modifiers, MouseButton, Render, TestAppContext,
    VisualTestContext,
};
use std::time::Duration;

struct Stage(fn(&App) -> AnyElement);

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = div().size_full().flex().flex_col().items_start();
        crate::interaction::browser_focus(page.child((self.0)(cx)), window, cx)
    }
}

/// What was reported, and a value for a story to change.
#[derive(Default)]
struct Test {
    log: Vec<String>,
    state: usize,
}

impl Global for Test {}

fn log(cx: &mut App, line: impl ToString) {
    cx.global_mut::<Test>().log.push(line.to_string());
}

/// What happened since the last call.
fn lines(cx: &mut VisualTestContext) -> String {
    cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Test>().log).join(" "))
}

fn set(cx: &mut VisualTestContext, state: usize) {
    cx.update(|window, cx| {
        cx.global_mut::<Test>().state = state;
        window.refresh();
    });
    frames(cx, 2);
}

fn stage(draw: fn(&App) -> AnyElement, cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Test::default());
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

fn click(cx: &mut VisualTestContext, x: f32, y: f32) {
    press(cx, x, y);
    release(cx, x, y);
}

fn key(cx: &mut VisualTestContext, key: &'static str) {
    cx.simulate_keystrokes(key);
    let keystroke = Keystroke::parse(key).expect("a key");
    cx.simulate_event(KeyUpEvent { keystroke });
    frames(cx, 1);
}

/// Two, of which the first is disabled at state 1, gone at state 2 and kept by the app at state 3.
fn pair(cx: &App) -> AnyElement {
    let state = cx.global::<Test>().state;
    let one = Checkbox::new("one")
        .label("One")
        .disabled(state == 1)
        .when(state == 3, |this| this.checked(false))
        .on_change(|on, _, cx| log(cx, format!("one:{on}")));
    let two = Checkbox::new("two")
        .label("Two")
        .default_checked(true)
        .on_change(|on, _, cx| log(cx, format!("two:{on}")));
    div()
        .flex()
        .flex_col()
        .children((state != 2).then_some(one))
        .child(two)
        .into_any_element()
}

#[gpui::test]
fn it_toggles_by_label_and_key(cx: &mut TestAppContext) {
    let cx = stage(pair, cx);
    click(cx, 10., 10.);
    click(cx, 40., 10.);
    assert_eq!(lines(cx), "one:true one:false");
    key(cx, "space");
    key(cx, "enter");
    assert_eq!(lines(cx), "one:true one:false");
    for _ in 0..20 {
        click(cx, 10., 10.);
    }
    assert_eq!(lines(cx).split(' ').count(), 20);
    // A press that ends elsewhere is no click.
    press(cx, 10., 10.);
    release(cx, 400., 300.);
    assert_eq!(lines(cx), "");
}

#[gpui::test]
fn the_app_can_keep_the_state(cx: &mut TestAppContext) {
    let cx = stage(pair, cx);
    set(cx, 3);
    for _ in 0..3 {
        click(cx, 10., 10.);
    }
    assert_eq!(lines(cx), "one:true one:true one:true");
}

#[gpui::test]
fn tab_goes_on_from_one_that_was_disabled_or_removed(cx: &mut TestAppContext) {
    for state in [1, 2] {
        let cx = stage(pair, cx);
        key(cx, "tab");
        key(cx, "space");
        assert_eq!(lines(cx), "one:true");
        // Halfway through its animation.
        set(cx, state);
        key(cx, "space");
        if state == 1 {
            click(cx, 10., 10.);
        }
        assert_eq!(lines(cx), "");
        key(cx, "tab");
        key(cx, "space");
        assert_eq!(lines(cx), "two:false");
    }
}

/// Reports the hover, the press, and whether it comes from a key, of something that has focus.
fn pressed(_: &App) -> AnyElement {
    #[derive(IntoElement)]
    struct Row;
    impl RenderOnce for Row {
        fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
            let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
            let focus = focus.read(cx).clone().tab_stop(true);
            let row = pointer("row", window, cx);
            let state = [row.hovered, row.pressed, row.pressed_by_key()];
            log(cx, state.map(|on| if on { "1" } else { "0" }).concat());
            row.track(div().id("row")).size_10().track_focus(&focus)
        }
    }
    Row.into_any_element()
}

#[gpui::test]
fn a_press_by_key_is_told_from_one_by_pointer(cx: &mut TestAppContext) {
    let cx = stage(pressed, cx);
    click(cx, 400., 300.);
    key(cx, "tab");
    lines(cx);
    cx.simulate_keystrokes("enter");
    frames(cx, 1);
    assert_eq!(lines(cx), "011");
    let keystroke = Keystroke::parse("enter").expect("a key");
    cx.simulate_event(KeyUpEvent { keystroke });
    frames(cx, 1);
    assert_eq!(lines(cx), "000");
    press(cx, 10., 10.);
    assert_eq!(lines(cx), "100 110");
}

#[gpui::test]
fn a_screen_reader_knows_a_disabled_box(cx: &mut TestAppContext) {
    let tree =
        crate::aria::testing::read(cx, || Checkbox::new("terms").label("Terms").disabled(true));
    assert_eq!(tree, "CheckBox \"Terms\" disabled off\n");
}

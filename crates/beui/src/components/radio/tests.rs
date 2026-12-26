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

/// Four, of which the third is disabled. At state 1 the app keeps the value, at 2 the group is
/// empty, at 3 all are disabled, and at 4 only the first is there.
fn group(cx: &App) -> AnyElement {
    let state = cx.global::<Test>().state;
    let items = ["a", "b", "c", "d"].map(|value| {
        RadioGroupItem::new(value)
            .label(value)
            .disabled(value == "c" || state == 3)
    });
    let count = match state {
        2 => 0,
        4 => 1,
        _ => 4,
    };
    RadioGroup::new("group")
        .default_value("b")
        .when(state == 1, |this| this.value(Some("b")))
        .items(items.into_iter().take(count))
        .on_change(|value, _, cx| log(cx, value))
        .into_any_element()
}

#[gpui::test]
fn arrows_pick_and_skip_disabled_options(cx: &mut TestAppContext) {
    let cx = stage(group, cx);
    key(cx, "tab");
    for arrow in ["down", "right", "up", "left"] {
        key(cx, arrow);
    }
    assert_eq!(lines(cx), "d a d b");
    // Those are for the app.
    key(cx, "cmd-down");
    key(cx, "home");
    assert_eq!(lines(cx), "");
    // Tab leaves the group, and comes back to the picked option.
    key(cx, "tab");
    key(cx, "space");
    assert_eq!(lines(cx), "b");
}

#[gpui::test]
fn the_app_can_keep_the_value(cx: &mut TestAppContext) {
    let cx = stage(group, cx);
    set(cx, 1);
    click(cx, 40., 10.);
    click(cx, 40., 10.);
    assert_eq!(lines(cx), "a a");
    // From the option that has focus, not from the picked one.
    key(cx, "up");
    assert_eq!(lines(cx), "d");
    // The third is disabled.
    click(cx, 40., 74.);
    assert_eq!(lines(cx), "");
}

#[gpui::test]
fn few_options_or_none_are_fine(cx: &mut TestAppContext) {
    let cx = stage(group, cx);
    key(cx, "tab");
    key(cx, "up");
    assert_eq!(lines(cx), "a");
    for state in [3, 2, 4] {
        set(cx, state);
        for name in ["down", "space", "tab"] {
            key(cx, name);
        }
        assert_eq!(lines(cx), "", "at state {state}");
    }
    key(cx, "down");
    key(cx, "space");
    assert_eq!(lines(cx), "a");
}

/// Draws nothing but reports where the dot is. The option changes with every tenth of the state,
/// and its place is the rest.
fn dot(_: &App) -> AnyElement {
    #[derive(IntoElement)]
    struct Dot;
    impl RenderOnce for Dot {
        fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
            let state = cx.global::<Test>().state;
            let to = SharedString::from((state / 1000).to_string());
            let [x, _] = Trip::follow(&to, [(state % 1000) as f32, 0.], window, cx);
            log(cx, x.round());
            div()
        }
    }
    Dot.into_any_element()
}

#[gpui::test]
fn the_dot_glides_between_options_and_stays_on_one_that_moves(cx: &mut TestAppContext) {
    let cx = stage(dot, cx);
    set(cx, 100);
    lines(cx);
    set(cx, 200);
    assert!(lines(cx).split(' ').all(|x| x == "200"));
    set(cx, 1300);
    frames(cx, 3);
    let glide = lines(cx);
    assert!(glide.starts_with("200 "), "{glide}");
    frames(cx, 60);
    assert!(lines(cx).ends_with(" 300"));
}

#[gpui::test]
fn a_screen_reader_knows_what_is_asked(cx: &mut TestAppContext) {
    let tree = crate::aria::testing::read(cx, || {
        RadioGroup::new("plan")
            .aria_label("Plan")
            .required(true)
            .invalid(true)
            .item(RadioGroupItem::new("pro").label("Pro").disabled(true))
    });
    assert_eq!(
        tree,
        "RadioGroup \"Plan\" required invalid\n  RadioButton \"Pro\" disabled off\n"
    );
}

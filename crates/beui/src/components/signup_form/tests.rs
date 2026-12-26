use super::*;
use gpui::{
    Context, Global, KeyUpEvent, Keystroke, Modifiers, MouseButton, Render, TestAppContext,
    VisualTestContext,
};
use std::time::Duration;

type Build = Box<dyn Fn() -> SignUpForm>;

struct Stage(Build);

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::interaction::browser_focus(div().size_full().child((self.0)()), window, cx)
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

fn stage(
    cx: &mut TestAppContext,
    build: impl Fn() -> SignUpForm + 'static,
) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Log::default());
    });
    let (_, cx) = cx.add_window_view(move |_, _| Stage(Box::new(build)));
    cx.simulate_resize(size(px(400.), px(900.)));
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

fn key(cx: &mut VisualTestContext, key: &'static str) {
    cx.simulate_keystrokes(key);
    let keystroke = Keystroke::parse(key).expect("a key");
    cx.simulate_event(KeyUpEvent { keystroke });
    frames(cx, 2);
}

fn click(cx: &mut VisualTestContext, x: f32, y: f32) {
    let at = point(px(x), px(y));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    frames(cx, 2);
}

/// Fills in everything with the keyboard, starting from nothing, and ends on the terms.
fn fill(cx: &mut VisualTestContext, email: &str) {
    for text in ["Ada", email, "long enough"] {
        key(cx, "tab");
        cx.simulate_input(text);
    }
    // Past the button that reveals the password.
    key(cx, "tab");
    key(cx, "tab");
    cx.simulate_input("long enough");
    key(cx, "tab");
    key(cx, "space");
}

fn form() -> SignUpForm {
    SignUpForm::new("form")
        .title(None::<SharedString>)
        .description(None::<SharedString>)
        .on_submit(|values, _, cx| {
            log(cx, format!("submit:{}", values.email));
            let taken = values.email.starts_with("taken");
            let timer = cx.background_executor().timer(Duration::from_millis(100));
            cx.spawn(async move |_| {
                timer.await;
                if taken { Err("taken") } else { Ok(()) }
            })
        })
}

#[gpui::test]
fn submits_once_it_is_valid(cx: &mut TestAppContext) {
    let cx = stage(cx, form);
    key(cx, "tab");
    key(cx, "enter");
    assert_eq!(lines(cx), "");
    let cx = stage(cx, form);
    fill(cx, "ada@b.co");
    key(cx, "tab");
    key(cx, "enter");
    // Nothing more happens while it waits, not even from a field.
    key(cx, "enter");
    assert_eq!(lines(cx), "submit:ada@b.co");
    frames(cx, 10);
    key(cx, "enter");
    assert_eq!(lines(cx), "submit:ada@b.co");
}

#[gpui::test]
fn enter_in_a_field_submits(cx: &mut TestAppContext) {
    let cx = stage(cx, form);
    fill(cx, "taken@b.co");
    key(cx, "shift-tab");
    key(cx, "enter");
    frames(cx, 10);
    assert_eq!(lines(cx), "submit:taken@b.co");
}

#[gpui::test]
fn the_caller_keeps_the_values_when_controlled(cx: &mut TestAppContext) {
    let cx = stage(cx, || {
        form()
            .values(SignUpValues {
                name: "Ada".into(),
                ..Default::default()
            })
            .on_values_change(|values, _, cx| log(cx, format!("{}:{}", values.name, values.terms)))
    });
    // Tab selects what is there, so this replaces it.
    key(cx, "tab");
    cx.simulate_input("!");
    frames(cx, 2);
    cx.simulate_input("?");
    frames(cx, 2);
    assert_eq!(lines(cx), "!:false Ada?:false");
}

#[gpui::test]
fn own_rules_and_a_fixed_status(cx: &mut TestAppContext) {
    let cx = stage(cx, || form().validate(|_| SignUpErrors::default()));
    // Every field is right, so the button at the bottom submits at once.
    for _ in 0..7 {
        key(cx, "tab");
    }
    key(cx, "enter");
    assert_eq!(lines(cx), "submit:");
    let cx = stage(cx, || {
        form()
            .validate(|_| SignUpErrors::default())
            .status(SignUpStatus::Loading)
    });
    click(cx, 200., 100.);
    key(cx, "enter");
    assert_eq!(lines(cx), "");
}

use super::*;
use gpui::{Global, Modifiers, Render, TestAppContext, VisualTestContext};
use std::time::Duration;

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

/// A form of one input, which `draw` makes from the text the app has.
struct Form {
    text: SharedString,
    field: Entity<Field>,
    draw: fn(&Form) -> Input,
}

impl Render for Form {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let input = (self.draw)(self);
        crate::interaction::browser_focus(div().size_full().child(input), window, cx)
    }
}

fn form(
    draw: fn(&Form) -> Input,
    cx: &mut TestAppContext,
) -> (Entity<Form>, &mut VisualTestContext) {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Log::default());
    });
    let (form, cx) = cx.add_window_view(move |window, cx| Form {
        text: "abc".into(),
        field: cx.new(|cx| Field::new(window, cx).with_text("abc")),
        draw,
    });
    cx.simulate_resize(size(px(400.), px(200.)));
    cx.update(|window, _| window.activate_window());
    frames(cx, 2);
    (form, cx)
}

fn frames(cx: &mut VisualTestContext, count: usize) {
    for _ in 0..count {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn click(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_click(point(px(x), px(y)), Modifiers::default());
    frames(cx, 1);
}

fn logging(input: Input) -> Input {
    input
        .on_change(|text, _, cx| log(cx, text))
        .on_submit(|text, _, cx| log(cx, format!("({text})")))
}

#[gpui::test]
fn it_keeps_its_own_text(cx: &mut TestAppContext) {
    let (_, cx) = form(|_| logging(Input::new("name").default_value("abc")), cx);
    cx.simulate_keystrokes("tab");
    cx.simulate_input("x");
    cx.simulate_input("y");
    cx.simulate_keystrokes("enter");
    // Tab selected what was there.
    assert_eq!(lines(cx), "x xy (xy)");
}

#[gpui::test]
fn a_controlled_value_changes_only_with_the_app(cx: &mut TestAppContext) {
    let draw = |form: &Form| logging(Input::new("name").value(form.text.clone()));
    let (form, cx) = form(draw, cx);
    click(cx, 390., 22.);
    cx.simulate_input("x");
    frames(cx, 1);
    cx.simulate_input("y");
    assert_eq!(lines(cx), "abcx abcy");
    form.update(cx, |form, cx| {
        form.text = "z".into();
        cx.notify();
    });
    frames(cx, 1);
    cx.simulate_input("!");
    assert_eq!(lines(cx), "z!");
}

#[gpui::test]
fn it_edits_the_fields_it_is_given(cx: &mut TestAppContext) {
    let draw = |form: &Form| logging(Input::new("name").field(&form.field));
    let (form, cx) = form(draw, cx);
    let field = cx.update(|window, cx| cx.new(|cx| Field::new(window, cx).with_text("other")));
    let old = form.update(cx, |form, cx| {
        cx.notify();
        std::mem::replace(&mut form.field, field.clone())
    });
    frames(cx, 1);
    old.update(cx, |field, cx| field.insert("?", cx));
    field.update(cx, |field, cx| field.insert("!", cx));
    cx.run_until_parked();
    assert_eq!(lines(cx), "other!");
}

#[gpui::test]
fn every_part_of_it_takes_presses(cx: &mut TestAppContext) {
    let draw = |form: &Form| {
        let button = div().id("clear").size_11();
        Input::new("name")
            .label("Name")
            .field(&form.field)
            .left_icon(lucide::MAIL)
            .right_icon(button.on_click(|_, _, cx| log(cx, "cleared")))
    };
    let (form, cx) = form(draw, cx);
    let field = form.read_with(cx, |form, _| form.field.clone());
    let mut focused_by = |x, y| {
        cx.update(|window, cx| {
            window.blur(cx);
            field.update(cx, |field, cx| field.move_to(1, cx));
        });
        frames(cx, 1);
        click(cx, x, y);
        cx.update(|window, cx| {
            (
                field.read(cx).is_focused(window),
                field.read(cx).selection(),
            )
        })
    };
    // The label, the icon, above the text's line, right of the text, and the button.
    assert_eq!(focused_by(15., 10.), (true, 1..1));
    assert_eq!(focused_by(20., 48.), (true, 0..0));
    assert_eq!(focused_by(300., 30.), (true, 3..3));
    assert_eq!(focused_by(300., 48.), (true, 3..3));
    assert_eq!(focused_by(380., 48.), (false, 1..1));
    assert_eq!(lines(cx), "cleared");
}

#[gpui::test]
fn a_disabled_one_takes_nothing(cx: &mut TestAppContext) {
    let draw = |_: &Form| logging(Input::new("name").label("Name").disabled(true));
    let (_, cx) = form(draw, cx);
    for (x, y) in [(15., 10.), (20., 48.), (200., 48.)] {
        click(cx, x, y);
        cx.simulate_input("x");
    }
    cx.simulate_keystrokes("tab");
    cx.simulate_input("x");
    assert_eq!(lines(cx), "");
}

#[test]
fn an_empty_message_is_no_error() {
    assert!(Input::new("name").error(Some("")).message.is_none());
    let input = Input::new("name").invalid(true).error(None::<&str>);
    assert!(input.invalid);
}

#[gpui::test]
fn a_mistake_is_read_out(cx: &mut TestAppContext) {
    let input = || {
        Input::new("email")
            .label("Email")
            .error(Some("Not an address"))
    };
    let tree = crate::aria::testing::read(cx, input);
    let expected = r#"
TextInput "Email" ="" (Not an address) invalid
Label ="Not an address" assertive
"#;
    assert_eq!(tree, expected.trim_start());
}

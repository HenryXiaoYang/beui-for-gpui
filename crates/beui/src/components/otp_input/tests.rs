use super::*;
use gpui::{ClipboardItem, Global, Modifiers, Render, TestAppContext, VisualTestContext};

/// What the caller keeps and hears.
#[derive(Default)]
struct Log {
    value: Option<SharedString>,
    echo: bool,
    disabled: bool,
    changes: Vec<String>,
    completed: Vec<String>,
}

impl Global for Log {}

struct Stage;

impl Render for Stage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let log = cx.global::<Log>();
        let mut input = OtpInput::new("code")
            .length(4)
            .disabled(log.disabled)
            .on_change(|code, window, cx| {
                let log = cx.global_mut::<Log>();
                log.changes.push(code.into());
                if log.echo {
                    log.value = Some(code.to_string().into());
                }
                window.refresh();
            })
            .on_complete(|code, _, cx| cx.global_mut::<Log>().completed.push(code.into()));
        if let Some(value) = &log.value {
            input = input.value(value.clone());
        }
        div().size_full().child(input)
    }
}

fn stage(log: Log, cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(log);
    });
    let (_, cx) = cx.add_window_view(|_, _| Stage);
    frame(cx);
    cx
}

fn frame(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_millis(16));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
}

/// Presses the middle of a slot.
fn press(cx: &mut VisualTestContext, slot: usize) {
    let at = point(px(slot as f32 * 56. + 24.), px(28.));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    frame(cx);
}

fn keys(cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    frame(cx);
}

fn paste(cx: &mut VisualTestContext, text: &str) {
    cx.write_to_clipboard(ClipboardItem::new_string(text.into()));
    keys(cx, "secondary-v");
}

fn last(cx: &mut VisualTestContext) -> String {
    cx.update(|_, cx| {
        cx.global::<Log>()
            .changes
            .last()
            .cloned()
            .unwrap_or_default()
    })
}

fn completed(cx: &mut VisualTestContext) -> Vec<String> {
    cx.update(|_, cx| cx.global::<Log>().completed.clone())
}

#[gpui::test]
fn typing_fills_the_slots_and_completes_once(cx: &mut TestAppContext) {
    let cx = stage(Log::default(), cx);
    press(cx, 3);
    keys(cx, "1 a 2 3");
    assert_eq!(last(cx), "123");
    assert!(completed(cx).is_empty());
    keys(cx, "4");
    // The last slot stays active, and a full code doesn't complete again.
    keys(cx, "5");
    assert_eq!(last(cx), "1235");
    assert_eq!(completed(cx), ["1234"]);
    keys(cx, "backspace 6");
    assert_eq!(completed(cx), ["1234", "1236"]);
}

#[gpui::test]
fn a_whole_code_can_be_pasted(cx: &mut TestAppContext) {
    let cx = stage(Log::default(), cx);
    press(cx, 0);
    paste(cx, "12-34 56");
    assert_eq!(completed(cx), ["1234"]);
    keys(cx, "home right");
    paste(cx, "88");
    assert_eq!(last(cx), "1884");
    paste(cx, "no digits");
    let changes = cx.update(|_, cx| cx.global::<Log>().changes.len());
    assert_eq!(changes, 2);
}

#[gpui::test]
fn autofill_starts_at_the_first_slot(cx: &mut TestAppContext) {
    let cx = stage(Log::default(), cx);
    press(cx, 0);
    keys(cx, "9 9");
    // As the platform hands it over: in one piece.
    let autofill = gpui::Keystroke {
        key: "autofill".into(),
        key_char: Some("1234".into()),
        ..Default::default()
    };
    cx.update(|window, cx| window.dispatch_keystroke(autofill, cx));
    frame(cx);
    assert_eq!(completed(cx), ["1234"]);
}

#[gpui::test]
fn keys_and_presses_choose_the_slot(cx: &mut TestAppContext) {
    let echo = Log {
        value: Some("".into()),
        echo: true,
        ..Log::default()
    };
    let cx = stage(echo, cx);
    press(cx, 0);
    keys(cx, "1 2 3 4 left left backspace");
    assert_eq!(last(cx), "134");
    // The hole survives the caller echoing the value, and Backspace steps back from it.
    keys(cx, "7");
    assert_eq!(last(cx), "1734");
    keys(cx, "home delete right right delete");
    assert_eq!(last(cx), "74");
    press(cx, 3);
    keys(cx, "5");
    assert_eq!(last(cx), "574");
    keys(cx, "end backspace backspace backspace backspace backspace");
    assert_eq!(last(cx), "");
}

#[gpui::test]
fn a_new_value_replaces_the_digits(cx: &mut TestAppContext) {
    let seeded = Log {
        value: Some("12".into()),
        echo: true,
        ..Log::default()
    };
    let cx = stage(seeded, cx);
    press(cx, 2);
    cx.update(|window, cx| {
        cx.global_mut::<Log>().value = Some("987".into());
        window.refresh();
    });
    frame(cx);
    keys(cx, "6");
    assert_eq!(last(cx), "986");
}

#[gpui::test]
fn a_disabled_input_takes_nothing(cx: &mut TestAppContext) {
    let disabled = Log {
        disabled: true,
        ..Log::default()
    };
    let cx = stage(disabled, cx);
    press(cx, 0);
    keys(cx, "1 backspace");
    paste(cx, "1234");
    assert_eq!(last(cx), "");
    assert!(completed(cx).is_empty());
}

#[gpui::test]
fn a_cleared_code_is_typed_from_the_start(cx: &mut TestAppContext) {
    let echo = Log {
        value: Some("".into()),
        echo: true,
        ..Log::default()
    };
    let cx = stage(echo, cx);
    press(cx, 0);
    keys(cx, "1 2 3 4");
    // As an app does after a wrong code.
    cx.update(|window, cx| {
        cx.global_mut::<Log>().value = Some("".into());
        window.refresh();
    });
    frame(cx);
    keys(cx, "5 6");
    assert_eq!(last(cx), "56");
    keys(cx, "7 8");
    assert_eq!(completed(cx), ["1234", "5678"]);
}

struct Bare(Entity<State>);

impl Render for Bare {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

#[gpui::test]
fn an_input_method_enters_a_digit_once(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let (view, cx) = cx.add_window_view(|window, cx| {
        let input = OtpInput::new("code").length(4);
        Bare(cx.new(|cx| State::new(&input, window, cx)))
    });
    let state = view.read_with(cx, |view, _| view.0.clone());
    let field = state.read_with(cx, |state, _| state.field.clone());
    let shown = |cx: &mut VisualTestContext| state.read_with(cx, |state, _| state.code.text());
    let write = |text: &str, marked: bool, cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            field.update(cx, |field, cx| match marked {
                true => field.replace_and_mark_text_in_range(None, text, None, window, cx),
                false => field.replace_text_in_range(None, text, window, cx),
            })
        });
        cx.run_until_parked();
    };
    write("１", true, cx);
    assert_eq!(shown(cx), "");
    write("１", false, cx);
    assert_eq!(shown(cx), "1");
    // Given up again.
    write("2", true, cx);
    write("", true, cx);
    write("あ", false, cx);
    assert_eq!(shown(cx), "1");
    write("2", false, cx);
    assert_eq!(shown(cx), "12");
}

#[gpui::test]
fn a_screen_reader_hears_what_is_wrong(cx: &mut TestAppContext) {
    let tree = crate::aria::testing::read(cx, || {
        OtpInput::new("code")
            .status(OtpStatus::Error)
            .error_message("Wrong code")
    });
    assert!(tree.contains("invalid"), "{tree}");
    assert!(tree.contains(r#"Label ="Wrong code" polite"#), "{tree}");
}

/// It is drawn again when the caret changes, and must not find that this was a moment too early.
#[gpui::test]
fn a_blinking_caret_rests_between_two_fades(cx: &mut TestAppContext) {
    let draws = Rc::new(std::cell::Cell::new(0));
    let drawn = draws.clone();
    let page = move |_: &mut Window, _: &mut App| {
        drawn.set(drawn.get() + 1);
        assert!(drawn.get() < 2000, "it is drawn without an end");
        OtpInput::new("code").auto_focus(true)
    };
    let cx = crate::testing::window(None, page, cx);
    crate::testing::frames(cx, 60);
    draws.set(0);
    crate::testing::frames(cx, 625);
    // Ten seconds, each with a fade that takes a third of it.
    assert!((200..300).contains(&draws.get()), "{}", draws.get());
}

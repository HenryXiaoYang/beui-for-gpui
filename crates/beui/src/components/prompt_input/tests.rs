use super::*;
use crate::shared::agent::stage::{change, frames, press, stage};
use gpui::{ClipboardItem, TestAppContext, VisualTestContext};

#[test]
fn a_slash_counts_at_the_start_of_a_word() {
    use commands::slash_word;
    assert_eq!(slash_word("/"), Some(0));
    assert_eq!(slash_word("Fix\n/re-vi_ew2"), Some(4));
    assert_eq!(slash_word("é /plan"), Some(3));
    for text in ["", "plan", "and/or", "/plan ", "/a/b", "/pl\u{e4}n"] {
        assert_eq!(slash_word(text), None, "{text:?}");
    }
}

#[test]
fn it_scrolls_as_chrome_does() {
    let line = |number: usize| TOP + LINE * (number - 1) as f32 + 3.5;
    // Measured in Chrome, which rounds down on screens without fractional pixels.
    for (scrolled, number, typed, expected) in [
        (0., 8, true, 2.5),
        (2., 9, true, 26.5),
        (410., 18, false, 410.),
        (410.5, 17, false, 306.),
        (306., 13, false, 297.5),
        (57., 2, false, 0.),
        (2., 9, false, 114.),
        (297., 12, true, 273.5),
    ] {
        assert_eq!(
            reveal(scrolled, 192., line(number), typed),
            expected,
            "{number}"
        );
    }
}

#[derive(Clone, Default)]
struct Demo {
    field: Option<Entity<Field>>,
    loading: bool,
    heard: Vec<String>,
}

impl gpui::Global for Demo {}

fn hear(cx: &mut App, what: impl Into<String>) {
    let what = what.into();
    change(cx, |demo: &mut Demo| demo.heard.push(what));
}

fn page(demo: &Demo, window: &mut Window, cx: &mut App) -> AnyElement {
    let field =
        window.use_keyed_state("field", cx, |window, cx| Field::new(window, cx).multiline());
    if demo.field.is_none() {
        cx.global_mut::<Demo>().field = Some(field.clone());
        field.focus_handle(cx).focus(window, cx);
    }
    let input = PromptInput::new(&field)
        .models([
            PromptModel::new("a", "A model with a long name").icon(lucide::BOT),
            PromptModel::new("b", "B"),
        ])
        .actions([PromptAction::new("file", "Attach file")])
        .commands([
            PromptCommand::new("plan", "Plan"),
            PromptCommand::new("explain", "Explain"),
        ])
        .loading(demo.loading)
        .on_submit(|prompt, model, _, cx| hear(cx, format!("{prompt}|{}", model.unwrap())))
        .on_command(|command, _, cx| hear(cx, format!("/{command}")))
        .on_stop(|_, cx| hear(cx, "stop"))
        .on_attach(|files, _, cx| hear(cx, format!("{} attached", files.len())));
    div()
        .pt(px(200.))
        .w(px(180.))
        .child(input)
        .into_any_element()
}

fn start(cx: &mut TestAppContext) -> (Entity<Field>, &mut VisualTestContext) {
    let cx = stage(Demo::default(), page, cx);
    frames(cx, 2);
    let field = cx
        .update(|_, cx| cx.global::<Demo>().field.clone())
        .unwrap();
    (field, cx)
}

fn heard(cx: &mut VisualTestContext) -> Vec<String> {
    cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Demo>().heard))
}

fn written(field: &Entity<Field>, cx: &mut VisualTestContext) -> String {
    field.read_with(cx, |field, _| field.text().to_string())
}

#[gpui::test]
fn enter_sends_and_shift_enter_breaks_the_line(cx: &mut TestAppContext) {
    let (field, cx) = start(cx);
    press(cx, "enter");
    assert!(heard(cx).is_empty(), "there is nothing to send");
    cx.simulate_input(" one");
    press(cx, "shift-enter");
    cx.simulate_input("two");
    press(cx, "enter");
    assert_eq!(heard(cx), ["one\ntwo|a"]);
    assert_eq!(written(&field, cx), "");

    cx.simulate_input("three");
    cx.update(|_, cx| change(cx, |demo: &mut Demo| demo.loading = true));
    frames(cx, 1);
    press(cx, "enter");
    assert!(heard(cx).is_empty(), "an answer is on its way");
    assert_eq!(written(&field, cx), "three");
    press(cx, "tab enter");
    assert_eq!(heard(cx), ["stop"]);
}

#[gpui::test]
fn enter_that_confirms_a_composed_word_does_not_send(cx: &mut TestAppContext) {
    let (field, cx) = start(cx);
    let compose = |text: &str, done: bool, cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            field.update(cx, |field, cx| {
                if done {
                    field.replace_text_in_range(None, text, window, cx);
                } else {
                    field.replace_and_mark_text_in_range(None, text, None, window, cx);
                }
            });
        });
        frames(cx, 1);
    };
    compose("ni hao", false, cx);
    press(cx, "enter");
    assert!(heard(cx).is_empty());
    assert_eq!(written(&field, cx), "ni hao");
    compose("你好", true, cx);
    press(cx, "enter");
    assert_eq!(heard(cx), ["你好|a"]);
}

#[gpui::test]
fn commands_are_picked_by_key(cx: &mut TestAppContext) {
    let (field, cx) = start(cx);
    cx.simulate_input("é /pla");
    frames(cx, 1);
    press(cx, "down tab");
    assert_eq!(heard(cx), ["/explain"]);
    assert_eq!(written(&field, cx), "é /explain ");
    cx.simulate_input("/");
    frames(cx, 1);
    press(cx, "escape enter");
    assert_eq!(heard(cx), ["é /explain /|a"], "Escape closed the list");
    // It was closed for that slash only.
    cx.simulate_input("/");
    // The key comes before the next frame.
    press(cx, "enter");
    assert_eq!(heard(cx), ["/plan"]);
}

#[gpui::test]
fn files_are_pasted_as_attachments(cx: &mut TestAppContext) {
    let (field, cx) = start(cx);
    let paste = if cfg!(target_os = "macos") {
        "cmd-v"
    } else {
        "ctrl-v"
    };
    let paths = ExternalPaths(["a.txt".into(), "b.txt".into()].into_iter().collect());
    let entries = vec![ClipboardEntry::ExternalPaths(paths)];
    cx.update(|_, cx| cx.write_to_clipboard(ClipboardItem { entries }));
    press(cx, paste);
    assert_eq!(heard(cx), ["2 attached"]);
    cx.update(|_, cx| cx.write_to_clipboard(ClipboardItem::new_string("words".into())));
    press(cx, paste);
    assert_eq!(written(&field, cx), "words");
}

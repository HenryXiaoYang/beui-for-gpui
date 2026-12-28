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

#[derive(Clone, Default)]
struct Demo {
    field: Option<Entity<Field>>,
    loading: bool,
    disabled: bool,
    /// How many commands there are besides the two.
    more: usize,
    heard: Vec<String>,
}

impl gpui::Global for Demo {}

fn hear(cx: &mut App, what: impl Into<String>) {
    let what = what.into();
    change(cx, |demo: &mut Demo| demo.heard.push(what));
}

fn page(demo: &Demo, window: &mut Window, cx: &mut App) -> AnyElement {
    let field = window.use_keyed_state("field", cx, Field::new);
    if demo.field.is_none() {
        cx.global_mut::<Demo>().field = Some(field.clone());
        field.focus_handle(cx).focus(window, cx);
    }
    let input = PromptInput::new("prompt")
        .field(&field)
        .models([
            PromptModel::new("a", "A model with a long name").icon(lucide::BOT),
            PromptModel::new("b", "B"),
        ])
        .actions([PromptAction::new("file", "Attach file")])
        .commands([
            PromptCommand::new("plan", "Plan"),
            PromptCommand::new("explain", "Explain"),
        ])
        .commands((0..demo.more).map(|nth| PromptCommand::new(format!("more{nth}"), "More")))
        .loading(demo.loading)
        .disabled(demo.disabled)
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
    // GPUI would panic if a screen reader found one id twice.
    cx.simulate_accessibility_activation();
    cx.simulate_input("é /pla");
    frames(cx, 1);
    let tree = crate::aria::testing::tree(cx);
    for line in [
        r#"Label ="Plan" polite"#,
        r#"Button "Add to prompt" opens menu collapsed"#,
    ] {
        assert!(tree.contains(line), "{line} is missing in {tree}");
    }
    press(cx, "down");
    let tree = crate::aria::testing::tree(cx);
    assert!(tree.contains(r#"Label ="Explain" polite"#), "{tree}");
    press(cx, "tab");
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
fn only_the_rows_near_view_of_a_long_list_are_drawn(cx: &mut TestAppContext) {
    let (_, cx) = start(cx);
    cx.update(|_, cx| change(cx, |demo: &mut Demo| demo.more = 500));
    cx.simulate_input("/more");
    frames(cx, 30);
    let rows = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            window.refresh();
            BUILT.set(0);
            window.draw(cx).clear(cx);
        });
        BUILT.get()
    };
    assert!(rows(cx) < 40, "{}", rows(cx));
    for _ in 0..60 {
        press(cx, "down");
    }
    assert!(rows(cx) < 40, "{}", rows(cx));
    // The one the keys have reached is at the bottom of the list, which is 16 pixels above the input.
    cx.simulate_click(point(px(90.), px(200. - 32.)), gpui::Modifiers::default());
    assert_eq!(heard(cx), ["/more60"]);
}

#[gpui::test]
fn a_screen_reader_finds_every_command(cx: &mut TestAppContext) {
    let (_, cx) = start(cx);
    cx.update(|_, cx| change(cx, |demo: &mut Demo| demo.more = 100));
    cx.simulate_input("/more");
    frames(cx, 30);
    let tree = crate::aria::testing::tree(cx);
    assert_eq!(tree.matches("ListBoxOption").count(), 100);
}

thread_local! {
    /// How many rows were built.
    pub(super) static BUILT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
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

#[gpui::test]
fn a_disabled_input_that_has_the_focus_takes_no_files(cx: &mut TestAppContext) {
    let (field, cx) = start(cx);
    cx.update(|_, cx| change(cx, |demo: &mut Demo| demo.disabled = true));
    frames(cx, 2);
    assert!(cx.update(|window, cx| field.read(cx).is_focused(window)));
    let paths = ExternalPaths(["a.txt".into()].into_iter().collect());
    let entries = vec![ClipboardEntry::ExternalPaths(paths.clone())];
    cx.update(|_, cx| cx.write_to_clipboard(ClipboardItem { entries }));
    press(cx, "cmd-v");
    press(cx, "ctrl-v");
    let position = point(px(50.), px(230.));
    cx.simulate_event(gpui::FileDropEvent::Entered { position, paths });
    cx.simulate_event(gpui::FileDropEvent::Submit { position });
    assert!(heard(cx).is_empty(), "it took files");
}

#[gpui::test]
fn dropped_files_and_pasted_pictures_are_attachments(cx: &mut TestAppContext) {
    let (field, cx) = start(cx);
    let paths = ExternalPaths(["a.txt".into(), "b".into()].into_iter().collect());
    let position = point(px(50.), px(230.));
    cx.simulate_event(gpui::FileDropEvent::Entered { position, paths });
    cx.simulate_event(gpui::FileDropEvent::Submit { position });
    assert_eq!(heard(cx), ["2 attached"]);

    let paste = if cfg!(target_os = "macos") {
        "cmd-v"
    } else {
        "ctrl-v"
    };
    let picture =
        || ClipboardEntry::Image(gpui::Image::from_bytes(gpui::ImageFormat::Png, vec![1]));
    let entries = vec![picture()];
    cx.update(|_, cx| cx.write_to_clipboard(ClipboardItem { entries }));
    press(cx, paste);
    assert_eq!(heard(cx), ["1 attached"]);
    // What was copied from a spreadsheet also comes as a picture.
    let mut entries = ClipboardItem::new_string("1\t2".into())
        .into_entries()
        .collect::<Vec<_>>();
    entries.push(picture());
    cx.update(|_, cx| cx.write_to_clipboard(ClipboardItem { entries }));
    press(cx, paste);
    assert!(heard(cx).is_empty());
    assert_eq!(written(&field, cx), "1\t2");
}

#[gpui::test]
fn it_takes_very_long_texts(cx: &mut TestAppContext) {
    let (field, cx) = start(cx);
    let words = "A long prompt, with /slashes\nand 👩‍👩‍👧 e\u{301}. ".repeat(2500);
    let line = "0123456789".repeat(10_000);
    for content in [words, line] {
        cx.update(|_, cx| cx.write_to_clipboard(ClipboardItem::new_string(content.clone())));
        press(
            cx,
            if cfg!(target_os = "macos") {
                "cmd-v"
            } else {
                "ctrl-v"
            },
        );
        cx.simulate_input("x");
        press(cx, "backspace backspace");
        press(
            cx,
            if cfg!(target_os = "macos") {
                "cmd-z cmd-z cmd-z"
            } else {
                "ctrl-z ctrl-z ctrl-z"
            },
        );
        assert_eq!(written(&field, cx).len(), 0);
        press(
            cx,
            if cfg!(target_os = "macos") {
                "cmd-shift-z"
            } else {
                "ctrl-shift-z"
            },
        );
        assert!(written(&field, cx) == content);
        press(cx, "enter");
        assert!(heard(cx) == [format!("{}|a", content.trim())]);
    }
}

#[gpui::test]
fn the_app_may_change_the_text_at_any_time(cx: &mut TestAppContext) {
    let (field, cx) = start(cx);
    let set = |text: &str, cx: &mut VisualTestContext| {
        cx.update(|_, cx| field.update(cx, |field, cx| field.set_text(text, cx)));
        frames(cx, 1);
    };
    cx.simulate_input("/");
    frames(cx, 20);
    set("", cx);
    press(cx, "enter");
    assert!(
        heard(cx).is_empty(),
        "the list of commands is on its way out"
    );
    cx.update(|window, cx| {
        field.update(cx, |field, cx| {
            field.replace_and_mark_text_in_range(None, "ni", None, window, cx);
        });
    });
    set("Summarize 日本", cx);
    press(cx, "backspace enter");
    assert_eq!(
        heard(cx),
        ["Summarize 日|a"],
        "nothing is composed any more"
    );
}

#[derive(Clone, Default)]
struct Pair {
    text: SharedString,
    refuse: bool,
    heard: Vec<String>,
}

impl gpui::Global for Pair {}

fn pair(pair: &Pair, _: &mut Window, _: &mut App) -> AnyElement {
    let note = |what: String, cx: &mut App| change(cx, |pair: &mut Pair| pair.heard.push(what));
    let own = PromptInput::new("own")
        .default_value("abc")
        .on_change(move |text, _, cx| note(text.into(), cx))
        .on_submit(move |prompt, _, _, cx| note(format!("own: {prompt}"), cx));
    let controlled = PromptInput::new("controlled")
        .value(pair.text.clone())
        .on_change(|text, _, cx| {
            let text = SharedString::from(text.to_uppercase());
            change(cx, |pair: &mut Pair| {
                if !pair.refuse {
                    pair.text = text;
                }
            });
        })
        .on_submit(move |prompt, _, _, cx| note(format!("controlled: {prompt}"), cx));
    let inputs = [own, controlled].map(|input| div().h(px(120.)).child(input));
    div().w(px(300.)).children(inputs).into_any_element()
}

#[gpui::test]
fn two_inputs_keep_to_themselves(cx: &mut TestAppContext) {
    let cx = stage(Pair::default(), pair, cx);
    cx.simulate_accessibility_activation();
    let heard = |cx: &mut VisualTestContext| {
        frames(cx, 1);
        cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Pair>().heard))
    };
    frames(cx, 2);
    crate::shared::agent::stage::click(cx, 100., 20.);
    cx.simulate_input("d");
    crate::shared::agent::stage::click(cx, 100., 140.);
    cx.simulate_input("x");
    frames(cx, 1);
    cx.simulate_input("y");
    assert_eq!(heard(cx), ["abcd"]);
    press(cx, "enter");
    assert_eq!(heard(cx), ["controlled: XY"]);
    press(cx, "enter");
    assert_eq!(heard(cx), ["controlled: XY"], "the app has to empty it");
    cx.update(|_, cx| change(cx, |pair: &mut Pair| pair.refuse = true));
    cx.simulate_input("z");
    press(cx, "enter");
    assert_eq!(heard(cx), ["controlled: XY"]);
    crate::shared::agent::stage::click(cx, 100., 20.);
    press(cx, "enter enter");
    assert_eq!(heard(cx), ["own: abcd"]);
}

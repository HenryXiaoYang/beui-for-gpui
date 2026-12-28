use super::*;
use gpui::{Modifiers, Render, TestAppContext, VisualTestContext};

struct Page {
    field: Entity<Field>,
    width: f32,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let field = field(&self.field);
        div()
            .type_px(16., 20.)
            .child(div().w(px(self.width)).child(field))
    }
}

fn page(
    width: f32,
    make: fn(Field) -> Field,
    cx: &mut TestAppContext,
) -> (Entity<Field>, &mut VisualTestContext) {
    cx.update(crate::init);
    let (page, cx) = cx.add_window_view(|window, cx| Page {
        field: cx.new(|cx| make(Field::new(window, cx))),
        width,
    });
    let field = page.read_with(cx, |page, _| page.field.clone());
    cx.update(|window, cx| {
        window.activate_window();
        window.focus(&field.focus_handle(cx), cx);
    });
    cx.run_until_parked();
    (field, cx)
}

/// The text with `[` and `]` around the selection, or `|` for the caret.
fn shown(field: &Entity<Field>, cx: &mut VisualTestContext) -> String {
    cx.run_until_parked();
    field.read_with(cx, |field, _| {
        let range = field.selection();
        let mut text = field.text.clone();
        if range.is_empty() {
            text.insert(range.start, '|');
        } else {
            text.insert(range.end, ']');
            text.insert(range.start, '[');
        }
        text
    })
}

fn insert(field: &Entity<Field>, text: &str, cx: &mut VisualTestContext) {
    field.update(cx, |field, cx| field.insert(text, cx));
    cx.run_until_parked();
}

/// Rows as text, to compare layouts that are cut into other pieces.
fn rows(field: &Field) -> Vec<(usize, usize, f32)> {
    let rows = field.layout.as_ref().unwrap().rows.iter();
    rows.map(|row| (row.start, row.end, row.width.round()))
        .collect()
}

/// Where the rows start and end when `Text` lays them out.
fn plain(field: &Entity<Field>, cx: &mut VisualTestContext) -> Vec<(usize, usize)> {
    let content = field.read_with(cx, |field, _| field.text.clone());
    let style = gpui::TextStyle {
        font_size: px(16.).into(),
        ..Default::default()
    };
    let shaped = cx.update(|window, _| text(content.clone()).break_words().shape(&style, window));
    let lines = shaped.wrap(Some(160.), None).into_iter();
    let offset = |index: usize| {
        let cluster = shaped.clusters.get(index);
        cluster.map_or(content.len(), |cluster| cluster.start)
    };
    let mut rows: Vec<_> = lines
        .map(|line| (offset(line.start), offset(line.end)))
        .collect();
    if content.ends_with('\n') {
        rows.push((content.len(), content.len()));
    }
    rows
}

#[gpui::test]
fn edits_wrap_as_if_everything_was_laid_out_again(cx: &mut TestAppContext) {
    let (field, cx) = page(160., |field| field.multiline(true), cx);
    let long = "words and more 世界 ".repeat(80);
    let parts = [
        "a",
        "\n",
        "word ",
        "\n\nx",
        "\u{1f469}\u{200d}\u{1f467}",
        "e\u{301}",
        "(",
        "",
        " ",
        &"z".repeat(2600),
        &long,
        "one\ntwo\n",
        "日本語",
    ];
    let mut seed = 7_usize;
    let mut random = |below: usize| {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 33) % below.max(1)
    };
    for step in 0..60 {
        let (from, len, part) = (random(1 << 30), random(40), parts[random(parts.len())]);
        let len = if step % 12 == 11 { 1 << 30 } else { len };
        field.update(cx, |field, cx| {
            let from = field
                .text
                .floor_char_boundary(from % (field.text.len() + 1));
            let to = field.text.floor_char_boundary(from + len);
            field.replace(from..to, part, cx);
        });
        cx.run_until_parked();
        let edited = field.read_with(cx, |field, _| rows(field));
        assert_eq!(
            edited.iter().map(|row| (row.0, row.1)).collect::<Vec<_>>(),
            plain(&field, cx),
            "step {step}"
        );
        field.update(cx, |field, cx| {
            field.layout = None;
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(
            edited,
            field.read_with(cx, |field, _| rows(field)),
            "step {step}"
        );
    }
}

#[gpui::test]
fn undo_goes_step_by_step(cx: &mut TestAppContext) {
    let (field, cx) = page(400., |field| field.multiline(true).with_text("abc"), cx);
    let undo = if cfg!(target_os = "macos") {
        "cmd-z"
    } else {
        "ctrl-z"
    };
    let redo = if cfg!(target_os = "macos") {
        "cmd-shift-z"
    } else {
        "ctrl-shift-z"
    };
    cx.simulate_input("de");
    cx.simulate_keystrokes("enter f backspace g backspace backspace");
    assert_eq!(shown(&field, cx), "abcde|");
    // As in Chrome: two were deleted in a row, then one typed after a deletion, then all the rest.
    let steps = ["abcde\ng|", "abcde\nf|", "abc|"];
    for step in steps {
        cx.simulate_keystrokes(undo);
        assert_eq!(shown(&field, cx), step);
    }
    cx.simulate_keystrokes(undo);
    assert_eq!(shown(&field, cx), "abc|", "there is nothing left");
    for step in ["abcde\nf|", "abcde\ng|", "abcde|"] {
        cx.simulate_keystrokes(redo);
        assert_eq!(shown(&field, cx), step);
    }

    let paste = "long ".repeat(30_000);
    insert(&field, &paste, cx);
    cx.simulate_input("x");
    cx.simulate_keystrokes(&format!("{undo} {undo}"));
    assert_eq!(shown(&field, cx), "abcde|");
}

#[gpui::test]
fn a_composed_word_is_one_step(cx: &mut TestAppContext) {
    let (field, cx) = page(400., |field| field.with_text("ab"), cx);
    for at in [0, 1, 2] {
        field.update(cx, |field, cx| field.move_to(at, cx));
        for (text, done) in [
            ("n", false),
            ("ni", false),
            ("n", false),
            ("nihao", false),
            ("你好", true),
        ] {
            cx.update(|window, cx| {
                field.update(cx, |field, cx| match done {
                    true => field.replace_text_in_range(None, text, window, cx),
                    false => {
                        let caret = text.len()..text.len();
                        field.replace_and_mark_text_in_range(None, text, Some(caret), window, cx);
                        assert_eq!(field.marked, Some(at..at + text.len()));
                    }
                });
            });
            cx.run_until_parked();
        }
        let mut written = "ab".to_string();
        written.insert_str(at, "你好|");
        assert_eq!(shown(&field, cx), written);
        field.update(cx, |field, cx| field.undo(cx));
        assert_eq!(field.read_with(cx, |field, _| field.text.clone()), "ab");
    }
}

#[gpui::test]
fn the_caret_stays_on_its_row_where_a_word_wraps(cx: &mut TestAppContext) {
    let (field, cx) = page(
        100.,
        |field| field.multiline(true).with_text("a".repeat(60)),
        cx,
    );
    let (width, count) = field.read_with(cx, |field, _| {
        let row = field.layout.as_ref().unwrap().rows[0];
        (row.width, row.end)
    });
    assert!(count > 3 && count < 60, "{count}");
    cx.simulate_click(point(px(width - 1.), px(5.)), Modifiers::default());
    let row = |cx: &mut VisualTestContext| {
        cx.run_until_parked();
        field.read_with(cx, |field, _| {
            (field.head, field.row(field.layout.as_ref().unwrap()))
        })
    };
    assert_eq!(row(cx), (count, 0));
    cx.simulate_keystrokes("down");
    assert_eq!(row(cx), (count * 2, 1));
    cx.simulate_keystrokes("home");
    assert_eq!(row(cx), (count, 1));
    cx.simulate_keystrokes("end left right");
    assert_eq!(row(cx), (count * 2, 2));
}

#[gpui::test]
fn up_and_down_keep_their_column(cx: &mut TestAppContext) {
    let (field, cx) = page(
        400.,
        |field| field.multiline(true).with_text("aaaaaa\nb\naaaa"),
        cx,
    );
    cx.simulate_keystrokes("up up");
    assert_eq!(shown(&field, cx), "aaaa|aa\nb\naaaa");
    cx.simulate_keystrokes("down down down");
    assert_eq!(shown(&field, cx), "aaaaaa\nb\naaaa|");
    cx.simulate_keystrokes("up up up");
    assert_eq!(shown(&field, cx), "|aaaaaa\nb\naaaa");
}

#[gpui::test]
fn two_clicks_take_words_and_three_paragraphs(cx: &mut TestAppContext) {
    let (field, cx) = page(
        400.,
        |field| field.multiline(true).with_text("one two\nthree four\nfive"),
        cx,
    );
    let at = |index: usize, cx: &mut VisualTestContext| {
        field.read_with(cx, |field, _| {
            let layout = field.layout.as_ref().unwrap();
            let row = layout.row_at(index, false);
            point(px(layout.x(row, index) + 1.), px(row as f32 * 20. + 10.))
        })
    };
    let press = |position, click_count, cx: &mut VisualTestContext| {
        cx.simulate_event(MouseDownEvent {
            button: MouseButton::Left,
            position,
            modifiers: Modifiers::default(),
            click_count,
            first_mouse: false,
        });
    };
    let (two, four) = (at(5, cx), at(15, cx));
    press(two, 2, cx);
    assert_eq!(shown(&field, cx), "one [two]\nthree four\nfive");
    cx.simulate_mouse_move(four, MouseButton::Left, Modifiers::default());
    assert_eq!(shown(&field, cx), "one [two\nthree four]\nfive");
    let one = at(1, cx);
    cx.simulate_mouse_move(one, MouseButton::Left, Modifiers::default());
    assert_eq!(shown(&field, cx), "[one two]\nthree four\nfive");
    // The button was let go outside of the window.
    cx.simulate_mouse_move(four, None, Modifiers::default());
    cx.simulate_mouse_move(two, MouseButton::Left, Modifiers::default());
    assert_eq!(shown(&field, cx), "[one two]\nthree four\nfive");
    press(four, 3, cx);
    assert_eq!(shown(&field, cx), "one two\n[three four\n]five");
}

/// What Chrome 159 does on Windows with the same keys and clicks.
#[cfg(target_os = "windows")]
#[gpui::test]
fn keys_and_clicks_are_those_of_windows(cx: &mut TestAppContext) {
    let (field, cx) = page(
        400.,
        |field| {
            field
                .multiline(true)
                .with_text("foo bar  baz, it's x-y\nend")
        },
        cx,
    );
    cx.simulate_keystrokes("ctrl-home");
    let caret = |cx: &mut VisualTestContext| shown(&field, cx).find('|').unwrap();
    for stop in [4, 9, 12, 14, 19, 20, 21, 22, 23] {
        cx.simulate_keystrokes("ctrl-right");
        assert_eq!(caret(cx), stop);
    }
    cx.simulate_keystrokes("ctrl-end");
    assert_eq!(caret(cx), 26);
    cx.simulate_keystrokes("ctrl-home right right right right ctrl-delete");
    assert_eq!(shown(&field, cx), "foo |baz, it's x-y\nend");
    cx.simulate_keystrokes("ctrl-home ctrl-shift-right shift-delete");
    assert_eq!(shown(&field, cx), "|baz, it's x-y\nend");
    cx.simulate_keystrokes("shift-insert shift-insert shift-left ctrl-insert right shift-insert");
    assert_eq!(shown(&field, cx), "foo foo  |baz, it's x-y\nend");
    // AltGr with a letter writes another letter.
    cx.simulate_keystrokes("ctrl-alt-a ctrl-alt-x ctrl-alt-v");
    assert_eq!(shown(&field, cx), "foo foo  |baz, it's x-y\nend");

    field.update(cx, |field, cx| field.set_text("foo bar  baz", cx));
    cx.run_until_parked();
    for (x, taken) in [(5., "[foo ]bar  baz"), (300., "foo bar  [baz]")] {
        cx.simulate_event(MouseDownEvent {
            button: MouseButton::Left,
            position: point(px(x), px(10.)),
            modifiers: Modifiers::default(),
            click_count: 2,
            first_mouse: false,
        });
        assert_eq!(shown(&field, cx), taken);
    }
}

#[cfg(not(target_os = "linux"))]
#[gpui::test]
fn up_and_down_reach_the_ends_of_a_line(cx: &mut TestAppContext) {
    let (field, cx) = page(400., |field| field.with_text("one two"), cx);
    cx.simulate_keystrokes("up");
    assert_eq!(shown(&field, cx), "|one two");
    cx.simulate_keystrokes("down");
    assert_eq!(shown(&field, cx), "one two|");
}

#[gpui::test]
fn keys_that_come_before_the_next_frame_find_their_way(cx: &mut TestAppContext) {
    let (field, cx) = page(
        400.,
        |field| field.multiline(true).with_text("aaaa\nbbbb"),
        cx,
    );
    let key = |name: &'static str| KeyDownEvent {
        keystroke: gpui::Keystroke::parse(name).unwrap(),
        is_held: false,
        prefer_character_input: false,
    };
    field.update(cx, |field, cx| {
        field.set_text("日本語\n日本語", cx);
        for name in [
            "home",
            "end",
            "up",
            "x",
            "down",
            "shift-home",
            "backspace",
            "é",
        ] {
            field.key_down(&key(name), cx);
        }
        field.set_text("", cx);
        for name in ["down", "up", "end", "backspace", "delete"] {
            field.key_down(&key(name), cx);
        }
    });
    assert_eq!(shown(&field, cx), "|");
}

#[test]
fn the_caret_stays_in_view_as_in_chrome() {
    // Lines of 24 pixels under a padding of 6.
    let line = |number: usize| 6. + 24. * (number - 1) as f32 + 3.5;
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
            reveal(scrolled, 192., line(number), 17., typed),
            expected,
            "{number}"
        );
    }
}

struct Scrolled(Entity<Field>, gpui::ScrollHandle);

impl Render for Scrolled {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("scroll")
            .h(px(60.))
            .overflow_y_scroll()
            .track_scroll(&self.1)
            .type_px(14., 20.)
            .child(field(&self.0).keep_caret_in_view(&self.1))
    }
}

#[gpui::test]
fn a_scrolling_element_follows_the_caret(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let scroll = gpui::ScrollHandle::new();
    let (page, cx) = cx.add_window_view(|window, cx| {
        let text = "a\n".repeat(9);
        let field = cx.new(|cx| Field::new(window, cx).multiline(true).with_text(text));
        Scrolled(field, scroll.clone())
    });
    let field = page.read_with(cx, |page, _| page.0.clone());
    cx.update(|window, cx| {
        window.activate_window();
        window.focus(&field.focus_handle(cx), cx);
    });
    let mut after = |keys: &str| {
        cx.simulate_keystrokes(keys);
        cx.run_until_parked();
        -f32::from(scroll.offset().y)
    };
    // Ten lines of 20 pixels, of which three show. The caret leaves 1.5 of its line free.
    assert_eq!(after("b"), 138.5);
    assert_eq!(after("up up"), 138.5, "still in sight");
    assert_eq!(after("up"), 100., "to the middle");
    let to_start = if cfg!(target_os = "macos") {
        "cmd-up"
    } else {
        "ctrl-home"
    };
    assert_eq!(after(to_start), 0.);
}

#[gpui::test]
fn a_disabled_field_does_nothing_for_a_key(cx: &mut TestAppContext) {
    let (field, cx) = page(400., |field| field.with_text("ab"), cx);
    let submitted = std::rc::Rc::new(Cell::new(0));
    let count = submitted.clone();
    let _subscription = cx.update(|_, cx| {
        cx.subscribe(&field, move |_, event, _| {
            count.set(count.get() + usize::from(*event == FieldEvent::Submit));
        })
    });
    cx.simulate_input("c");
    cx.simulate_keystrokes("enter");
    assert_eq!(submitted.get(), 1);
    // As an app does while it sends what was submitted.
    field.update(cx, |field, cx| field.set_disabled(true, cx));
    cx.simulate_keystrokes("enter backspace");
    let undo = if cfg!(target_os = "macos") {
        "cmd-z"
    } else {
        "ctrl-z"
    };
    cx.simulate_keystrokes(undo);
    assert_eq!((shown(&field, cx).as_str(), submitted.get()), ("abc|", 1));
    field.update(cx, |field, cx| field.set_disabled(false, cx));
    cx.simulate_keystrokes(undo);
    assert_eq!(shown(&field, cx), "ab|");
}

#[gpui::test]
fn a_word_that_is_composed_and_does_not_fit_keeps_the_caret(cx: &mut TestAppContext) {
    let (field, cx) = page(400., |field| field.max_length(5).with_text("abcd"), cx);
    let compose = |text: &str, cx: &mut VisualTestContext| {
        let caret = text.len()..text.len();
        cx.update(|window, cx| {
            field.update(cx, |field, cx| {
                field.replace_and_mark_text_in_range(None, text, Some(caret), window, cx)
            })
        });
    };
    cx.simulate_keystrokes("home");
    compose("nih", cx);
    assert_eq!(shown(&field, cx), "n|abcd");
    // Given up, it was never there.
    compose("", cx);
    assert_eq!(shown(&field, cx), "|abcd");
    assert!(field.read_with(cx, |field, _| field.undo.is_empty()));
}

#[gpui::test]
fn line_breaks_from_the_app_stay_on_the_one_line(cx: &mut TestAppContext) {
    let (field, cx) = page(400., |field| field.with_text("one\ntwo"), cx);
    let rows = |cx: &mut VisualTestContext| field.read_with(cx, |field, _| rows(field).len());
    assert_eq!(rows(cx), 1);
    field.update(cx, |field, cx| field.set_text("a\r\nb\nc", cx));
    cx.run_until_parked();
    assert_eq!(rows(cx), 1);
}

#[test]
fn the_caret_goes_to_the_left_through_text_that_does() {
    let text = beui_enhance::headless_text();
    let mut cx = TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, text);
    let word = "\u{5e9}\u{5dc}\u{5d5}\u{5dd}";
    let (field, cx) = page(400., |field| field, &mut cx);
    let caret = |cx: &mut VisualTestContext| {
        cx.run_until_parked();
        field.read_with(cx, |field, _| {
            let layout = field.layout.as_ref().unwrap();
            (field.head, layout.x(0, field.head))
        })
    };
    cx.simulate_input(word);
    let (end, left) = caret(cx);
    assert_eq!((end, left), (word.len(), 0.));
    cx.simulate_keystrokes("right");
    let (next, x) = caret(cx);
    assert!(next == word.len() - 2 && x > 0., "{next} at {x}");
    cx.simulate_keystrokes("left");
    assert_eq!(caret(cx), (end, left));
    cx.simulate_keystrokes("right");
    cx.simulate_keystrokes("home");
    let (start, right) = caret(cx);
    assert!(start == 0 && right > x, "{start} at {right}");
    for (at, expected) in [(1., word.len()), (right - 1., 0), (x + 1., next)] {
        cx.simulate_click(point(px(at), px(10.)), Modifiers::default());
        assert_eq!(caret(cx).0, expected, "a press at {at}");
    }
    field.update(cx, |field, cx| field.select_all(cx));
    cx.run_until_parked();
    let marked = field.read_with(cx, |field, _| {
        let layout = field.layout.as_ref().unwrap();
        layout.lines.extents(&layout.rows[0], field.selection())
    });
    assert_eq!(marked, [(0., right)]);
}

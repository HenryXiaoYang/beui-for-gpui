use super::*;
use gpui::{Context, KeyUpEvent, Keystroke, Modifiers, Render, TestAppContext, VisualTestContext};
use std::{
    cell::{Cell, RefCell},
    time::Duration,
};

fn rows(expanded: &[&'static str]) -> Vec<Row> {
    let expanded = expanded.iter().map(|id| (*id).into()).collect();
    let tree = FileTree::new("tree")
        .child(
            FileTreeFolder::new("app", "app")
                .child(FileTreeFolder::new("lib", "lib").child(FileTreeFile::new("a", "a.rs")))
                .child(FileTreeFile::new("b", "b.rs")),
        )
        .child(FileTreeFolder::new("locked", "locked").disabled(true))
        .child(FileTreeFolder::new("empty", "empty"));
    let mut rows = Vec::new();
    flatten(tree.nodes, &expanded, 0, None, &mut rows, &mut Vec::new());
    rows
}

fn outline(rows: &[Row]) -> String {
    let row = |row: &Row| {
        let (at, of) = (row.position, row.siblings);
        format!("{}{} {at}/{of}", "-".repeat(row.depth), row.value)
    };
    rows.iter().map(row).collect::<Vec<_>>().join(", ")
}

#[test]
fn only_open_folders_show_what_is_in_them() {
    assert_eq!(
        outline(&rows(&["lib", "b"])),
        "app 1/3, locked 2/3, empty 3/3"
    );
    assert_eq!(
        outline(&rows(&["app", "lib"])),
        "app 1/3, -lib 1/2, --a 1/1, -b 2/2, locked 2/3, empty 3/3"
    );
}

#[test]
fn arrow_keys() {
    let rows = rows(&["app", "lib", "empty"]);
    // app, lib, a, b, locked, empty
    for (at, key, expected) in [
        (0, "up", None),
        (0, "down", Some(Step::Focus(1))),
        (5, "down", None),
        (3, "home", Some(Step::Focus(0))),
        (3, "end", Some(Step::Focus(5))),
        (0, "right", Some(Step::Focus(1))),
        (2, "right", None),
        (2, "left", Some(Step::Focus(1))),
        (1, "left", Some(Step::Toggle)),
        (4, "right", None),
        (4, "left", None),
        (5, "right", None),
        (5, "left", Some(Step::Toggle)),
    ] {
        assert_eq!(step(&rows, at, key), expected, "{key} at {at}");
    }
}

#[test]
fn toggling() {
    let open = ["a".into(), "b".into()];
    assert_eq!(toggled(&open, &"a".into()), ["b"]);
    assert_eq!(toggled(&open, &"c".into()), ["a", "b", "c"]);
}

struct Stage(Box<dyn Fn() -> FileTree>);

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tree = (self.0)();
        crate::interaction::browser_focus(div().size_full().child(tree), window, cx)
    }
}

thread_local! {
    static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static FILES: Cell<usize> = const { Cell::new(0) };
}

fn log(line: impl ToString) {
    LOG.with_borrow_mut(|log| log.push(line.to_string()));
}

fn lines() -> String {
    LOG.take().join(" ")
}

fn stage(
    cx: &mut TestAppContext,
    build: impl Fn() -> FileTree + 'static,
) -> &mut VisualTestContext {
    cx.update(crate::init);
    let (_, cx) = cx.add_window_view(move |_, _| Stage(Box::new(build)));
    cx.simulate_resize(size(px(300.), px(360.)));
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

fn click(cx: &mut VisualTestContext, row: usize) {
    let at = point(px(100.), px((row as f32 + 0.5) * ROW));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    frames(cx, 1);
    cx.simulate_click(at, Modifiers::default());
    frames(cx, 1);
}

fn key(cx: &mut VisualTestContext, key: &'static str) {
    cx.simulate_keystrokes(key);
    let keystroke = Keystroke::parse(key).expect("a key");
    cx.simulate_event(KeyUpEvent { keystroke });
    frames(cx, 1);
}

fn drawn(cx: &mut VisualTestContext) -> usize {
    cx.simulate_accessibility_activation();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    let tree = cx.update(|window, _| window.debug_a11y_tree_json());
    tree.unwrap().matches("\"TreeItem\"").count()
}

/// A folder with [`FILES`] files between two others, in a tree ten rows high.
fn project() -> FileTree {
    let file = |n| FileTreeFile::new(format!("f{n}"), format!("{n}.rs"));
    let files = move || (0..FILES.get()).map(file).collect();
    FileTree::new("project")
        .h_full()
        .child(FileTreeFolder::new("src", "src").children_with(files))
        .child(FileTreeFile::new("readme", "README.md"))
        .on_change(|value, _, _| log(value))
        .on_expanded_change(|open, _, _| log(format!("{open:?}")))
}

#[gpui::test]
fn a_long_tree_draws_what_is_in_view(cx: &mut TestAppContext) {
    FILES.set(5_000);
    let cx = stage(cx, project);
    assert_eq!(drawn(cx), 2);
    click(cx, 0);
    assert_eq!(lines(), r#"src ["src"]"#);
    frames(cx, 60);
    let count = drawn(cx);
    assert!((10..40).contains(&count), "{count}");
    // The keyboard reaches the rest, and scrolls to it.
    key(cx, "end");
    key(cx, "up");
    key(cx, "enter");
    assert_eq!(lines(), "f4999");
    click(cx, 9);
    assert_eq!(lines(), "readme");
    // To the folder that a file is in.
    key(cx, "up");
    key(cx, "left");
    key(cx, "left");
    assert_eq!(lines(), "[]");
    frames(cx, 60);
    click(cx, 1);
    assert_eq!(lines(), "readme");
}

#[gpui::test]
fn files_may_come_and_go(cx: &mut TestAppContext) {
    FILES.set(3);
    let cx = stage(cx, || project().default_expanded(["src"]));
    click(cx, 3);
    assert_eq!(lines(), "f2");
    for files in [0, 500, 2, 1_000, 3] {
        FILES.set(files);
        cx.update(|window, _| window.refresh());
        frames(cx, 3);
        assert!(drawn(cx) >= 2);
    }
    frames(cx, 60);
    click(cx, 3);
    assert_eq!(lines(), "f2");
}

#[test]
fn the_highlight_returns_to_the_focused_row() {
    let mut highlight = Highlight::default();
    highlight.focus(Some("a".into()));
    highlight.enter("b".into());
    highlight.leave();
    assert_eq!((highlight.on, highlight.row.as_deref()), (true, Some("a")));
    highlight.focus(None);
    assert!(!highlight.on);
}

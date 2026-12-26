use super::*;
use gpui::{
    Context, Global, KeyUpEvent, Keystroke, Modifiers, MouseButton, Point, Render, ScrollDelta,
    ScrollEvent, TestAppContext, VisualTestContext, relative,
};
use std::time::Duration;

type Row = (usize, &'static str);
type Build = Box<dyn Fn(&mut App) -> Table<Row>>;

struct Stage(Build);

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let table = (self.0)(cx);
        crate::interaction::browser_focus(div().size_full().child(table), window, cx)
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
    build: impl Fn(&mut App) -> Table<Row> + 'static,
) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Log::default());
    });
    let (_, cx) = cx.add_window_view(move |_, _| Stage(Box::new(build)));
    cx.simulate_resize(size(px(602.), px(600.)));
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

fn at(x: f32, y: f32) -> Point<Pixels> {
    // Inside the border.
    point(px(x + 1.), px(y + 1.))
}

fn drag(cx: &mut VisualTestContext, from: (f32, f32), to: (f32, f32)) {
    let none = Modifiers::default();
    cx.simulate_mouse_move(at(from.0, from.1), None, none);
    frames(cx, 1);
    cx.simulate_mouse_down(at(from.0, from.1), MouseButton::Left, none);
    frames(cx, 1);
    if from != to {
        cx.simulate_mouse_move(at(to.0, to.1), MouseButton::Left, none);
        frames(cx, 1);
    }
    cx.simulate_mouse_up(at(to.0, to.1), MouseButton::Left, none);
    frames(cx, 1);
}

fn click(cx: &mut VisualTestContext, x: f32, y: f32) {
    drag(cx, (x, y), (x, y));
}

fn key(cx: &mut VisualTestContext, key: &'static str, count: usize) {
    for _ in 0..count {
        cx.simulate_keystrokes(key);
        let keystroke = Keystroke::parse(key).expect("a key");
        cx.simulate_event(KeyUpEvent { keystroke });
        frames(cx, 1);
    }
}

fn scroll(cx: &mut VisualTestContext, by: f32) {
    cx.simulate_event(ScrollEvent {
        position: at(300., 200.),
        delta: ScrollDelta::Pixels(point(px(0.), px(-by))),
        ..Default::default()
    });
    frames(cx, 1);
}

/// Rows of 50px, and columns at 48, 248 and 448.
fn table(rows: impl Into<Rc<[Row]>>) -> Table<Row> {
    Table::new("table", rows.into())
        .column(
            TableColumn::new("name", "Name")
                .width(px(200.))
                .text(|row: &Row| row.1)
                .sortable(true),
        )
        .column(
            TableColumn::new("size", "Size")
                .width(px(200.))
                .text(|row: &Row| row.0.to_string())
                .sort_by(|row| row.0)
                .sortable(true),
        )
        .row_id(|row, _| row.0.to_string())
        .selectable(true)
        .row_height(px(50.))
        .height(px(300.))
        .on_selection_change(|ids, _, cx| log(cx, format!("{ids:?}")))
        .on_sort_change(|sort, _, cx| {
            let sort = sort.as_ref();
            log(
                cx,
                sort.map_or("none".into(), |s| format!("{}:{:?}", s.key, s.direction)),
            )
        })
}

const ROWS: [Row; 3] = [(10, "b"), (9, "c"), (100, "a")];

#[gpui::test]
fn sorts_and_selects_by_itself(cx: &mut TestAppContext) {
    let cx = stage(cx, |_| table(ROWS));
    click(cx, 24., 75.);
    assert_eq!(lines(cx), r#"["10"]"#);
    // By number, so 9 comes first. The selection stays with its row.
    click(cx, 300., 25.);
    click(cx, 24., 75.);
    assert_eq!(lines(cx), r#"size:Ascending ["10", "9"]"#);
    click(cx, 24., 125.);
    assert_eq!(lines(cx), r#"["9"]"#);
    click(cx, 24., 25.);
    assert_eq!(lines(cx), r#"["9", "10", "100"]"#);
    click(cx, 24., 25.);
    assert_eq!(lines(cx), "[]");
    click(cx, 300., 25.);
    click(cx, 300., 25.);
    click(cx, 100., 25.);
    assert_eq!(lines(cx), "size:Descending none name:Ascending");
}

#[gpui::test]
fn only_changes_with_the_caller_when_controlled(cx: &mut TestAppContext) {
    let cx = stage(cx, |_| {
        table(ROWS)
            .sort(Some(TableSort::ascending("name")))
            .selection(["100".into()])
    });
    click(cx, 24., 75.);
    click(cx, 24., 75.);
    assert_eq!(lines(cx), "[] []");
    click(cx, 100., 25.);
    click(cx, 100., 25.);
    assert_eq!(lines(cx), "name:Descending name:Descending");
}

#[gpui::test]
fn moves_and_resizes_columns(cx: &mut TestAppContext) {
    let cx = stage(cx, |_| {
        table(ROWS)
            .reorderable(true)
            .resizable(true)
            .on_column_order_change(|keys, _, cx| log(cx, format!("{keys:?}")))
            .on_column_resize(|key, width, _, cx| log(cx, format!("{key}:{width}")))
    });
    // A press on the grip alone does nothing.
    click(cx, 60., 25.);
    assert_eq!(lines(cx), "");
    drag(cx, (60., 25.), (400., 25.));
    assert_eq!(lines(cx), r#"["size", "name"]"#);
    // Size is first now.
    drag(cx, (246., 25.), (346., 25.));
    drag(cx, (346., 25.), (0., 25.));
    assert_eq!(lines(cx), "size:300px size:64px");
    // The checkbox for all rows, then the first grip.
    key(cx, "tab", 2);
    key(cx, "right", 1);
    assert_eq!(lines(cx), r#"["name", "size"]"#);
}

#[gpui::test]
fn tab_brings_rows_into_view(cx: &mut TestAppContext) {
    let rows: Rc<[Row]> = (0..10_000).map(|n| (n, "row")).collect();
    let cx = stage(cx, move |_| table(rows.clone()));
    // The header comes first: a checkbox and two titles. Then there are nine rows, of which five
    // were in view.
    key(cx, "tab", 2);
    key(cx, "enter", 1);
    key(cx, "tab", 10);
    key(cx, "space", 1);
    assert_eq!(lines(cx), r#"name:Ascending ["8"]"#);
    // It is the last one in view, so its checkbox is at the bottom.
    click(cx, 24., 275.);
    assert_eq!(lines(cx), "[]");
}

#[gpui::test]
fn scrolls_through_many_rows(cx: &mut TestAppContext) {
    let rows: Rc<[Row]> = (0..10_000).map(|n| (n, "row")).collect();
    let cx = stage(cx, move |_| {
        table(rows.clone()).on_end_reached(|_, cx| log(cx, "end"))
    });
    scroll(cx, 5_000.);
    click(cx, 24., 75.);
    assert_eq!(lines(cx), r#"["100"]"#);
    scroll(cx, 1e9);
    scroll(cx, -10.);
    scroll(cx, 10.);
    // The data fits what is there now, and the last row is whole.
    click(cx, 24., 275.);
    assert_eq!(lines(cx), r#"end ["100", "9999"]"#);
}

#[gpui::test]
fn survives_odd_data(cx: &mut TestAppContext) {
    let long: &'static str = "long ".repeat(500).leak();
    for rows in [vec![], vec![(1, ""), (1, long)]] {
        for loading in [false, true] {
            let rows: Rc<[Row]> = rows.clone().into();
            let shown = rows.clone();
            let cx = stage(cx, move |_| table(shown.clone()).loading(loading));
            click(cx, 24., 25.);
            click(cx, 100., 25.);
            scroll(cx, 500.);
            scroll(cx, -500.);
            let empty = stage(cx, move |_| {
                Table::new("bare", rows.clone()).loading(loading)
            });
            scroll(empty, 500.);
        }
    }
}

type Shared = Rc<std::cell::RefCell<Rc<[Row]>>>;

/// A stage whose rows can be changed.
fn live(
    cx: &mut TestAppContext,
    rows: Vec<Row>,
    build: impl Fn(Table<Row>) -> Table<Row> + 'static,
) -> (Shared, &mut VisualTestContext) {
    let data: Shared = Rc::new(std::cell::RefCell::new(rows.into()));
    let shown = data.clone();
    let cx = stage(cx, move |_| build(table(shown.borrow().clone())));
    (data, cx)
}

fn change(cx: &mut VisualTestContext, data: &Shared, rows: Vec<Row>) {
    *data.borrow_mut() = rows.into();
    cx.update(|window, _| window.refresh());
    frames(cx, 1);
}

#[gpui::test]
fn typing_goes_on_while_rows_come_and_go(cx: &mut TestAppContext) {
    let rows = |from: usize| -> Vec<Row> { (from..1_000).map(|n| (n, "row")).collect() };
    let (data, cx) = live(cx, rows(500), |table| {
        table
            .column(
                TableColumn::new("note", "Note")
                    .text(|_: &Row| "")
                    .editable(true),
            )
            .on_cell_edit(|row, _, value, _, cx| log(cx, format!("{row}:{value}")))
    });
    click(cx, 550., 75.);
    cx.simulate_input("a");
    assert_eq!(lines(cx), "500:a");
    // 500 rows arrive above it, which takes it far out of view.
    change(cx, &data, rows(0));
    cx.simulate_input("b");
    frames(cx, 1);
    assert_eq!(lines(cx), "500:b");
    // Typing has brought it back, to the bottom.
    click(cx, 24., 275.);
    assert_eq!(lines(cx), r#"["500"]"#);
    // It goes away with what is typed in.
    click(cx, 550., 275.);
    change(cx, &data, rows(700));
    cx.simulate_input("c");
    frames(cx, 1);
    assert_eq!(lines(cx), "");
}

#[gpui::test]
fn what_the_user_holds_may_go_away(cx: &mut TestAppContext) {
    let none = Modifiers::default();
    let (data, cx) = live(cx, ROWS.to_vec(), |table| {
        table
            .reorderable(true)
            .on_column_order_change(|keys, _, cx| log(cx, format!("{keys:?}")))
            .on_delete_row(|row, index, _, cx| log(cx, format!("delete:{row}@{index}")))
    });
    // The menu of the second row, which moves up while it is open.
    cx.simulate_mouse_move(at(300., 125.), None, none);
    frames(cx, 1);
    click(cx, 1., 125.);
    change(cx, &data, ROWS[1..].to_vec());
    click(cx, 40., 164.);
    assert_eq!(lines(cx), "delete:9@0");
    // A row that goes takes its menu along, and the others still have theirs.
    cx.simulate_mouse_move(at(300., 75.), None, none);
    frames(cx, 1);
    click(cx, 1., 75.);
    change(cx, &data, ROWS.to_vec());
    change(cx, &data, vec![ROWS[0], ROWS[2]]);
    cx.simulate_mouse_move(at(300., 75.), None, none);
    frames(cx, 1);
    click(cx, 1., 75.);
    click(cx, 40., 114.);
    assert_eq!(lines(cx), "delete:10@0");
}

#[gpui::test]
fn a_column_may_go_while_it_is_dragged(cx: &mut TestAppContext) {
    let gone = Rc::new(std::cell::Cell::new(false));
    let (now, none) = (gone.clone(), Modifiers::default());
    let cx = stage(cx, move |_| {
        let mut table = table(ROWS)
            .reorderable(true)
            .default_sort(TableSort::ascending("name"))
            .on_column_order_change(|keys, _, cx| log(cx, format!("{keys:?}")));
        if now.get() {
            table.columns.remove(0);
        }
        table
    });
    cx.simulate_mouse_move(at(60., 25.), None, none);
    frames(cx, 1);
    cx.simulate_mouse_down(at(60., 25.), MouseButton::Left, none);
    cx.simulate_mouse_move(at(400., 25.), MouseButton::Left, none);
    frames(cx, 1);
    gone.set(true);
    cx.update(|window, _| window.refresh());
    frames(cx, 1);
    cx.simulate_mouse_up(at(400., 25.), MouseButton::Left, none);
    frames(cx, 1);
    // Without its column the sort doesn't count either.
    click(cx, 24., 75.);
    assert_eq!(lines(cx), r#"["10"]"#);
}

#[gpui::test]
fn fills_its_parent(cx: &mut TestAppContext) {
    let rows: Rc<[Row]> = (0..100).map(|n| (n, "row")).collect();
    for radius in [0., 16.] {
        let rows = rows.clone();
        let cx = stage(cx, move |_| {
            let table = table(rows.clone()).height(relative(1.)).h_full();
            table.rounded(px(radius))
        });
        scroll(cx, 1e9);
        click(cx, 24., 575.);
        assert_eq!(lines(cx), r#"["99"]"#);
    }
}

#[gpui::test]
fn a_screen_reader_reads_the_cells(cx: &mut TestAppContext) {
    let drawn = || TableColumn::new("mark", "Mark").text(|row: &Row| row.1);
    let page = move |_: &mut App| {
        table(ROWS)
            .column(drawn().cell(|_, _, _| div()))
            .loading(true)
    };
    let cx = stage(cx, page);
    let tree = crate::aria::testing::tree(cx);
    let row = r#"
      Cell
        Label ="b"
      Cell
        Label ="10"
      Cell "b"
"#;
    for part in ["Table busy\n", row] {
        assert!(tree.contains(part), "{part} is missing in {tree}");
    }
}

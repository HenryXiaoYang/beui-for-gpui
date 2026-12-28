use super::*;
use crate::testing::{frames, keys, move_to};
use gpui::{Context, Global, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext};

type Draw = fn(&mut App) -> DropdownMenu;

struct Stage(Draw);

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let menu = (self.0)(cx).on_open_change(|open, _, cx| {
            log(cx, if open { "open" } else { "close" });
            cx.global_mut::<Log>().open = open;
        });
        let page = div().size_full().items_start().flex().child(menu);
        crate::interaction::browser_focus(page, window, cx)
    }
}

#[derive(Default)]
struct Log {
    lines: Vec<String>,
    open: bool,
    checked: bool,
    trigger: Option<FocusHandle>,
}

impl Global for Log {}

fn log(cx: &mut App, line: &str) {
    cx.global_mut::<Log>().lines.push(line.into());
    cx.refresh_windows();
}

fn stage(draw: Draw, cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Log::default());
    });
    let (_, cx) = cx.add_window_view(move |_, _| Stage(draw));
    cx.simulate_resize(size(px(640.), px(480.)));
    frames(cx, 1);
    cx
}

fn click(cx: &mut VisualTestContext, x: f32, y: f32) {
    let at = point(px(x), px(y));
    move_to(cx, x, y);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    frames(cx, 1);
}

/// What happened since the last call.
fn lines(cx: &mut VisualTestContext) -> String {
    cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Log>().lines).join(" "))
}

fn trigger_focused(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| {
        let trigger = cx.global::<Log>().trigger.clone();
        trigger.is_some_and(|trigger| trigger.is_focused(window))
    })
}

fn item(id: &'static str) -> MenuItem {
    MenuItem::new(id)
        .label(id)
        .on_select(move |_, cx| log(cx, id))
}

fn menu() -> DropdownMenu {
    DropdownMenu::new("menu")
        .w(px(200.))
        .trigger(|trigger, _, cx| {
            cx.global_mut::<Log>().trigger = Some(trigger.focus_handle.clone());
            trigger.attach(div().id("button").w(px(100.)).h(px(40.)))
        })
}

/// The panel's corner is at 8, 46 and its rows are 32px high from 55 on.
fn rows(cx: &mut App) -> DropdownMenu {
    let checked = cx.global::<Log>().checked;
    menu()
        .entry(item("apple"))
        .entry(item("banana").disabled(true))
        .entry(
            MenuSub::new("cherry")
                .label("cherry")
                .entry(item("red"))
                .entry(item("black")),
        )
        .entry(item("date"))
        .entry(
            MenuCheckboxItem::new("check", checked)
                .label("elder")
                .on_change(|checked, _, cx| {
                    cx.global_mut::<Log>().checked = checked;
                    log(cx, if checked { "on" } else { "off" });
                }),
        )
}

#[gpui::test]
fn the_keyboard_opens_moves_and_chooses(cx: &mut TestAppContext) {
    let cx = stage(rows, cx);
    keys(cx, "tab");
    assert!(trigger_focused(cx));
    keys(cx, "enter");
    assert_eq!(lines(cx), "open");
    // Over the disabled row and the submenu's.
    keys(cx, "down down space");
    assert_eq!(lines(cx), "date close");
    assert!(trigger_focused(cx));
    keys(cx, "up enter enter escape");
    assert_eq!(lines(cx), "open on off close");
    assert!(trigger_focused(cx));
    keys(cx, "down d enter");
    assert_eq!(lines(cx), "open date close");
    keys(cx, "space tab");
    assert_eq!(lines(cx), "open close");
}

#[gpui::test]
fn the_keyboard_uses_submenus(cx: &mut TestAppContext) {
    let cx = stage(rows, cx);
    keys(cx, "tab down c right down enter");
    assert_eq!(lines(cx), "open black close");
    // Left only closes the submenu, whose row is still the active one.
    keys(cx, "down c enter left down enter");
    assert_eq!(lines(cx), "open date close");
    keys(cx, "down c right escape");
    assert_eq!(lines(cx), "open close");
    assert!(trigger_focused(cx));
}

#[gpui::test]
fn the_pointer_opens_and_chooses(cx: &mut TestAppContext) {
    let cx = stage(rows, cx);
    click(cx, 50., 20.);
    frames(cx, 20);
    // The disabled row does nothing.
    click(cx, 50., 100.);
    assert_eq!(lines(cx), "open");
    click(cx, 50., 70.);
    assert_eq!(lines(cx), "apple close");
    frames(cx, 20);
    click(cx, 50., 20.);
    click(cx, 50., 20.);
    assert_eq!(lines(cx), "open close");
    click(cx, 50., 20.);
    click(cx, 600., 400.);
    assert_eq!(lines(cx), "open close");
}

#[gpui::test]
fn a_diagonal_path_keeps_the_submenu_open(cx: &mut TestAppContext) {
    let cx = stage(rows, cx);
    click(cx, 50., 20.);
    move_to(cx, 150., 135.);
    frames(cx, 10);
    // Across the row below, then into the submenu at 214, 110.
    move_to(cx, 190., 152.);
    move_to(cx, 230., 160.);
    click(cx, 260., 168.);
    assert_eq!(lines(cx), "open black close");

    frames(cx, 20);
    click(cx, 50., 20.);
    move_to(cx, 150., 135.);
    frames(cx, 10);
    // The corridor only counts for a while. Then the submenu closes and its place is outside.
    move_to(cx, 100., 165.);
    frames(cx, 20);
    move_to(cx, 100., 166.);
    frames(cx, 20);
    click(cx, 260., 168.);
    assert_eq!(lines(cx), "open close");
}

#[gpui::test]
fn crossing_a_submenu_row_does_not_open_it(cx: &mut TestAppContext) {
    let cx = stage(rows, cx);
    click(cx, 50., 20.);
    move_to(cx, 150., 135.);
    move_to(cx, 100., 165.);
    frames(cx, 20);
    click(cx, 260., 168.);
    assert_eq!(lines(cx), "open close");
}

#[gpui::test]
fn it_survives_being_opened_and_closed_in_a_hurry(cx: &mut TestAppContext) {
    let cx = stage(rows, cx);
    for _ in 0..7 {
        click(cx, 50., 20.);
    }
    assert_eq!(lines(cx), "open close open close open close open");
    click(cx, 50., 70.);
    assert_eq!(lines(cx), "apple close");
    // Reopened by key while it still fades out after the pointer.
    keys(cx, "down down enter");
    assert_eq!(lines(cx), "open");
    keys(cx, "enter");
    assert_eq!(lines(cx), "red close");
}

#[gpui::test]
fn a_controlled_menu_follows_its_owner(cx: &mut TestAppContext) {
    let cx = stage(
        |cx| {
            let open = cx.global::<Log>().open;
            menu().entry(item("apple")).open(open)
        },
        cx,
    );
    cx.update(|_, cx| {
        cx.global_mut::<Log>().open = true;
        cx.refresh_windows();
    });
    frames(cx, 2);
    keys(cx, "enter");
    assert_eq!(lines(cx), "apple close");
    let cx = stage(|_| menu().entry(item("apple")).open(true), cx);
    click(cx, 600., 400.);
    click(cx, 50., 70.);
    assert_eq!(lines(cx), "close apple close");
}

#[gpui::test]
fn an_empty_menu_takes_keys(cx: &mut TestAppContext) {
    let cx = stage(|_| menu(), cx);
    keys(cx, "tab enter down end x enter escape");
    assert_eq!(lines(cx), "open close");
}

#[gpui::test]
fn a_long_menu_scrolls_to_the_active_row(cx: &mut TestAppContext) {
    let cx = stage(
        |_| {
            menu().entries((0..60).map(|i| {
                MenuItem::new(("row", i as usize))
                    .label(format!("Row {i}"))
                    .on_select(move |_, cx| log(cx, &i.to_string()))
            }))
        },
        cx,
    );
    keys(cx, "tab up");
    frames(cx, 2);
    // The last row ends 9px above the panel's end, which is 8px above the window's.
    click(cx, 50., 450.);
    assert_eq!(lines(cx), "open 59 close");
}

#[gpui::test]
fn a_disabled_trigger_does_nothing(cx: &mut TestAppContext) {
    let cx = stage(|_| menu().disabled(true).entry(item("apple")), cx);
    keys(cx, "tab enter down");
    click(cx, 50., 20.);
    assert_eq!(lines(cx), "");
}

#[gpui::test]
fn a_screen_reader_knows_what_an_item_does(cx: &mut TestAppContext) {
    let tree = crate::aria::testing::read(cx, || {
        DropdownMenu::new("file")
            .default_open(true)
            .trigger(|trigger, _, _| trigger.attach(div().id("open")).aria_label("File"))
            .entry(MenuLabel::new("Recent"))
            .entry(
                MenuItem::new("new")
                    .label("New")
                    .shortcut("N")
                    .disabled(true),
            )
            .entry(
                MenuSub::new("share")
                    .label("Share")
                    .entry(MenuItem::new("mail").label("Email")),
            )
    });
    assert!(
        tree.contains(r#"Button "File" opens menu expanded"#),
        "{tree}"
    );
    assert!(tree.contains(r#"Label ="Recent""#), "{tree}");
    assert!(tree.contains(r#"MenuItem "New" N disabled"#), "{tree}");
    assert!(
        tree.contains(r#"MenuItem "Share" opens menu collapsed"#),
        "{tree}"
    );
}

#[gpui::test]
fn the_menu_takes_the_keys_back_from_a_submenu_that_closes(cx: &mut TestAppContext) {
    // Over the disabled row, which is above the submenu's.
    let cx = stage(rows, cx);
    keys(cx, "tab enter");
    move_to(cx, 60., 135.);
    frames(cx, 20);
    move_to(cx, 240., 135.);
    move_to(cx, 60., 103.);
    frames(cx, 20);
    lines(cx);
    keys(cx, "down enter");
    assert_eq!(lines(cx), "apple close");

    // Its row is gone.
    let draw: Draw = |cx| {
        let sub = MenuSub::new("cherry").label("cherry").entry(item("red"));
        let sub = (!cx.global::<Log>().checked).then_some(sub);
        menu().entry(item("apple")).entries(sub)
    };
    let cx = stage(draw, cx);
    keys(cx, "tab enter down right");
    cx.update(|window, cx| {
        cx.global_mut::<Log>().checked = true;
        window.refresh();
    });
    frames(cx, 2);
    lines(cx);
    keys(cx, "down enter");
    assert_eq!(lines(cx), "apple close");
}

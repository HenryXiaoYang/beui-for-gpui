//! Lists and menus inside popovers and dialogs, as apps put them together.

use crate::{
    button::Button, combobox::*, context_menu::ContextMenu, dropdown_menu::*,
    morphing_modal::MorphingModal, popover::Popover, prelude::*, select::*, tooltip::Tooltip,
};
use gpui::{
    Bounds, Context, FocusHandle, Global, KeyUpEvent, Keystroke, Modifiers, MouseButton, Render,
    TestAppContext, VisualTestContext,
};
use std::time::Duration;

type Draw = fn(&mut App) -> AnyElement;

struct Stage(Draw);

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = div().size_full().relative().child((self.0)(cx));
        crate::interaction::browser_focus(page, window, cx)
    }
}

/// What the app keeps, and what the test wants to know of it.
#[derive(Default)]
struct Page {
    dialog: Option<SharedString>,
    lines: Vec<String>,
    /// Handles of triggers by name.
    focus: Vec<(&'static str, FocusHandle)>,
    rows: usize,
    gone: bool,
}

impl Global for Page {}

fn log(cx: &mut App, line: impl Into<String>) {
    cx.global_mut::<Page>().lines.push(line.into());
}

fn change(cx: &mut App, f: impl FnOnce(&mut Page)) {
    f(cx.global_mut::<Page>());
    cx.refresh_windows();
}

fn stage(draw: Draw, view: [f32; 2], cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Page::default());
    });
    let (_, cx) = cx.add_window_view(move |_, _| Stage(draw));
    cx.simulate_resize(size(px(view[0]), px(view[1])));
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

fn press(cx: &mut VisualTestContext, button: MouseButton, [x, y]: [f32; 2]) {
    let at = point(px(x), px(y));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    frames(cx, 1);
    cx.simulate_mouse_down(at, button, Modifiers::default());
    cx.simulate_mouse_up(at, button, Modifiers::default());
    frames(cx, 60);
}

fn click(cx: &mut VisualTestContext, at: [f32; 2]) {
    press(cx, MouseButton::Left, at);
}

fn keys(cx: &mut VisualTestContext, keys: &'static str) {
    for key in keys.split(' ') {
        cx.simulate_keystrokes(key);
        let keystroke = Keystroke::parse(key).expect("a key");
        cx.simulate_event(KeyUpEvent { keystroke });
        frames(cx, 3);
    }
}

fn lines(cx: &mut VisualTestContext) -> String {
    cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Page>().lines).join(" "))
}

/// The trigger that has the focus.
fn focused(cx: &mut VisualTestContext) -> &'static str {
    cx.update(|window, cx| {
        let focus = cx.global::<Page>().focus.iter().rev();
        let mut on = focus.filter(|(_, focus)| focus.is_focused(window));
        on.next().map_or("nothing", |(name, _)| name)
    })
}

fn remember(cx: &mut App, name: &'static str, focus: &FocusHandle) {
    let focus = (name, focus.clone());
    let all = &mut cx.global_mut::<Page>().focus;
    all.retain(|(other, _)| *other != name);
    all.push(focus);
}

fn at(x: f32, y: f32, child: impl IntoElement) -> gpui::Div {
    div().absolute().left(px(x)).top(px(y)).child(child)
}

fn said(name: &'static str) -> impl Fn(bool, &mut Window, &mut App) + 'static {
    move |open, _, cx| {
        log(
            cx,
            format!("{name}:{}", if open { "open" } else { "close" }),
        )
    }
}

fn select() -> Select {
    Select::new("select")
        .w(px(160.))
        .items(["a", "b", "c"].map(SelectItem::new))
        .on_open_change(said("select"))
        .on_change(|value, _, cx| log(cx, value.to_string()))
}

/// A button at 20, 20 that opens a dialog with a popover with a select.
fn nested(cx: &mut App) -> AnyElement {
    let dialog = cx.global::<Page>().dialog.clone();
    let opener = Button::new("opener")
        .on_click(|_, _, cx| change(cx, |page| page.dialog = Some("view".into())))
        .child(text("Open"));
    let modal = MorphingModal::new("dialog", |_, _, _| {
        div()
            .w(px(300.))
            .h(px(300.))
            .child(
                Popover::new("popover")
                    .on_open_change(said("popover"))
                    .trigger(|popover, _, cx| {
                        remember(cx, "popover", &popover.focus_handle);
                        popover.attach(div().id("open").w(px(100.)).h(px(40.)))
                    })
                    .content(|_, _, _| div().w(px(200.)).h(px(120.)).child(select())),
            )
            .into_any_element()
    })
    .placement(crate::morphing_modal::ModalPlacement::Center)
    .view(dialog)
    .on_close(|_, cx| {
        log(cx, "dialog:close");
        change(cx, |page| page.dialog = None);
    });
    div()
        .size_full()
        .child(at(20., 20., opener))
        .child(modal)
        .into_any_element()
}

#[gpui::test]
fn escape_closes_one_layer_at_a_time(cx: &mut TestAppContext) {
    let cx = stage(nested, [800., 600.], cx);
    keys(cx, "tab enter");
    frames(cx, 40);
    assert_eq!(focused(cx), "popover");
    keys(cx, "enter tab enter");
    frames(cx, 40);
    assert_eq!(lines(cx), "popover:open select:open");
    keys(cx, "down escape");
    assert_eq!(lines(cx), "select:close");
    // The select has the focus again.
    keys(cx, "enter down enter");
    assert_eq!(lines(cx), "select:open b select:close");
    keys(cx, "escape");
    frames(cx, 40);
    assert_eq!(
        (lines(cx).as_str(), focused(cx)),
        ("popover:close", "popover")
    );
    keys(cx, "escape");
    frames(cx, 40);
    assert_eq!(lines(cx), "dialog:close");
    keys(cx, "enter");
    frames(cx, 40);
    assert_eq!(focused(cx), "popover", "the opener had the focus");
}

fn bounds(cx: &mut VisualTestContext, name: &'static str) -> Option<Bounds<Pixels>> {
    cx.debug_bounds(name)
}

fn mark(name: &'static str) -> impl IntoElement {
    div()
        .debug_selector(move || name.into())
        .w(px(60.))
        .h(px(20.))
}

#[gpui::test]
fn a_press_outside_closes_what_it_is_outside_of(cx: &mut TestAppContext) {
    let cx = stage(nested, [800., 600.], cx);
    click(cx, [40., 40.]);
    // The dialog's content starts at 250, 150.
    click(cx, [260., 160.]);
    click(cx, [300., 230.]);
    assert_eq!(lines(cx), "popover:open select:open");
    // In the popover.
    click(cx, [390., 230.]);
    assert_eq!(lines(cx), "select:close");
    click(cx, [300., 230.]);
    // In the dialog.
    click(cx, [500., 400.]);
    let closed = lines(cx);
    assert!(
        closed.contains("select:close") && closed.contains("popover:close"),
        "{closed}"
    );
    assert!(!closed.contains("dialog"));
}

/// A dialog that belongs to a popover, as one that asks before it deletes.
fn dialog_in_popover(_: &mut App) -> AnyElement {
    let popover = Popover::new("popover")
        .default_open(true)
        .on_open_change(said("popover"))
        .trigger(|popover, _, _| popover.attach(div().id("open").w(px(100.)).h(px(40.))))
        .content(|_, _, _| {
            let modal = MorphingModal::new("dialog", |_, _, _| {
                let delete = Button::new("delete").on_click(|_, _, cx| log(cx, "delete"));
                let delete = delete.child(text("Delete"));
                div().h(px(200.)).child(delete).into_any_element()
            });
            let modal = modal.placement(crate::morphing_modal::ModalPlacement::Center);
            let modal = modal.view(Some("ask")).on_close(|_, _| {});
            div().w(px(100.)).h(px(100.)).child(modal)
        });
    at(20., 20., popover).into_any_element()
}

#[gpui::test]
fn a_press_in_a_dialog_is_not_outside_of_its_popover(cx: &mut TestAppContext) {
    let cx = stage(dialog_in_popover, [800., 600.], cx);
    frames(cx, 60);
    // The dialog's content starts at 229, 200.
    click(cx, [250., 215.]);
    assert_eq!(lines(cx), "delete");
}

/// A menu whose row opens the dialog.
fn menu_to_dialog(cx: &mut App) -> AnyElement {
    let dialog = cx.global::<Page>().dialog.clone();
    let open = |_: &mut Window, cx: &mut App| change(cx, |page| page.dialog = Some("view".into()));
    let menu = DropdownMenu::new("menu")
        .trigger(|trigger, _, cx| {
            remember(cx, "menu", &trigger.focus_handle);
            trigger.attach(div().id("open").w(px(100.)).h(px(40.)))
        })
        .entry(MenuItem::new("rename").label("Rename").on_select(open));
    let context = ContextMenu::new("context")
        .trigger(|trigger, _, cx| {
            remember(cx, "context", &trigger.focus_handle);
            trigger.attach(div().id("file").w(px(100.)).h(px(40.)))
        })
        .entry(MenuItem::new("rename").label("Rename").on_select(open))
        .entry(MenuItem::new("copy").label("Copy"));
    let select = Select::new("select")
        .w(px(160.))
        .item(SelectItem::new("new").label("New…"))
        .on_change(move |_, window, cx| open(window, cx));
    let modal = MorphingModal::new("dialog", |_, _, _| {
        Button::new("ok").child(text("OK")).into_any_element()
    })
    .view(dialog)
    .on_close(|_, cx| change(cx, |page| page.dialog = None));
    div()
        .size_full()
        .child(at(20., 20., menu))
        .child(at(20., 200., context))
        .child(at(20., 300., select))
        .child(modal)
        .into_any_element()
}

#[gpui::test]
fn a_dialog_opened_by_a_menu_gives_focus_back_to_its_trigger(cx: &mut TestAppContext) {
    let cx = stage(menu_to_dialog, [800., 600.], cx);
    click(cx, [40., 40.]);
    keys(cx, "down enter");
    frames(cx, 40);
    assert_eq!(
        cx.update(|_, cx| cx.global::<Page>().dialog.clone()),
        Some("view".into())
    );
    assert_eq!(focused(cx), "nothing");
    keys(cx, "escape");
    frames(cx, 40);
    assert_eq!(focused(cx), "menu");
}

#[gpui::test]
fn a_dialog_opened_by_a_context_menu_gives_focus_back(cx: &mut TestAppContext) {
    let cx = stage(menu_to_dialog, [800., 600.], cx);
    press(cx, MouseButton::Right, [40., 220.]);
    keys(cx, "enter");
    frames(cx, 40);
    assert_eq!(focused(cx), "nothing");
    keys(cx, "escape");
    frames(cx, 40);
    assert_eq!(focused(cx), "context");
}

#[gpui::test]
fn a_dialog_opened_by_a_select_gives_focus_back(cx: &mut TestAppContext) {
    let cx = stage(menu_to_dialog, [800., 600.], cx);
    for pick in ["enter", "click"] {
        click(cx, [40., 320.]);
        if pick == "click" {
            click(cx, [40., 372.]);
        } else {
            keys(cx, "enter");
        }
        let dialog =
            |cx: &mut VisualTestContext| cx.update(|_, cx| cx.global::<Page>().dialog.is_some());
        assert!(dialog(cx), "{pick}");
        keys(cx, "escape");
        frames(cx, 40);
        assert!(!dialog(cx));
        // The select has the focus, or it would not open.
        keys(cx, "down enter");
        assert!(dialog(cx), "{pick}");
        keys(cx, "escape");
        frames(cx, 40);
    }
}

#[gpui::test]
fn a_context_menu_gives_focus_back_after_a_row(cx: &mut TestAppContext) {
    let cx = stage(menu_to_dialog, [800., 600.], cx);
    press(cx, MouseButton::Right, [40., 220.]);
    keys(cx, "down enter");
    assert_eq!(focused(cx), "context");
}

fn two_menus(cx: &mut App) -> AnyElement {
    let menu = |name: &'static str| {
        DropdownMenu::new(name)
            .on_open_change(said(name))
            .trigger(move |trigger, _, cx| {
                remember(cx, name, &trigger.focus_handle);
                trigger.attach(div().id("open").w(px(100.)).h(px(40.)))
            })
            .entry(
                MenuItem::new("one")
                    .label("One")
                    .on_select(move |_, cx| log(cx, name)),
            )
    };
    let gone = cx.global::<Page>().gone;
    div()
        .size_full()
        .when(!gone, |this| this.child(at(20., 20., menu("left"))))
        .child(at(130., 20., menu("right")))
        .into_any_element()
}

#[gpui::test]
fn one_menu_opens_as_the_other_closes(cx: &mut TestAppContext) {
    let cx = stage(two_menus, [800., 600.], cx);
    click(cx, [40., 40.]);
    click(cx, [400., 40.]);
    assert_eq!(lines(cx), "left:open left:close");
    click(cx, [40., 40.]);
    // Right of the left menu's panel, which is 192 wide.
    click(cx, [225., 30.]);
    assert_eq!(lines(cx), "left:open left:close right:open");
    keys(cx, "down enter");
    assert_eq!(lines(cx), "right right:close");
    assert_eq!(focused(cx), "right");
}

#[gpui::test]
fn a_trigger_that_goes_takes_its_menu_along(cx: &mut TestAppContext) {
    let cx = stage(two_menus, [800., 600.], cx);
    click(cx, [40., 40.]);
    cx.update(|_, cx| change(cx, |page| page.gone = true));
    frames(cx, 3);
    // Nothing of it is left to take the key or the press.
    keys(cx, "escape tab");
    assert_eq!(focused(cx), "right");
    keys(cx, "enter escape");
    assert_eq!(lines(cx), "left:open right:open right:close");
}

fn at_edges(_: &mut App) -> AnyElement {
    let trigger = || div().id("open").w(px(60.)).h(px(24.));
    let corner = |name: &'static str| {
        DropdownMenu::new(name)
            .trigger(move |handle, _, _| handle.attach(trigger()))
            .entry(MenuEntry::element(mark(name)))
            .entries((0..4).map(|n| MenuItem::new(("row", n as usize)).label("Row")))
            .entry(
                MenuSub::new("more")
                    .label("More")
                    .entry(MenuEntry::element(mark("sub")))
                    .entry(
                        MenuItem::new("deep")
                            .label("Deep")
                            .on_select(|_, cx| log(cx, "deep")),
                    ),
            )
    };
    div()
        .size_full()
        .child(corner("top-left").into_any_element())
        .child(
            div()
                .absolute()
                .top_0()
                .right_0()
                .child(corner("top-right")),
        )
        .child(
            div()
                .absolute()
                .bottom_0()
                .left_0()
                .child(corner("bottom-left")),
        )
        .child(
            div()
                .absolute()
                .bottom_0()
                .right_0()
                .child(corner("bottom-right")),
        )
        .into_any_element()
}

#[gpui::test]
fn menus_and_submenus_stay_in_a_small_window(cx: &mut TestAppContext) {
    let cx = stage(at_edges, [300., 260.], cx);
    for (name, at) in [
        ("top-left", [10., 10.]),
        ("top-right", [290., 10.]),
        ("bottom-left", [10., 250.]),
        ("bottom-right", [290., 250.]),
    ] {
        click(cx, at);
        let window = Bounds::new(point(px(8.), px(8.)), size(px(284.), px(244.)));
        let inside = |mark: Option<Bounds<Pixels>>| {
            let mark = mark.expect("drawn");
            window.contains(&mark.origin) && window.contains(&mark.bottom_right())
        };
        assert!(inside(bounds(cx, name)), "{name}");
        keys(cx, "end right");
        frames(cx, 20);
        assert!(inside(bounds(cx, "sub")), "{name}: {:?}", bounds(cx, "sub"));
        keys(cx, "enter");
        assert_eq!(lines(cx), "deep", "{name}");
        frames(cx, 20);
    }
}

/// A select, a combobox and a menu whose choices change, in a box that scrolls.
fn changing(cx: &mut App) -> AnyElement {
    let rows = cx.global::<Page>().rows;
    let names = move || (0..rows).map(|n| SharedString::from(format!("row {n}")));
    let select = Select::new("select")
        .w(px(160.))
        .on_change(|value, _, cx| log(cx, value.to_string()))
        .items(names().map(|name| SelectItem::new(name).child(mark("option"))));
    let menu = DropdownMenu::new("menu")
        .trigger(|trigger, _, _| trigger.attach(div().id("open").w(px(100.)).h(px(40.))))
        .entries(names().map(|name| {
            let said = name.clone();
            MenuItem::new(name.clone())
                .label(name)
                .on_select(move |_, cx| log(cx, said.clone()))
        }));
    let combobox = Combobox::new("combobox")
        .on_change(|value, _, cx| log(cx, value.to_string()))
        .entries(names().map(ComboboxItem::new));
    div()
        .size_full()
        .child(at(20., 20., select))
        .child(at(200., 20., menu))
        .child(at(400., 20., combobox).w(px(300.)))
        .into_any_element()
}

#[gpui::test]
fn choices_change_while_they_show(cx: &mut TestAppContext) {
    for (place, last) in [
        ([40., 40.], "row 1"),
        ([220., 40.], "row 0"),
        ([500., 40.], "row 1"),
    ] {
        let cx = &mut *stage(changing, [800., 600.], cx);
        let rows = |cx: &mut VisualTestContext, rows| {
            cx.update(|_, cx| change(cx, |page| page.rows = rows));
            frames(cx, 3);
        };
        rows(cx, 5);
        click(cx, place);
        keys(cx, "end");
        rows(cx, 2);
        // The one it was on is gone, so it starts over.
        keys(cx, "down enter");
        assert_eq!(lines(cx), last);
        click(cx, place);
        rows(cx, 0);
        keys(cx, "down up end enter");
        assert_eq!(lines(cx), "");
        rows(cx, 3);
        keys(cx, "home enter");
        assert_eq!(lines(cx), "row 0");
    }
}

fn low_window(_: &mut App) -> AnyElement {
    let options = || (0..40).map(|n| SharedString::from(format!("row {n}")));
    let marked = |name: SharedString| {
        ComboboxItem::new(name.clone())
            .content(move |_, _| div().debug_selector(|| name.into()).h(px(20.)))
    };
    div()
        .size_full()
        .child(
            at(
                10.,
                60.,
                Combobox::new("combobox").entries(options().map(marked)),
            )
            .w(px(220.)),
        )
        .into_any_element()
}

#[gpui::test]
fn a_combobox_scrolls_in_a_low_window(cx: &mut TestAppContext) {
    let cx = stage(low_window, [300., 240.], cx);
    click(cx, [60., 80.]);
    keys(cx, "up");
    frames(cx, 60);
    let last = bounds(cx, "row 39").expect("drawn");
    assert!(last.bottom() < px(240.), "{last:?}");
}

/// Lists of 5,000, which open at the last one: a select with high options and a menu.
fn huge(cx: &mut App) -> AnyElement {
    let drawn = || {
        gpui::canvas(
            |_, _, cx| cx.global_mut::<Page>().rows += 1,
            |_, _, _, _| {},
        )
    };
    cx.global_mut::<Page>().rows = 0;
    let options = || (0..5000).map(|n| SharedString::from(format!("row {n}")));
    let named = |name: &SharedString| {
        let name = name.to_string();
        div().debug_selector(move || name).w(px(60.)).h(px(20.))
    };
    let select = Select::new("select")
        .w(px(160.))
        .default_value("row 4000")
        .on_change(|value, _, cx| log(cx, value.to_string()))
        .items(options().enumerate().map(|(nth, name)| {
            let row = named(&name).child(drawn());
            let high = if nth % 2 == 0 { 60. } else { 32. };
            SelectItem::new(name).h(px(high)).child(row)
        }));
    let menu = DropdownMenu::new("menu")
        .trigger(|trigger, _, _| trigger.attach(div().id("open").w(px(100.)).h(px(40.))))
        .entries(options().map(|name| {
            let row = named(&name).child(drawn());
            let item = MenuItem::new(name.clone()).child(row);
            item.on_select(move |_, cx| log(cx, name.to_string()))
        }));
    div()
        .size_full()
        .child(at(20., 20., select))
        .child(at(200., 20., menu))
        .into_any_element()
}

#[gpui::test]
fn a_long_list_builds_what_is_near_view(cx: &mut TestAppContext) {
    let cx = stage(huge, [800., 600.], cx);
    let visible = |cx: &mut VisualTestContext, name| {
        let row = bounds(cx, name).expect("drawn");
        assert!(
            row.top() > px(60.) && row.bottom() < px(592.),
            "{name} {row:?}"
        );
        let drawn = cx.update(|_, cx| cx.global::<Page>().rows);
        assert!(drawn < 120, "{drawn}");
    };
    click(cx, [40., 40.]);
    visible(cx, "row 4000");
    keys(cx, "end");
    visible(cx, "row 4999");
    keys(cx, "up enter");
    assert_eq!(lines(cx), "row 4998");
    click(cx, [220., 40.]);
    visible(cx, "row 0");
    keys(cx, "up");
    visible(cx, "row 4999");
    keys(cx, "up up");
    visible(cx, "row 4997");
    keys(cx, "enter");
    assert_eq!(lines(cx), "row 4997");
}

/// A dialog with a combobox and a button, and a list that scrolls under a menu.
fn searched(cx: &mut App) -> AnyElement {
    let dialog = cx.global::<Page>().dialog.clone();
    let shift = cx.global::<Page>().rows as f32;
    let modal = MorphingModal::new("dialog", |_, _, _| {
        div()
            .w(px(300.))
            .h(px(300.))
            .child(
                Combobox::new("combobox")
                    .on_open_change(said("combobox"))
                    .entries(["a", "b"].map(ComboboxItem::new)),
            )
            .child(
                Button::new("ok")
                    .on_click(|_, _, cx| log(cx, "ok"))
                    .child(text("OK")),
            )
            .into_any_element()
    })
    .placement(crate::morphing_modal::ModalPlacement::Center)
    .view(dialog)
    .on_close(|_, cx| {
        log(cx, "dialog:close");
        change(cx, |page| page.dialog = None);
    });
    let menu = DropdownMenu::new("menu")
        .trigger(|trigger, _, _| trigger.attach(div().id("open").w(px(100.)).h(px(40.))))
        .entry(MenuEntry::element(mark("panel")));
    div()
        .size_full()
        .child(at(20., 200. - shift, menu))
        .child(modal)
        .into_any_element()
}

#[gpui::test]
fn a_combobox_in_a_dialog_closes_before_it(cx: &mut TestAppContext) {
    let cx = stage(searched, [800., 600.], cx);
    cx.update(|_, cx| change(cx, |page| page.dialog = Some("view".into())));
    frames(cx, 60);
    assert_eq!(lines(cx), "combobox:open", "the dialog focuses it");
    keys(cx, "tab enter");
    assert_eq!(lines(cx), "combobox:close ok");
    keys(cx, "tab a escape");
    assert_eq!(lines(cx), "combobox:open combobox:close");
    keys(cx, "escape");
    assert_eq!(lines(cx), "dialog:close");
}

#[gpui::test]
fn a_menu_follows_its_trigger(cx: &mut TestAppContext) {
    let cx = stage(searched, [800., 600.], cx);
    click(cx, [40., 220.]);
    let top = |cx: &mut VisualTestContext| bounds(cx, "panel").map(|panel| panel.top());
    let before = top(cx).expect("drawn");
    let scrolled = |cx: &mut VisualTestContext, by| {
        cx.update(|_, cx| change(cx, |page| page.rows = by));
        frames(cx, 1);
        top(cx).expect("drawn")
    };
    assert_eq!(scrolled(cx, 50), before - px(50.));
    // The trigger is above the window now.
    assert_eq!(scrolled(cx, 400), before - px(400.));
}

/// A popover whose button has a tooltip that sticks out of it.
fn labelled(_: &mut App) -> AnyElement {
    let popover = Popover::new("popover")
        .on_open_change(said("popover"))
        .trigger(|popover, _, _| popover.attach(div().id("open").w(px(100.)).h(px(40.))))
        .content(|_, _, _| {
            Tooltip::new("tip")
                .side(crate::overlay::Side::Right)
                .content(mark("tip"))
                .child(div().id("button").w(px(80.)).h(px(20.)))
        });
    div()
        .size_full()
        .child(at(100., 20., popover))
        .into_any_element()
}

#[gpui::test]
fn a_tooltip_belongs_to_the_popover_it_is_in(cx: &mut TestAppContext) {
    let cx = stage(labelled, [800., 600.], cx);
    click(cx, [120., 40.]);
    cx.simulate_mouse_move(point(px(150.), px(100.)), None, Modifiers::default());
    frames(cx, 40);
    let tip = bounds(cx, "tip").expect("drawn").center();
    cx.simulate_mouse_move(tip, None, Modifiers::default());
    cx.simulate_click(tip, Modifiers::default());
    frames(cx, 2);
    assert_eq!(lines(cx), "popover:open");
    keys(cx, "escape");
    assert_eq!(lines(cx), "", "that was for the tooltip");
    keys(cx, "escape");
    assert_eq!(lines(cx), "popover:close");
}

#[cfg(feature = "image-viewer")]
#[gpui::test]
fn a_press_in_an_image_viewer_is_not_outside_of_its_popover(cx: &mut TestAppContext) {
    use crate::image_viewer::{ImageViewer, LightboxImage};
    let draw: Draw = |_| {
        let popover = Popover::new("popover")
            .default_open(true)
            .on_open_change(said("popover"))
            .trigger(|popover, _, _| popover.attach(div().id("open").size(px(40.))))
            .content(|_, _, _| {
                let images = ["coast", "forest"];
                let images = images.map(|it| LightboxImage::new(it, "it.jpg", it, 160., 120.));
                ImageViewer::new("viewer", images).default_value("coast")
            });
        at(20., 20., popover).into_any_element()
    };
    let cx = stage(draw, [800., 600.], cx);
    frames(cx, 60);
    // The picture in the middle of the viewer.
    click(cx, [400., 300.]);
    assert_eq!(lines(cx), "");
}

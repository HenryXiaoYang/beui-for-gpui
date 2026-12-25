use super::*;
use gpui::{
    Context, Global, KeyUpEvent, Keystroke, Modifiers, MouseButton, Render, TestAppContext,
    VisualTestContext,
};
use std::time::Duration;

type Draw = fn(&mut App) -> ContextMenu;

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

fn frames(cx: &mut VisualTestContext, count: usize) {
    for _ in 0..count {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn move_to(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_mouse_move(point(px(x), px(y)), None, Modifiers::default());
    frames(cx, 1);
}

fn click(cx: &mut VisualTestContext, x: f32, y: f32) {
    let at = point(px(x), px(y));
    move_to(cx, x, y);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    frames(cx, 1);
}

fn right_click(cx: &mut VisualTestContext, x: f32, y: f32) {
    let at = point(px(x), px(y));
    move_to(cx, x, y);
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
    // Without beUI's renderer nothing of an invisible panel is painted, listeners included.
    frames(cx, 3);
}

fn keys(cx: &mut VisualTestContext, keys: &'static str) {
    for key in keys.split(' ') {
        cx.simulate_keystrokes(key);
        let keystroke = Keystroke::parse(key).expect("a key");
        cx.simulate_event(KeyUpEvent { keystroke });
        frames(cx, 1);
    }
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

fn menu() -> ContextMenu {
    ContextMenu::new("menu")
        .w(px(200.))
        .trigger(|trigger, _, cx| {
            cx.global_mut::<Log>().trigger = Some(trigger.focus_handle.clone());
            trigger.attach(div().id("button").w(px(300.)).h(px(200.)))
        })
}

/// Opened at 100, 50, its rows are 32px high from 59 on.
fn rows(_: &mut App) -> ContextMenu {
    menu()
        .entry(item("apple"))
        .entry(item("banana").disabled(true))
        .entry(item("cherry"))
        .entry(MenuSub::new("more").label("more").entry(item("red")))
}

#[gpui::test]
fn a_right_click_opens_it_and_a_click_chooses(cx: &mut TestAppContext) {
    let cx = stage(rows, cx);
    right_click(cx, 100., 50.);
    assert_eq!(lines(cx), "open");
    click(cx, 150., 75.);
    assert_eq!(lines(cx), "apple close");
    frames(cx, 30);
    // Not on the trigger.
    right_click(cx, 500., 400.);
    assert_eq!(lines(cx), "");
    right_click(cx, 100., 50.);
    click(cx, 600., 400.);
    assert_eq!(lines(cx), "open close");
}

#[gpui::test]
fn another_right_click_moves_it(cx: &mut TestAppContext) {
    let cx = stage(rows, cx);
    right_click(cx, 100., 50.);
    frames(cx, 30);
    right_click(cx, 20., 150.);
    assert_eq!(lines(cx), "open close open");
    frames(cx, 30);
    click(cx, 60., 240.);
    assert_eq!(lines(cx), "cherry close");
}

#[gpui::test]
fn the_keyboard_opens_moves_and_chooses(cx: &mut TestAppContext) {
    let cx = stage(rows, cx);
    keys(cx, "tab shift-f10 down enter");
    assert_eq!(lines(cx), "open cherry close");
    assert!(!trigger_focused(cx));
    keys(cx, "tab menu m right enter");
    assert_eq!(lines(cx), "open red close");
    keys(cx, "tab shift-f10 escape");
    assert_eq!(lines(cx), "open close");
    assert!(trigger_focused(cx));
    keys(cx, "shift-f10 tab");
    assert_eq!(lines(cx), "open close");
}

#[gpui::test]
fn scrolling_or_resizing_closes_it(cx: &mut TestAppContext) {
    let cx = stage(rows, cx);
    let scroll = |cx: &mut VisualTestContext, x: f32, y: f32| {
        move_to(cx, x, y);
        cx.simulate_event(ScrollEvent {
            position: point(px(x), px(y)),
            delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-20.))),
            ..Default::default()
        });
        frames(cx, 1);
    };
    right_click(cx, 100., 50.);
    scroll(cx, 150., 75.);
    assert_eq!(lines(cx), "open");
    scroll(cx, 600., 400.);
    assert_eq!(lines(cx), "close");
    right_click(cx, 100., 50.);
    cx.simulate_resize(size(px(600.), px(480.)));
    frames(cx, 2);
    assert_eq!(lines(cx), "open close");
}

#[test]
fn the_menu_stays_in_the_window() {
    let view = size(px(640.), px(480.));
    let menu = size(px(240.), px(254.5));
    let at = |x: f32, y: f32| corner(point(px(x), px(y)), menu, view);
    assert_eq!(at(320., 240.), point(px(320.), px(217.5)));
    assert_eq!(at(0., 0.), point(px(8.), px(8.)));
    assert_eq!(at(639., 10.), point(px(392.), px(10.)));
    // A menu taller than the window shows its top.
    let tall = corner(point(px(5.), px(400.)), size(px(240.), px(900.)), view);
    assert_eq!(tall, point(px(8.), px(8.)));
}

#[test]
fn it_unfolds_from_the_point() {
    let menu = size(px(240.), px(254.5));
    let clip = collapsed(point(px(12.), px(22.5)), menu);
    assert_eq!(clip, [14.5, 220., 224., 4., 10.]);
}

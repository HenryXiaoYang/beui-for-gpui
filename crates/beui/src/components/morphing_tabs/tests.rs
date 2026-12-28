use super::*;
use crate::testing::frames;
use gpui::{Context, Global, Modifiers, Render, TestAppContext, VisualTestContext};
use std::time::Duration;

/// What the caller keeps and hears.
#[derive(Default)]
struct Log {
    tabs: Vec<&'static str>,
    disabled: &'static str,
    picked: Vec<String>,
    orders: Vec<String>,
}

impl Global for Log {}

struct Stage;

impl Render for Stage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let log = cx.global::<Log>();
        let tabs = log.tabs.iter().map(|&id| {
            MorphingTab::new(id, id)
                .disabled(id == log.disabled)
                .content(move |_, _| text(id))
        });
        div().size_full().child(
            MorphingTabs::new("tabs")
                .w(px(736.))
                .tabs(tabs)
                .on_change(|id, _, cx| cx.global_mut::<Log>().picked.push(id.to_string()))
                .on_order_change(|ids, _, cx| {
                    cx.global_mut::<Log>().orders.push(ids.concat());
                })
                .on_close(|id, window, cx| {
                    cx.global_mut::<Log>().tabs.retain(|tab| id != tab);
                    window.refresh();
                }),
        )
    }
}

fn stage<'a>(disabled: &'static str, cx: &'a mut TestAppContext) -> &'a mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Log {
            tabs: vec!["a", "b", "c"],
            disabled,
            ..Log::default()
        });
    });
    let (_, cx) = cx.add_window_view(|_, _| Stage);
    frames(cx, 40);
    cx
}

/// The middle of the tab in a slot.
fn middle(slot: usize) -> f32 {
    16. + slot as f32 * 192. + 88.
}

fn press(cx: &mut VisualTestContext, x: f32) {
    let at = point(px(x), px(50.));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
}

fn carry(cx: &mut VisualTestContext, x: f32) {
    let at = point(px(x), px(50.));
    cx.simulate_mouse_move(at, MouseButton::Left, Modifiers::default());
    frames(cx, 1);
}

fn release(cx: &mut VisualTestContext, x: f32) {
    let at = point(px(x), px(50.));
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    frames(cx, 1);
}

fn click(cx: &mut VisualTestContext, x: f32) {
    press(cx, x);
    release(cx, x);
}

fn heard(cx: &mut VisualTestContext) -> (String, Vec<String>) {
    cx.update(|_, cx| {
        let log = cx.global::<Log>();
        (log.picked.concat(), log.orders.clone())
    })
}

#[gpui::test]
fn a_drag_reorders_and_does_not_pick(cx: &mut TestAppContext) {
    let cx = stage("", cx);
    // Too short to be a drag.
    press(cx, middle(1));
    carry(cx, middle(1) + 4.);
    release(cx, middle(1) + 4.);
    assert_eq!(heard(cx), ("b".into(), vec![]));

    press(cx, middle(0));
    for step in 1..=10 {
        carry(cx, middle(0) + step as f32 * 60.);
    }
    release(cx, middle(0) + 600.);
    assert!(heard(cx).1.is_empty(), "it is still on its way");
    frames(cx, 60);
    assert_eq!(heard(cx), ("b".into(), vec!["bca".into()]));

    // Back where it was is no new order, and the tab can be picked again.
    press(cx, middle(1));
    carry(cx, middle(1) + 150.);
    carry(cx, middle(1) + 10.);
    release(cx, middle(1) + 10.);
    frames(cx, 60);
    click(cx, middle(1));
    assert_eq!(heard(cx), ("bc".into(), vec!["bca".into()]));
}

#[gpui::test]
fn keys_pick_and_move_past_disabled_tabs(cx: &mut TestAppContext) {
    let cx = stage("b", cx);
    click(cx, middle(1));
    press(cx, middle(1));
    carry(cx, middle(1) + 150.);
    release(cx, middle(1) + 150.);
    frames(cx, 60);
    assert_eq!(heard(cx), (String::new(), vec![]));

    click(cx, middle(0));
    for keys in ["right", "right", "left"] {
        cx.simulate_keystrokes(keys);
        frames(cx, 2);
    }
    assert_eq!(heard(cx).0, "acac");
    // The focus stays on the tab that moves, also between frames, and the end is the end.
    cx.simulate_keystrokes("alt-left alt-left alt-left");
    frames(cx, 2);
    assert_eq!(heard(cx).1, ["acb", "cab"]);
    cx.simulate_keystrokes("alt-right");
    frames(cx, 2);
    assert_eq!(heard(cx).1.last().map(String::as_str), Some("acb"));
}

#[gpui::test]
fn closing_the_active_tab_hands_over_once(cx: &mut TestAppContext) {
    let cx = stage("", cx);
    // The close button of the first tab, which is active.
    click(cx, 16. + 176. - 20.);
    frames(cx, 60);
    assert_eq!(heard(cx).0, "b");
    let tabs = cx.update(|_, cx| cx.global::<Log>().tabs.concat());
    assert_eq!(tabs, "bc");
}

#[gpui::test]
fn a_tab_that_goes_while_it_is_held_ends_the_drag(cx: &mut TestAppContext) {
    let cx = stage("", cx);
    press(cx, middle(2));
    carry(cx, middle(1));
    cx.update(|window, cx| {
        cx.global_mut::<Log>().tabs.pop();
        window.refresh();
    });
    frames(cx, 2);
    carry(cx, middle(0));
    release(cx, middle(0));
    frames(cx, 60);
    click(cx, middle(1));
    assert_eq!(heard(cx), ("b".into(), vec![]));
    cx.update(|window, cx| {
        cx.global_mut::<Log>().tabs.clear();
        window.refresh();
    });
    frames(cx, 2);
}

#[gpui::test]
fn a_tab_that_is_disabled_while_it_is_held_ends_the_drag(cx: &mut TestAppContext) {
    let cx = stage("", cx);
    press(cx, middle(0));
    carry(cx, middle(1));
    cx.update(|window, cx| {
        cx.global_mut::<Log>().disabled = "a";
        window.refresh();
    });
    frames(cx, 2);
    release(cx, middle(1));
    frames(cx, 60);
    // Another can be moved.
    press(cx, middle(1));
    carry(cx, middle(2) + 10.);
    release(cx, middle(2) + 10.);
    frames(cx, 60);
    assert_eq!(heard(cx).1, ["acb"]);
}

#[gpui::test]
fn a_disabled_tab_never_takes_over(cx: &mut TestAppContext) {
    let cx = stage("c", cx);
    // Closes the first two.
    click(cx, 16. + 176. - 20.);
    frames(cx, 60);
    click(cx, 16. + 176. - 20.);
    frames(cx, 60);
    assert_eq!(heard(cx).0, "b");
    cx.executor().advance_clock(Duration::from_millis(16));
    let waiting = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(waiting, 0, "at rest");
}

#[gpui::test]
fn a_screen_reader_hears_which_tabs_are_off(cx: &mut TestAppContext) {
    let cx = stage("c", cx);
    let tree = crate::aria::testing::tree(cx);
    let disabled = tree.lines().filter(|line| line.contains("disabled"));
    assert_eq!(disabled.count(), 1, "{tree}");
}

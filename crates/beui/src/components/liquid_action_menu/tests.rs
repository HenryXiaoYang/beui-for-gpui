use super::*;
use gpui::{Context, Modifiers, Render, TestAppContext, VisualTestContext};
use std::time::Duration;

const TRIGGER: Rect = [100., 200., 44., 44.];
const PILL: Rect = [20., 100., 124., 36.];

#[test]
fn a_drop_goes_from_the_middle_of_the_trigger_to_its_pill() {
    let [x, y, w, h] = drop_at(TRIGGER, PILL, 0.);
    assert_eq!([x + w / 2., y + h / 2.], [122., 222.]);
    assert!(w < 44. && h < 44., "it is hidden by the trigger");
    let end = drop_at(TRIGGER, PILL, 1.);
    for (end, pill) in end.iter().zip(PILL) {
        assert!((end - pill).abs() < 0.01, "{end} for {pill}");
    }
}

#[test]
fn it_rises_before_it_spreads() {
    let [x, _, w, _] = drop_at(TRIGGER, PILL, SPREAD);
    assert_eq!(x + w / 2., 122.);
    assert!(rise(SPREAD) > 0.9);
}

#[test]
fn the_farthest_leaves_first_and_the_picked_one_comes_home_last() {
    let slots = |open, picked, side| [0, 1, 2, 3].map(|index| slot(index, 4, side, open, picked));
    use LiquidSide::{Bottom, Top};
    assert_eq!(slots(true, None, Top), [0, 1, 2, 3]);
    assert_eq!(slots(false, None, Top), [3, 2, 1, 0]);
    assert_eq!(slots(true, None, Bottom), [3, 2, 1, 0]);
    assert_eq!(slots(false, Some(2), Top), [2, 1, 3, 0]);
    assert_eq!(slots(false, Some(3), Top), [2, 1, 0, 3]);
}

#[derive(Default)]
struct Log(Vec<usize>);

impl gpui::Global for Log {}

struct Page;

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let actions = (0..3).map(|i| {
            LiquidAction::new(format!("{i}"), "Action")
                .icon(lucide::PLUS)
                .disabled(i == 1)
                .on_select(move |_, cx| cx.global_mut::<Log>().0.push(i))
        });
        div()
            .size_full()
            .flex()
            .items_end()
            .child(LiquidActionMenu::new("menu").items(actions))
    }
}

fn wait(cx: &mut VisualTestContext, frames: usize) {
    for _ in 0..frames {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn keys(cx: &mut VisualTestContext, keys: &'static str) {
    for key in keys.split(' ') {
        match key {
            "tab" => cx.update(|window, cx| window.focus_next(cx)),
            _ => {
                cx.simulate_keystrokes(key);
                let keystroke = gpui::Keystroke::parse(key).unwrap();
                cx.simulate_event(gpui::KeyUpEvent { keystroke });
            }
        }
        wait(cx, 2);
    }
}

fn picked(cx: &mut VisualTestContext) -> Vec<usize> {
    cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Log>().0))
}

#[gpui::test]
fn only_open_and_enabled_actions_can_be_picked(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Log::default());
    });
    let (_, cx) = cx.add_window_view(|_, _| Page);
    wait(cx, 2);
    let height = cx.update(|window, _| window.viewport_size().height);
    // The rows above the trigger, whose pills start at the left edge.
    let row = |i: usize| point(px(40.), height - px(44. + 28. + 46. * (2 - i) as f32));
    let click = |cx: &mut VisualTestContext, at| {
        cx.simulate_click(at, Modifiers::default());
        wait(cx, 1);
    };
    for i in 0..3 {
        click(cx, row(i));
    }
    assert!(picked(cx).is_empty());

    keys(cx, "tab enter");
    click(cx, row(1));
    click(cx, row(2));
    assert_eq!(picked(cx), [2]);
    // It is closing now, and turned around halfway.
    click(cx, row(0));
    assert!(picked(cx).is_empty());
    keys(cx, "enter tab tab enter");
    assert_eq!(picked(cx), [2]);
    keys(cx, "enter escape tab enter");
    assert!(picked(cx).is_empty());

    // With an action focused, a press outside gives focus to the trigger.
    keys(cx, "escape");
    cx.update(|window, cx| window.blur(cx));
    keys(cx, "tab enter tab");
    click(cx, point(px(400.), px(4.)));
    wait(cx, 80);
    keys(cx, "enter tab enter");
    assert_eq!(picked(cx), [0]);
}

/// Closed pills are laid out but not there: neither for assistive technology nor for the pointer.
#[gpui::test]
fn closed_actions_are_not_there(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Log::default());
    });
    let (_, cx) = cx.add_window_view(|_, _| Page);
    cx.simulate_accessibility_activation();
    let tree = |cx: &mut VisualTestContext| {
        cx.update(|window, _| window.refresh());
        wait(cx, 2);
        cx.update(|window, _| window.debug_a11y_tree_json())
            .unwrap()
    };
    let closed = tree(cx);
    assert!(!closed.contains("\"Action\""), "{closed}");
    keys(cx, "tab enter");
    let open = tree(cx);
    assert!(open.contains("\"Action\""), "{open}");
}

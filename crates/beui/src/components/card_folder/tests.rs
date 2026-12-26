use super::*;
use gpui::{Context, Global, Modifiers, Render, TestAppContext, VisualTestContext};
use std::time::Duration;

#[test]
fn numbers_hide_all_but_the_last_four() {
    let show = |number, cvv, visible| {
        let digits = Digits::new(number, cvv, visible);
        [digits.last_four, digits.number, digits.cvv]
    };
    let shown = show("3745-6987 4096 0806", "123", false);
    assert_eq!(shown, ["0806", "•••• •••• •••• 0806", "•••"]);
    let shown = show("3745 698740960", "1234", true);
    assert_eq!(shown, ["0960", "3745 6987 4096 0", "1234"]);
    assert_eq!(show("", "", true), ["••••", "••••", ""]);
    assert_eq!(
        show("12", "1234", false),
        ["••12", "•••• •••• •••• ••12", "••••"]
    );
}

#[derive(Default)]
struct Log {
    disabled: bool,
    open: Option<bool>,
    events: Vec<String>,
}

impl Global for Log {}

struct Stage;

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let log = |cx: &mut App, event: String| cx.global_mut::<Log>().events.push(event);
        let mut folder = CardFolder::new("folder", "Card")
            .card_number("4242")
            .disabled(cx.global::<Log>().disabled)
            .on_open_change(move |open, _, cx| log(cx, format!("open {open}")))
            .on_details_visible_change(move |shown, _, cx| log(cx, format!("details {shown}")))
            .on_click(move |_, cx| log(cx, "click".into()))
            .on_action(move |_, cx| log(cx, "action".into()));
        folder.open = cx.global::<Log>().open;
        crate::interaction::browser_focus(div().size_full().child(folder), window, cx)
    }
}

fn stage(log: Log, cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(log);
    });
    let (_, cx) = cx.add_window_view(|_, _| Stage);
    frames(cx);
    cx
}

fn frames(cx: &mut VisualTestContext) {
    for _ in 0..40 {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn click(at: (f32, f32), cx: &mut VisualTestContext) -> Vec<String> {
    cx.simulate_click(point(px(at.0), px(at.1)), Modifiers::default());
    frames(cx);
    cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Log>().events))
}

const EYE: (f32, f32) = (36., 140.);
const ACTION: (f32, f32) = (354., 22.);

#[gpui::test]
fn each_part_takes_its_own_press(cx: &mut TestAppContext) {
    let cx = stage(Log::default(), cx);
    assert_eq!(click(EYE, cx), ["details true"]);
    assert_eq!(click(ACTION, cx), ["action"]);
    // On what is written on the pocket.
    assert_eq!(click((60., 200.), cx), ["open true", "click"]);
    // The eye went with the pocket.
    assert_eq!(click(EYE, cx), ["open false", "click"]);
}

#[gpui::test]
fn a_disabled_or_controlled_one_stays_as_it_is(cx: &mut TestAppContext) {
    let log = Log {
        open: Some(true),
        ..Log::default()
    };
    let cx = stage(log, cx);
    for _ in 0..2 {
        assert_eq!(click((60., 100.), cx), ["open false", "click"]);
    }
    cx.update(|window, cx| {
        cx.global_mut::<Log>().disabled = true;
        window.refresh();
    });
    for at in [EYE, ACTION, (60., 100.)] {
        assert!(click(at, cx).is_empty());
    }
}

#[gpui::test]
fn what_is_on_the_pocket_is_read_out_while_it_shows(cx: &mut TestAppContext) {
    let cx = stage(Log::default(), cx);
    cx.simulate_accessibility_activation();
    let reads = |words: &str, cx: &mut VisualTestContext| {
        cx.update(|window, _| window.refresh());
        frames(cx);
        let tree = cx.update(|window, _| window.debug_a11y_tree_json());
        tree.unwrap().contains(words)
    };
    assert!(reads("Show card details", cx) && reads("card ending in 4242", cx));
    click((60., 200.), cx);
    assert!(!reads("Show card details", cx) && reads("Close Card", cx));
}

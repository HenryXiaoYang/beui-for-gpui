use super::*;
use gpui::{Global, Modifiers, Render, TestAppContext, VisualTestContext};
use std::time::Duration;

#[derive(Default)]
struct Log {
    count: usize,
    views: bool,
    expanded: Option<bool>,
    events: Vec<&'static str>,
}

impl Global for Log {}

struct Stage;

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let log = cx.global::<Log>();
        let items = (0..log.count).map(|nth| {
            let item = NotificationStackItem::new(nth.to_string(), "Title");
            item.trailing(move |_, _| text(format!("{nth} ago")).id("time"))
        });
        let mut stack = NotificationStack::new("stack", items).on_expanded_change(|open, _, cx| {
            let event = if open { "open" } else { "close" };
            cx.global_mut::<Log>().events.push(event);
        });
        stack.expanded = log.expanded;
        if log.views {
            stack = stack.on_view_all(|_, cx| cx.global_mut::<Log>().events.push("view"));
        }
        let page = div().size_full().pt(px(300.)).child(stack);
        crate::interaction::browser_focus(page, window, cx)
    }
}

fn stage(log: Log, cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(log);
    });
    let (_, cx) = cx.add_window_view(|_, _| Stage);
    // Windows that aren't active have no focus to report.
    cx.update(|window, _| window.activate_window());
    frames(cx);
    cx
}

fn frames(cx: &mut VisualTestContext) {
    for _ in 0..30 {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn events(cx: &mut VisualTestContext) -> Vec<&'static str> {
    frames(cx);
    cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Log>().events))
}

fn point_at(y: f32, cx: &mut VisualTestContext) {
    cx.simulate_mouse_move(point(px(100.), px(y)), None, Modifiers::default());
}

#[gpui::test]
fn the_pointer_opens_it_and_keeps_it_open_on_the_list(cx: &mut TestAppContext) {
    let log = Log {
        count: 5,
        ..Log::default()
    };
    let cx = stage(log, cx);
    // Above the stack there is nothing yet.
    point_at(280., cx);
    assert!(events(cx).is_empty());
    point_at(340., cx);
    assert_eq!(events(cx), ["open"]);
    point_at(280., cx);
    assert!(events(cx).is_empty());
    point_at(100., cx);
    assert_eq!(events(cx), ["close"]);
}

#[gpui::test]
fn a_press_closes_the_list_or_follows_it(cx: &mut TestAppContext) {
    for (views, expected) in [(false, "close"), (true, "view")] {
        let log = Log {
            count: 2,
            views,
            ..Log::default()
        };
        let cx = stage(log, cx);
        point_at(340., cx);
        assert_eq!(events(cx), ["open"]);
        cx.simulate_click(point(px(100.), px(340.)), Modifiers::default());
        assert_eq!(events(cx), [expected]);
    }
}

#[gpui::test]
fn the_keyboard_opens_it_by_focus(cx: &mut TestAppContext) {
    let log = Log {
        count: 2,
        ..Log::default()
    };
    let cx = stage(log, cx);
    cx.simulate_keystrokes("tab");
    assert_eq!(events(cx), ["open"]);
    cx.simulate_keystrokes("escape escape");
    assert_eq!(events(cx), ["close"]);
    cx.simulate_keystrokes("enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    assert_eq!(events(cx), ["open"], "the focus stayed");
    cx.update(|window, cx| window.blur(cx));
    assert_eq!(events(cx), ["close"]);
}

#[gpui::test]
fn a_controlled_or_empty_one_stays_as_it_is(cx: &mut TestAppContext) {
    let log = Log {
        count: 1,
        expanded: Some(false),
        ..Log::default()
    };
    let cx = stage(log, cx);
    point_at(340., cx);
    assert_eq!(events(cx), ["open"]);
    cx.update(|window, cx| {
        cx.global_mut::<Log>().count = 0;
        window.refresh();
    });
    assert!(events(cx).is_empty());
}

#[gpui::test]
fn notifications_come_and_go_while_it_is_open(cx: &mut TestAppContext) {
    let log = Log {
        count: 2,
        ..Log::default()
    };
    let cx = stage(log, cx);
    cx.simulate_accessibility_activation();
    point_at(340., cx);
    assert_eq!(events(cx), ["open"]);
    // GPUI stops here if two things have the same id.
    for count in [3, 1, 200, 0, 2] {
        cx.update(|window, cx| {
            cx.global_mut::<Log>().count = count;
            window.refresh();
        });
        frames(cx);
    }
    // It was away for a moment, and starts anew.
    point_at(10., cx);
    events(cx);
    point_at(340., cx);
    assert_eq!(events(cx), ["open"]);
}

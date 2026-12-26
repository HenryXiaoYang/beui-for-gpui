use super::*;
use gpui::{Context, Keystroke, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext};
use std::{cell::RefCell, time::Duration};

type Reported = Rc<RefCell<Vec<String>>>;

struct Stage {
    count: usize,
    reported: Reported,
}

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let reported = self.reported.clone();
        let data = (0..self.count)
            .map(|i| StatusBarDatum::new(i.to_string(), format!("Day {i}"), "operational"));
        let chart = StatusBar::new("chart", data).on_active_change(move |id, _, _| {
            let id = id.map_or("none", |id| id.as_ref());
            reported.borrow_mut().push(id.to_string());
        });
        let page = div()
            .size_full()
            .child(div().w(px(480.)).pt(px(100.)).child(chart));
        crate::interaction::browser_focus(page, window, cx)
    }
}

fn stage(
    count: usize,
    cx: &mut TestAppContext,
) -> (gpui::Entity<Stage>, Reported, &mut VisualTestContext) {
    cx.update(crate::init);
    let reported = Reported::default();
    let log = reported.clone();
    let (stage, cx) = cx.add_window_view(|_, _| Stage {
        count,
        reported: log,
    });
    cx.simulate_resize(size(px(700.), px(400.)));
    cx.update(|window, _| window.activate_window());
    frames(cx, 3);
    (stage, reported, cx)
}

fn frames(cx: &mut VisualTestContext, count: usize) {
    for _ in 0..count {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn keys(cx: &mut VisualTestContext, keys: &'static str) {
    for key in keys.split(' ') {
        let keystroke = Keystroke::parse(key).unwrap();
        cx.update(|window, cx| window.dispatch_keystroke(keystroke, cx));
        frames(cx, 1);
    }
}

fn take(reported: &Reported) -> Vec<String> {
    std::mem::take(&mut reported.borrow_mut())
}

#[test]
fn unknown_and_repeated_periods() {
    let statuses = [StatusBarStatus::new("up", "Up", gpui::green())];
    let data = vec![
        StatusBarDatum::new("a", "A", "up"),
        StatusBarDatum::new("a", "A again", "up"),
        StatusBarDatum::new("b", "B", "odd"),
    ];
    let rows = rows(data, &statuses, gpui::red());
    let read: Vec<_> = rows
        .iter()
        .map(|(datum, status)| (datum.label.as_ref(), status.label.as_ref(), status.color))
        .collect();
    assert_eq!(
        read,
        [("A", "Up", gpui::green()), ("B", "odd", gpui::red())]
    );
}

#[gpui::test]
fn keys_and_pointer_walk_through_the_periods(cx: &mut TestAppContext) {
    let (stage, reported, cx) = stage(48, cx);
    keys(cx, "tab right right end right home pageup escape left");
    assert_eq!(take(&reported), ["0", "1", "2", "47", "0", "5", "4"]);

    let at = |x: f32| point(px(x), px(120.));
    cx.simulate_mouse_move(at(5.), None, Modifiers::default());
    cx.simulate_mouse_move(at(6.), None, Modifiers::default());
    cx.simulate_mouse_down(at(25.), MouseButton::Left, Modifiers::default());
    frames(cx, 1);
    // Held, it follows the pointer out of the plot.
    let outside = point(px(900.), px(300.));
    cx.simulate_mouse_move(outside, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(outside, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(point(px(200.), px(300.)), None, Modifiers::default());
    frames(cx, 1);
    assert_eq!(take(&reported), ["0", "2", "47"]);

    // The inspected period leaves the data, and then everything does.
    for count in [10, 1, 0, 3, 3000] {
        stage.update(cx, |stage, cx| {
            stage.count = count;
            cx.notify();
        });
        frames(cx, 2);
    }
    assert!(take(&reported).is_empty());
}

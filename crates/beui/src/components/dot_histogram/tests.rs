use super::*;
use gpui::{Context, Keystroke, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext};
use jiff::civil::date;
use std::{cell::RefCell, time::Duration};

struct Stage {
    data: Rc<[DotHistogramPoint]>,
    reported: Rc<RefCell<Vec<Option<DotHistogramRange>>>>,
}

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let reported = self.reported.clone();
        let chart = DotHistogram::new("chart", self.data.clone())
            .bins(10)
            .domain(0., 10.)
            .on_selection_change(move |range, _, _| reported.borrow_mut().push(range.copied()));
        crate::interaction::browser_focus(div().w(px(500.)).child(chart), window, cx)
    }
}

/// A point in the middle of each of `count` columns.
fn points(count: usize) -> Rc<[DotHistogramPoint]> {
    (0..count)
        .map(|i| DotHistogramPoint::new(i as f64 + 0.5, date(2000 + i as i16, 1, 1)))
        .collect()
}

type Reported = Rc<RefCell<Vec<Option<DotHistogramRange>>>>;

fn stage(cx: &mut TestAppContext) -> (gpui::Entity<Stage>, Reported, &mut VisualTestContext) {
    cx.update(crate::init);
    let reported = Reported::default();
    let log = reported.clone();
    let (stage, cx) = cx.add_window_view(|_, _| Stage {
        data: points(10),
        reported: log,
    });
    cx.simulate_resize(size(px(700.), px(600.)));
    frames(cx, 200);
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

fn press(cx: &mut VisualTestContext, x: f32) {
    cx.simulate_mouse_down(at(x), MouseButton::Left, Modifiers::default());
    frames(cx, 1);
}

fn drag_to(cx: &mut VisualTestContext, x: f32) {
    cx.simulate_mouse_move(at(x), MouseButton::Left, Modifiers::default());
    frames(cx, 1);
}

fn release(cx: &mut VisualTestContext, x: f32) {
    cx.simulate_mouse_up(at(x), MouseButton::Left, Modifiers::default());
    frames(cx, 1);
}

/// On the plot's floor. A column is 50px wide.
fn at(x: f32) -> gpui::Point<Pixels> {
    point(px(x), px(320.))
}

fn last(reported: &Reported) -> Option<(f64, f64, usize)> {
    let range = *reported.borrow().last().expect("nothing was reported");
    range.map(|range| (range.low, range.high, range.count))
}

#[gpui::test]
fn the_keyboard_moves_both_ends(cx: &mut TestAppContext) {
    let (_, reported, cx) = stage(cx);
    // Nothing is selected, so the button is disabled and the range's start is the first stop.
    keys(cx, "tab right right");
    assert_eq!(last(&reported), Some((2., 10., 8)));
    // Now the button that shows the timeline and the one that clears come before it.
    keys(cx, "tab left pagedown");
    assert_eq!(last(&reported), Some((2., 8., 6)));
    keys(cx, "home");
    assert_eq!(last(&reported), Some((0., 1., 1)));
    // At the end already.
    let before = reported.borrow().len();
    keys(cx, "home");
    assert_eq!(reported.borrow().len(), before);
    keys(cx, "escape");
    assert_eq!(last(&reported), None);
    // Shift+Tab from the start of the range reaches the button that clears it, and pressing that
    // puts focus on the range's end.
    keys(cx, "left shift-tab shift-tab enter");
    let enter = Keystroke::parse("enter").unwrap();
    cx.update(|window, cx| {
        let up = gpui::KeyUpEvent { keystroke: enter };
        window.dispatch_event(gpui::PlatformInput::KeyUp(up), cx)
    });
    frames(cx, 1);
    assert_eq!(last(&reported), None);
    keys(cx, "left");
    assert_eq!(last(&reported), Some((0., 9., 9)));
}

#[gpui::test]
fn a_drag_selects_then_releases_and_a_click_clears(cx: &mut TestAppContext) {
    let (_, reported, cx) = stage(cx);
    press(cx, 110.);
    drag_to(cx, 260.);
    drag_to(cx, 900.);
    drag_to(cx, 210.);
    release(cx, 210.);
    let reports: Vec<_> = reported
        .borrow()
        .iter()
        .flatten()
        .map(|range| range.count)
        .collect();
    assert_eq!(reports, [1, 4, 8, 3]);
    // Rapid clicks while the dots fly: the first press starts over, and so on.
    for _ in 0..5 {
        press(cx, 420.);
        release(cx, 420.);
    }
    frames(cx, 300);
    assert!(last(&reported).is_some());
}

#[gpui::test]
fn new_data_drops_the_selection_and_a_drag(cx: &mut TestAppContext) {
    let (stage, reported, cx) = stage(cx);
    press(cx, 460.);
    drag_to(cx, 490.);
    for count in [3, 0, 1] {
        stage.update(cx, |stage, cx| {
            stage.data = points(count);
            cx.notify();
        });
        frames(cx, 2);
        drag_to(cx, 20.);
    }
    release(cx, 20.);
    assert_eq!(last(&reported), Some((9., 10., 1)));
    keys(cx, "tab right");
    assert_eq!(last(&reported), Some((1., 10., 0)));
}

#[gpui::test]
fn a_narrow_or_hidden_plot_does_no_harm(cx: &mut TestAppContext) {
    let (_, _, cx) = stage(cx);
    for (width, height) in [(1., 1.), (30., 600.), (700., 600.)] {
        cx.simulate_resize(size(px(width), px(height)));
        frames(cx, 3);
    }
}

#[gpui::test]
fn a_copy_of_the_same_data_keeps_the_selection(cx: &mut TestAppContext) {
    let (stage, reported, cx) = stage(cx);
    for from in [2., 3.] {
        let mut data = points(10).to_vec();
        data.push(DotHistogramPoint::new(f64::NAN, date(2000, 1, 1)));
        stage.update(cx, |stage, cx| {
            stage.data = data.into();
            cx.notify();
        });
        frames(cx, 2);
        keys(
            cx,
            if from == 2. {
                "tab right right"
            } else {
                "right"
            },
        );
        assert_eq!(last(&reported), Some((from, 10., 10 - from as usize)));
    }
}

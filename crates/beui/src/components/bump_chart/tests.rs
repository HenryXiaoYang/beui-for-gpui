use super::*;
use crate::testing::frames;
use gpui::{
    Context, KeyUpEvent, Keystroke, Modifiers, Render, ScrollDelta, ScrollEvent, TestAppContext,
    VisualTestContext, point, px, size,
};
use std::cell::RefCell;

struct Stage {
    ids: Vec<&'static str>,
    periods: usize,
    reported: Rc<RefCell<Vec<String>>>,
}

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count = self.ids.len() as u32;
        let series = self.ids.iter().zip(1..).map(|(id, rank)| {
            let ranks = (0..self.periods as u32).map(move |i| (rank + i) % count + 1);
            BumpChartSeries::new(*id, *id, ranks)
        });
        let reported = self.reported.clone();
        let chart = BumpChart::new("chart", series, (0..self.periods).map(|i| i.to_string()))
            .on_active_change(move |id, _, _| {
                let id = id.map_or("none", |id| id.as_ref());
                reported.borrow_mut().push(id.to_string());
            });
        let page = div().size_full().child(div().w(px(560.)).child(chart));
        crate::interaction::browser_focus(page, window, cx)
    }
}

#[gpui::test]
fn dots_pin_their_series(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let reported = Rc::new(RefCell::new(Vec::new()));
    let log = reported.clone();
    let (stage, cx) = cx.add_window_view(|_, _| Stage {
        ids: vec!["a", "b", "c"],
        periods: 3,
        reported: log,
    });
    cx.simulate_resize(size(px(700.), px(500.)));
    cx.update(|window, _| window.activate_window());
    frames(cx, 40);
    let took = || reported.borrow_mut().split_off(0);

    // The best in the first period is "c", and "a" is second.
    for y in [28., 28., 72.] {
        cx.simulate_click(point(px(32.), px(y)), Modifiers::none());
        frames(cx, 4);
    }
    assert_eq!(took(), ["c", "none", "a"]);
    cx.simulate_keystrokes("escape");
    frames(cx, 4);
    assert_eq!(took(), ["none"]);
    // With the keyboard: the next dot, whose tooltip opens.
    cx.simulate_keystrokes("tab enter");
    let keystroke = Keystroke::parse("enter").unwrap();
    cx.simulate_event(KeyUpEvent { keystroke });
    frames(cx, 20);
    cx.simulate_keystrokes("escape");
    frames(cx, 4);
    assert_eq!(took(), ["a", "none"]);

    for (ids, periods) in [
        (vec![], 3),
        (vec!["b", "b"], 1),
        (vec!["a"], 0),
        (vec!["a", "z"], 40),
    ] {
        stage.update(cx, |stage, cx| {
            (stage.ids, stage.periods) = (ids, periods);
            cx.notify();
        });
        frames(cx, 3);
    }
    assert!(took().is_empty());
}

#[gpui::test]
fn the_keyboard_scrolls_to_hidden_dots(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let reported = Rc::new(RefCell::new(Vec::new()));
    let log = reported.clone();
    let (_, cx) = cx.add_window_view(|_, _| Stage {
        ids: vec!["a", "z"],
        periods: 40,
        reported: log,
    });
    cx.simulate_resize(size(px(560.), px(500.)));
    cx.update(|window, _| window.activate_window());
    frames(cx, 40);
    // The plot, and then the dots of "a". They are 50px apart, and the tenth is the first that is
    // out of sight.
    for _ in 0..11 {
        cx.simulate_keystrokes("tab");
        frames(cx, 2);
    }
    // It is in the middle now, where there was none before.
    cx.simulate_click(point(px(280.), px(128.)), Modifiers::none());
    frames(cx, 2);
    assert_eq!(*reported.borrow(), ["a"]);
}

/// Notes which series the others step back for.
#[derive(IntoElement)]
struct Highlight(Highlighted);

impl RenderOnce for Highlight {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        *self.0.borrow_mut() = Model::of_part().highlighted.clone();
        gpui::Empty
    }
}

type Highlighted = Rc<RefCell<Option<SharedString>>>;

/// "a", ranked first, and "b" in as many periods, less what the test sets. All but the first period
/// have the same name.
fn two_series(periods: usize, cx: &mut TestAppContext) -> (Highlighted, &mut VisualTestContext) {
    let highlight = Highlighted::default();
    let now = highlight.clone();
    let draw = move |cx: &App| {
        let periods = periods - cx.global::<crate::testing::Test>().state;
        let series = ["a", "b"].into_iter().zip(1u32..);
        let series = series.map(|(id, rank)| BumpChartSeries::new(id, id, vec![rank; periods]));
        let names = (0..periods).map(|period| if period == 0 { "Jan" } else { "Feb" });
        let chart = BumpChart::new("chart", series, names)
            .child(BumpChartPlot::new())
            .child(BumpChartLegend::new())
            .child(Highlight(now.clone()));
        div().w(px(560.)).child(chart).into_any_element()
    };
    (highlight, crate::testing::stage(draw, cx))
}

#[gpui::test]
fn the_highlight_goes_along_with_the_pointer_and_the_focus(cx: &mut TestAppContext) {
    let (highlight, cx) = two_series(3, cx);
    // The plot, the dots of "a", those of "b", and the legend.
    for (key, series) in [
        ("tab", None),
        ("tab", Some("a")),
        ("tab", Some("a")),
        ("shift-tab", Some("a")),
        ("tab tab tab", Some("b")),
        ("shift-tab", Some("a")),
        ("tab tab tab tab", Some("a")),
        ("tab", Some("b")),
        ("shift-tab", Some("a")),
    ] {
        cx.simulate_keystrokes(key);
        frames(cx, 2);
        assert_eq!(highlight.borrow().as_deref(), series, "{key}");
    }
}

#[gpui::test]
fn tab_reaches_every_dot_of_a_long_chart(cx: &mut TestAppContext) {
    let (highlight, cx) = two_series(40, cx);
    let mut go = |key: &'static str, count: usize| {
        for _ in 0..count {
            cx.simulate_keystrokes(key);
            frames(cx, 2);
        }
        highlight.borrow().clone().unwrap_or_default()
    };
    assert_eq!((go("tab", 41), go("tab", 1)), ("a".into(), "b".into()));
    // After the dots comes the legend.
    assert_eq!((go("tab", 39), go("tab", 1)), ("b".into(), "a".into()));
    assert_eq!(
        (go("shift-tab", 40), go("shift-tab", 1)),
        ("b".into(), "a".into())
    );
}

#[gpui::test]
fn a_screen_reader_finds_every_dot(cx: &mut TestAppContext) {
    let (_, cx) = two_series(40, cx);
    let tree = crate::aria::testing::tree(cx);
    assert_eq!(tree.matches(": rank ").count(), 2 * 40, "{tree}");
}

#[gpui::test]
fn the_highlight_leaves_with_its_dot(cx: &mut TestAppContext) {
    let (highlight, cx) = two_series(4, cx);
    cx.simulate_keystrokes("tab tab tab tab tab");
    frames(cx, 2);
    assert_eq!(highlight.borrow().as_deref(), Some("a"));
    crate::testing::set(cx, 1);
    assert_eq!(highlight.borrow().as_deref(), None);
}

#[gpui::test]
fn dots_are_there_when_they_are_scrolled_to(cx: &mut TestAppContext) {
    let (_, cx) = two_series(40, cx);
    crate::testing::move_to(cx, 300., 50.);
    frames(cx, 60);
    for by in [-900., 900.] {
        cx.simulate_event(ScrollEvent {
            position: point(px(300.), px(50.)),
            delta: ScrollDelta::Pixels(point(px(by), px(0.))),
            ..Default::default()
        });
        // The pointer may be on another one now.
        crate::testing::move_to(cx, 300., 210.);
        assert_eq!(frames(cx, 10), 0, "{by}");
    }
}

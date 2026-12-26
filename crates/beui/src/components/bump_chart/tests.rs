use super::*;
use gpui::{
    Context, KeyUpEvent, Keystroke, Modifiers, Render, TestAppContext, VisualTestContext, point,
    px, size,
};
use std::{cell::RefCell, time::Duration};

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

fn frames(cx: &mut VisualTestContext, count: usize) {
    for _ in 0..count {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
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

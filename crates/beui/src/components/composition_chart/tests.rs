use super::*;
use gpui::{Context, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext};
use std::{cell::RefCell, time::Duration};

type Log = Rc<RefCell<Vec<String>>>;

fn frames(cx: &mut VisualTestContext, count: usize) {
    for _ in 0..count {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn drain(log: &Log) -> Vec<String> {
    std::mem::take(&mut *log.borrow_mut())
}

fn hover(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_mouse_move(point(px(x), px(y)), None, Modifiers::default());
    frames(cx, 2);
}

struct Stage {
    parts: usize,
    periods: Vec<&'static str>,
    values: f64,
    view: CompositionChartView,
    log: Log,
}

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let part = |index: usize| {
            let name = format!("{index} {}", "long name ".repeat(index * 9));
            let values = vec![self.values; self.periods.len()];
            CompositionSeries::new(index.to_string(), name, gpui::black(), values)
        };
        let log = self.log.clone();
        let chart = CompositionChart::new(
            "chart",
            (0..self.parts).map(part),
            self.periods.iter().copied(),
        )
        .view(self.view)
        .on_period_change(move |period, _, _| log.borrow_mut().push(period.to_string()));
        let page = div().size_full().child(div().w(px(400.)).child(chart));
        crate::interaction::browser_focus(page, window, cx)
    }
}

fn stage(cx: &mut TestAppContext) -> (Entity<Stage>, Log, &mut VisualTestContext) {
    cx.update(crate::init);
    let log = Log::default();
    let (stage, cx) = cx.add_window_view(|_, _| Stage {
        parts: 3,
        periods: vec!["a", "b", "c", "d"],
        values: 1.,
        view: CompositionChartView::Bar,
        log: log.clone(),
    });
    cx.simulate_resize(size(px(500.), px(600.)));
    cx.update(|window, _| window.activate_window());
    frames(cx, 2);
    (stage, log, cx)
}

#[gpui::test]
fn pointer_keys_and_data_pick_the_period(cx: &mut TestAppContext) {
    let (stage, log, cx) = stage(cx);
    // Columns are 100px wide, and the last one is inspected already.
    for x in [350., 150., 160., 20.] {
        hover(cx, x, 100.);
    }
    assert_eq!(drain(&log), ["b", "a"]);

    // A drag goes on outside the plot, and ends there.
    let at = |x: f32, y: f32| point(px(x), px(y));
    cx.simulate_mouse_down(at(150., 100.), MouseButton::Left, Modifiers::default());
    frames(cx, 1);
    for x in [250., 480.] {
        cx.simulate_mouse_move(at(x, 580.), MouseButton::Left, Modifiers::default());
        frames(cx, 1);
    }
    cx.simulate_mouse_up(at(480., 580.), MouseButton::Left, Modifiers::default());
    hover(cx, 20., 580.);
    assert_eq!(drain(&log), ["b", "c", "d"]);

    for key in ["left", "home", "left", "end", "escape", "right"] {
        cx.simulate_keystrokes(key);
        frames(cx, 1);
    }
    assert_eq!(drain(&log), ["c", "a", "d"]);

    // A period that leaves the data is forgotten: the last one takes its place, also when it
    // comes back.
    hover(cx, 150., 100.);
    assert_eq!(drain(&log), ["b"]);
    for periods in [vec!["a", "c", "d"], vec!["a", "b", "c", "d"]] {
        stage.update(cx, |stage, cx| {
            stage.periods = periods;
            cx.notify();
        });
        frames(cx, 1);
    }
    cx.simulate_keystrokes("left");
    frames(cx, 1);
    assert_eq!(drain(&log), ["c"]);
}

#[gpui::test]
fn draws_whatever_it_gets(cx: &mut TestAppContext) {
    let (stage, _, cx) = stage(cx);
    hover(cx, 150., 100.);
    for (parts, count, values) in [
        (0, 4, 1.),
        (3, 0, 1.),
        (1, 1, 5.),
        (3, 4, f64::NAN),
        (3, 4, 0.),
        (40, 4, f64::MAX),
        (3, 4, 1.),
    ] {
        for view in [CompositionChartView::Bar, CompositionChartView::Area] {
            stage.update(cx, |stage, cx| {
                stage.parts = parts;
                stage.periods = ["a", "b", "c", "d"][..count].to_vec();
                stage.values = values;
                stage.view = view;
                cx.notify();
            });
            frames(cx, 4);
        }
    }
}

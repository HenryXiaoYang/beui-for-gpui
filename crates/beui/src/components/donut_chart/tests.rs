use super::*;
use crate::testing::frames;
use gpui::{Context, Modifiers, Render, TestAppContext, VisualTestContext};
use std::cell::RefCell;

type Log = Rc<RefCell<Vec<String>>>;

fn drain(log: &Log) -> Vec<String> {
    std::mem::take(&mut *log.borrow_mut())
}

fn hover(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_mouse_move(point(px(x), px(y)), None, Modifiers::default());
    frames(cx, 2);
}

struct Stage {
    ids: Vec<&'static str>,
    controlled: bool,
    log: Log,
}

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let segment = |id: &&'static str| DonutSegment::new(*id, *id, gpui::black(), 1.);
        let (active, selected) = (self.log.clone(), self.log.clone());
        let mut chart = DonutChart::new("chart", self.ids.iter().map(segment))
            .on_active_change(move |id, _, _| {
                let id = id.map_or("none", |id| id.as_ref());
                active.borrow_mut().push(id.to_string());
            })
            .on_select(move |id, _, _| selected.borrow_mut().push(format!("select {id}")))
            // The ring, 200px wide, above rows of 48px.
            .child(
                div()
                    .w(px(200.))
                    .child(DonutChartPlot::new().child(DonutChartCenter::new())),
            )
            .child(DonutChartLegend::new());
        if self.controlled {
            chart = chart.active(None::<SharedString>);
        }
        let page = div().size_full().child(div().w(px(400.)).child(chart));
        crate::interaction::browser_focus(page, window, cx)
    }
}

fn stage(cx: &mut TestAppContext) -> (Entity<Stage>, Log, &mut VisualTestContext) {
    cx.update(crate::init);
    let log = Log::default();
    let (stage, cx) = cx.add_window_view(|_, _| Stage {
        ids: vec!["a", "b"],
        controlled: false,
        log: log.clone(),
    });
    cx.simulate_resize(size(px(500.), px(600.)));
    cx.update(|window, _| window.activate_window());
    frames(cx, 80);
    (stage, log, cx)
}

#[gpui::test]
fn the_ring_and_the_rows_share_the_focus(cx: &mut TestAppContext) {
    let (stage, log, cx) = stage(cx);
    // The right half, the hole, the left half, the first row, and away.
    for (x, y) in [
        (181., 100.),
        (181., 110.),
        (100., 100.),
        (19., 100.),
        (200., 220.),
        (450., 590.),
    ] {
        hover(cx, x, y);
    }
    assert_eq!(drain(&log), ["a", "none", "b", "a", "none"]);

    for key in ["tab", "down", "down", "up"] {
        cx.simulate_keystrokes(key);
        frames(cx, 2);
    }
    assert_eq!(drain(&log), ["a", "b", "a", "b"]);
    cx.simulate_click(point(px(200.), px(220.)), Modifiers::default());
    frames(cx, 2);
    assert!(drain(&log).contains(&"select a".to_string()));

    // Data without the focused segment, without any, and with it again.
    for ids in [vec!["b"], vec![], vec!["a", "b", "c"]] {
        stage.update(cx, |stage, cx| {
            stage.ids = ids;
            cx.notify();
        });
        frames(cx, 20);
    }
}

#[gpui::test]
fn a_controlled_chart_only_asks(cx: &mut TestAppContext) {
    let (stage, log, cx) = stage(cx);
    stage.update(cx, |stage, cx| {
        stage.controlled = true;
        cx.notify();
    });
    frames(cx, 2);
    hover(cx, 181., 100.);
    hover(cx, 19., 100.);
    assert_eq!(drain(&log), ["a", "b"]);
}

#[gpui::test]
fn it_rests_until_it_is_scrolled_to(cx: &mut TestAppContext) {
    let page = |_: &mut Window, _: &mut App| {
        let segment = DonutSegment::new("a", "A", gpui::black(), 1.);
        let chart = DonutChart::new("chart", [segment]);
        div().size_full().child(div().mt(px(3000.)).child(chart))
    };
    let cx = crate::testing::window(Some([500., 400.]), page, cx);
    frames(cx, 100);
    assert_eq!(frames(cx, 10), 0);
    cx.simulate_resize(size(px(500.), px(3900.)));
    assert!(frames(cx, 10) == 10 && frames(cx, 200) < 200);
    assert_eq!(frames(cx, 10), 0);
}

use super::*;
use crate::testing::frames;
use gpui::{Context, Modifiers, Render, TestAppContext};
use std::cell::RefCell;

#[test]
fn equal_totals_keep_their_order() {
    let totals = [3., 5., 3., 9.];
    assert_eq!(order(&totals, BarChartSort::None), [0, 1, 2, 3]);
    assert_eq!(order(&totals, BarChartSort::Ascending), [0, 2, 1, 3]);
    assert_eq!(order(&totals, BarChartSort::Descending), [3, 1, 0, 2]);
}

struct Stage {
    values: Vec<Option<f64>>,
    layout: BarChartLayout,
    hidden: Vec<&'static str>,
    reported: Rc<RefCell<Vec<String>>>,
}

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let values = self.values.iter().copied();
        let series = [
            BarChartSeries::new("a", "A", gpui::black(), values.clone()),
            BarChartSeries::new("b", "B", gpui::black(), values),
        ];
        let reported = self.reported.clone();
        let names = (0..self.values.len()).map(|i| i.to_string());
        let chart = BarChart::new("chart", series, names)
            .orientation(BarChartOrientation::Horizontal)
            .layout(self.layout)
            .sort(BarChartSort::Descending)
            .hidden_series(self.hidden.iter().copied())
            .on_active_change(move |id, _, _| {
                let id = id.map_or("none", |id| id.as_ref());
                reported.borrow_mut().push(id.to_string());
            });
        let page = div().size_full().child(div().w(px(460.)).child(chart));
        crate::interaction::browser_focus(page, window, cx)
    }
}

#[gpui::test]
fn sorted_rows_are_inspected_as_they_are_shown(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let reported = Rc::new(RefCell::new(Vec::new()));
    let log = reported.clone();
    let (stage, cx) = cx.add_window_view(|_, _| Stage {
        values: [1., 9., 5., 7., 3.].map(Some).to_vec(),
        layout: BarChartLayout::Grouped,
        hidden: Vec::new(),
        reported: log,
    });
    cx.simulate_resize(size(px(500.), px(500.)));
    cx.update(|window, _| window.activate_window());
    frames(cx, 3);
    let took = || reported.borrow_mut().split_off(0);

    // Five rows of 36px, from the largest.
    cx.simulate_mouse_move(point(px(200.), px(50.)), None, Modifiers::none());
    frames(cx, 1);
    assert_eq!(took(), ["3"]);
    // Down goes down the list, and the ends hold.
    cx.simulate_keystrokes("tab down down down down up pageup home");
    frames(cx, 2);
    assert_eq!(took(), ["2", "4", "0", "4", "0", "1"]);

    let odd = [Some(0.), None, Some(-4.), Some(f64::INFINITY)];
    for (values, hidden) in [
        (odd.to_vec(), vec![]),
        (vec![Some(1.); 60], vec!["a", "b"]),
        (Vec::new(), vec![]),
        (vec![Some(2.)], vec!["b"]),
    ] {
        for layout in [BarChartLayout::Stacked, BarChartLayout::Grouped] {
            let (values, hidden) = (values.clone(), hidden.clone());
            stage.update(cx, |stage, cx| {
                (stage.values, stage.hidden, stage.layout) = (values, hidden, layout);
                cx.notify();
            });
            frames(cx, 4);
        }
    }
}

#[gpui::test]
fn it_rests_after_a_value_far_above_its_maximum(cx: &mut TestAppContext) {
    let draw = |cx: &App| {
        let peak = [1e50, 3.][cx.global::<crate::testing::Test>().state];
        let series = BarChartSeries::new("a", "A", gpui::black(), [1., peak, 2.]);
        let chart = BarChart::new("chart", [series], ["Jan", "Feb", "Mar"]).max(5.);
        div().w(px(460.)).child(chart).into_any_element()
    };
    let cx = crate::testing::stage(draw, cx);
    frames(cx, 100);
    crate::testing::set(cx, 1);
    frames(cx, 100);
    assert_eq!(frames(cx, 10), 0);
}

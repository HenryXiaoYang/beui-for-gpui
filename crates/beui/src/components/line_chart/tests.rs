use super::{
    tooltip::{LineChartTooltipSide as To, spot},
    *,
};
use crate::overlay::Side;
use gpui::{Context, Modifiers, Render, TestAppContext, VisualTestContext};
use std::{cell::RefCell, time::Duration};

#[test]
fn the_tooltip_stays_beside_its_point() {
    let area = [600., 268.];
    let panel = [250., 90.];
    let side = |at, area, side| {
        let spot = spot(at, panel, area, side);
        (spot.side, spot.at)
    };
    assert_eq!(side([10., 100.], area, To::Auto), (Side::Right, [26., 55.]));
    assert_eq!(side([500., 0.], area, To::Auto), (Side::Left, [234., -8.]));
    assert_eq!(
        side([10., 268.], area, To::Auto),
        (Side::Right, [26., 186.])
    );
    // Too narrow for either side.
    let narrow = [250., 268.];
    assert_eq!(side([125., 200.], narrow, To::Auto), (Side::Top, [0., 94.]));
    assert_eq!(
        side([125., 50.], narrow, To::Auto),
        (Side::Bottom, [0., 66.])
    );
    assert_eq!(side([500., 100.], area, To::Right).0, Side::Right);
    // Taller than the plot.
    assert_eq!(side([10., 20.], [600., 40.], To::Auto).1[1], -8.);
}

struct Stage {
    count: usize,
    loading: bool,
    reported: Rc<RefCell<Vec<String>>>,
}

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let values = |scale: f64| (0..self.count).map(move |i| (i % 7) as f64 * scale);
        let gap = values(2.).map(|value| (value != 4.).then_some(value));
        let series = [
            LineChartSeries::new("a", "A", gpui::black(), values(1.)),
            LineChartSeries::new("b", "B", gpui::black(), gap),
        ];
        let reported = self.reported.clone();
        let chart = LineChart::new("chart", series, (0..self.count).map(|i| i.to_string()))
            .variant(LineChartVariant::Area)
            .loading(self.loading)
            .on_active_change(move |id, _, _| {
                let id = id.map_or("none", |id| id.as_ref());
                reported.borrow_mut().push(id.to_string());
            });
        let page = div().size_full().child(div().w(px(460.)).child(chart));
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
fn it_is_inspected_by_pointer_and_keys(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let reported = Rc::new(RefCell::new(Vec::new()));
    let log = reported.clone();
    let (stage, cx) = cx.add_window_view(|_, _| Stage {
        count: 5,
        loading: false,
        reported: log,
    });
    cx.simulate_resize(size(px(500.), px(500.)));
    cx.update(|window, _| window.activate_window());
    frames(cx, 3);
    let took = || reported.borrow_mut().split_off(0);

    // The categories are 100px apart, from the 44th pixel on.
    for x in [150., 160., 243.] {
        cx.simulate_mouse_move(point(px(x), px(100.)), None, Modifiers::none());
        frames(cx, 1);
    }
    assert_eq!(took(), ["1", "2"]);
    // Tab starts from there, and the ends hold.
    cx.simulate_keystrokes("tab right right right escape home");
    frames(cx, 2);
    assert_eq!(took(), ["3", "4", "0"]);

    // It survives losing its data, and one category alone.
    for (count, loading) in [(0, false), (0, true), (1, false), (400, false), (5, true)] {
        stage.update(cx, |stage, cx| {
            (stage.count, stage.loading) = (count, loading);
            cx.notify();
        });
        frames(cx, 4);
        cx.simulate_mouse_move(point(px(243.), px(110.)), None, Modifiers::none());
        frames(cx, 2);
    }
    assert_eq!(took(), ["0", "199"]);
}

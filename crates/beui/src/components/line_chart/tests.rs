use super::{
    tooltip::{LineChartTooltipSide as To, spot},
    *,
};
use crate::overlay::Side;
use crate::testing::frames;
use gpui::{Context, Modifiers, Render, TestAppContext};
use std::cell::RefCell;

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

/// Values that come in one after the other, with the oldest leaving.
struct Live {
    first: usize,
    count: usize,
    width: f32,
    value: fn(usize) -> f64,
    series: Vec<&'static str>,
}

impl Render for Live {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let range = self.first..self.first + self.count;
        let values = range.clone().map(self.value);
        let series: Vec<_> = (self.series.iter())
            .map(|id| LineChartSeries::new(*id, *id, gpui::black(), values.clone()))
            .collect();
        let chart = LineChart::new("chart", series, range.map(|i| i.to_string()));
        div()
            .size_full()
            .child(div().w(px(self.width)).child(chart))
    }
}

#[gpui::test]
fn live_data_can_do_anything(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let (live, cx) = cx.add_window_view(|_, _| Live {
        first: 0,
        count: 50,
        width: 460.,
        value: |i| (i % 9) as f64,
        series: vec!["a"],
    });
    cx.simulate_resize(size(px(3000.), px(500.)));
    let mut set = |change: &dyn Fn(&mut Live)| {
        live.update(cx, |live, cx| {
            change(live);
            cx.notify();
        });
        // The pointer keeps moving meanwhile, and data comes before the last has settled.
        let x = 60. + cx.update(|window, _| f32::from(window.mouse_position().x) + 37.) % 380.;
        cx.simulate_mouse_move(point(px(x), px(100.)), None, Modifiers::none());
        frames(cx, 6);
    };
    for _ in 0..30 {
        set(&|live| live.first += 1);
    }
    let values: [fn(usize) -> f64; 6] = [
        |i| if i == 60 { 1e6 } else { (i % 9) as f64 },
        |i| if i.is_multiple_of(2) { f64::NAN } else { 1. },
        |_| f64::NAN,
        |_| -3.,
        |i| -(i as f64),
        |i| if i == 60 { f64::MAX } else { f64::MIN },
    ];
    for value in values {
        set(&|live| live.value = value);
        for count in [1, 20_000, 0, 2] {
            set(&|live| live.count = count);
        }
        for width in [0., 3000., 50., 460.] {
            set(&|live| live.width = width);
        }
        for series in [vec!["a", "b"], vec!["b"], vec![], vec!["a", "a", "c"]] {
            set(&|live| live.series = series.clone());
        }
    }
}

#[gpui::test]
fn loading_is_read_out(cx: &mut TestAppContext) {
    let tree = crate::aria::testing::read(cx, || {
        let series = LineChartSeries::new("a", "A", gpui::black(), [Some(1.)]);
        let chart = LineChart::new("chart", [series], ["Jan"]).loading(true);
        div().w(px(460.)).child(chart)
    });
    assert!(tree.contains(" busy\n"), "{tree}");
    assert!(tree.contains("  Label =\"Loading"), "{tree}");
}

/// Notes which line the others step back for.
#[derive(IntoElement)]
struct Highlight(Rc<RefCell<Option<SharedString>>>);

impl RenderOnce for Highlight {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        *self.0.borrow_mut() = Model::of_part().series.highlight.clone();
        gpui::Empty
    }
}

#[gpui::test]
fn the_legend_highlights_the_line_that_was_reached_last(cx: &mut TestAppContext) {
    let highlight = Rc::new(RefCell::new(None));
    let now = highlight.clone();
    let cx = crate::testing::stage(
        move |_| {
            let series = ["a", "b"].map(|id| LineChartSeries::new(id, id, gpui::black(), [1.]));
            LineChart::new("chart", series, ["Jan"])
                .child(LineChartLegend::new())
                .child(Highlight(now.clone()))
                .into_any_element()
        },
        cx,
    );
    for (key, line) in [("tab", "a"), ("tab", "b"), ("shift-tab", "a")] {
        cx.simulate_keystrokes(key);
        frames(cx, 2);
        assert_eq!(highlight.borrow().as_deref(), Some(line), "{key}");
    }
    cx.simulate_keystrokes("tab tab");
    for (x, line) in [(15., "a"), (50., "b"), (15., "a")] {
        crate::testing::move_to(cx, x, 18.);
        assert_eq!(highlight.borrow().as_deref(), Some(line), "{x}");
    }
}

#[gpui::test]
fn it_rests_after_a_value_far_outside_its_domain(cx: &mut TestAppContext) {
    let draw = |cx: &App| {
        let peak = [1e50, 3.][cx.global::<crate::testing::Test>().state];
        let series = LineChartSeries::new("a", "A", gpui::black(), [1., peak, 2.]);
        let chart = LineChart::new("chart", [series], ["Jan", "Feb", "Mar"]).domain(0., 5.);
        div().w(px(460.)).child(chart).into_any_element()
    };
    let cx = crate::testing::stage(draw, cx);
    frames(cx, 100);
    crate::testing::set(cx, 1);
    frames(cx, 100);
    assert_eq!(frames(cx, 10), 0);
}

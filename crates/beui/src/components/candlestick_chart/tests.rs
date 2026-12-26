use super::*;
use gpui::{Context, Keystroke, Modifiers, Render, TestAppContext, VisualTestContext};
use std::{cell::RefCell, time::Duration};

fn candle(id: usize, open: f64, close: f64) -> Candle {
    Candle {
        id: id.to_string().into(),
        label: format!("#{id}").into(),
        open,
        high: open.max(close) + 1.,
        low: open.min(close) - 1.,
        close,
        volume: 10. * id as f64,
    }
}

#[test]
fn the_scale_pads_and_never_collapses() {
    let candles = [candle(1, 100., 104.), candle(2, 104., 90.)];
    let data = |candles: &[Candle]| Data::new(candles.into());
    let scale = Scale::new(&data(&candles), Some(112.));
    // From 89 to 112, with 8% on each side.
    assert!((scale.min - 87.16).abs() < 1e-9 && (scale.max - 113.84).abs() < 1e-9);
    assert_eq!(data(&candles).volume_max, 20.);
    assert_eq!(
        (scale.y(scale.max, 300.), scale.y(scale.min, 300.)),
        (0., 300.)
    );
    assert!((scale.price_at(150., 300.) - 100.5).abs() < 1e-6);
    let ticks = scale.ticks();
    assert!((ticks[2] - 100.5).abs() < 1e-9 && ticks[0] > ticks[4]);
    for (candles, last) in [
        (&[][..], None),
        (&[][..], Some(0.)),
        (&[candle(0, 0., 0.)][..], None),
    ] {
        let scale = Scale::new(&data(candles), last);
        assert!(scale.max > scale.min);
    }
}

struct Stage {
    ids: std::ops::Range<usize>,
    reported: Rc<RefCell<Vec<String>>>,
}

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let candles: Vec<_> = self.ids.clone().map(|id| candle(id, 10., 12.)).collect();
        let reported = self.reported.clone();
        let chart = CandlestickChart::new("chart", candles)
            .last_price(11.)
            .on_active_id_change(move |id, _, _| {
                let id = id.map_or("none", |id| id.as_ref());
                reported.borrow_mut().push(id.to_string());
            })
            .child(CandlestickChartPlot::new());
        let page = div().size_full().child(div().w(px(164.)).child(chart));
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
fn the_crosshair_follows_keys_pointer_and_data(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let reported = Rc::new(RefCell::new(Vec::new()));
    let log = reported.clone();
    let (stage, cx) = cx.add_window_view(|_, _| Stage {
        ids: 0..10,
        reported: log,
    });
    cx.simulate_resize(size(px(400.), px(400.)));
    cx.update(|window, _| window.activate_window());
    frames(cx, 2);
    let take = || std::mem::take(&mut *reported.borrow_mut());

    for key in [
        "tab", "left", "right", "right", "home", "left", "escape", "end", "up",
    ] {
        cx.update(|window, cx| window.dispatch_keystroke(Keystroke::parse(key).unwrap(), cx));
        frames(cx, 1);
    }
    assert_eq!(take(), ["8", "9", "0", "none", "9"]);

    // Ten pixels a candle, then the axis, then outside.
    for x in [1., 25., 26., 130., 300.] {
        cx.simulate_mouse_move(point(px(x), px(100.)), None, Modifiers::default());
        frames(cx, 1);
    }
    assert_eq!(take(), ["0", "2", "none"]);

    // The candle with the crosshair scrolls out, and then all of them go.
    cx.simulate_mouse_move(point(px(5.), px(100.)), None, Modifiers::default());
    for ids in [1..11, 4..4, 0..1] {
        stage.update(cx, |stage, cx| {
            stage.ids = ids;
            cx.notify();
        });
        frames(cx, 2);
    }
    assert_eq!(take(), ["0"]);
}

#[test]
fn the_scale_fits_any_price() {
    for price in [0.00000123, 1., 1_000_000., -40.] {
        let candles: Rc<[_]> = [candle(0, price, price), candle(1, price * 1.01, price)]
            .map(|mut candle| {
                candle.high = candle.open.max(candle.close);
                candle.low = candle.open.min(candle.close);
                candle
            })
            .into();
        let scale = Scale::new(&Data::new(candles), None);
        let body = scale.y(price, 100.) - scale.y(price * 1.01, 100.);
        assert!(body.abs() > 80. && body.abs() < 90., "{price}: {body}");
    }
    let flat = Scale::new(&Data::new([candle(0, f64::NAN, 1.)].into()), Some(7.));
    assert!((flat.y(7., 100.) - 50.).abs() < 0.1);
}

#[test]
fn candles_that_share_a_pixel_are_one() {
    let mut candles = [
        candle(1, 10., 12.),
        candle(2, 12., 5.),
        candle(3, 5., 9.),
        candle(4, 9., f64::NAN),
        candle(5, f64::NAN, 1.),
    ];
    candles[1].volume = f64::NAN;
    let columns = plot::Columns::new(&Rc::new(Data::new(candles.into())), 3);
    let [first, second] = &*columns.candles else {
        panic!("three and two");
    };
    let prices = [first.open, first.high, first.low, first.close, first.volume];
    assert_eq!(prices, [10., 13., 4., 9., 30.]);
    assert!(!second.is_drawn());
    assert_eq!(*columns.keys, ["0", "1"].map(SharedString::from));
}

struct Feed {
    candles: Rc<[Candle]>,
    width: f32,
}

impl Render for Feed {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let last = self.candles.last().map(|candle| candle.close);
        let chart = CandlestickChart::new("chart", self.candles.clone()).last_price(last);
        div().w(px(self.width)).child(chart)
    }
}

#[gpui::test]
fn it_draws_whatever_a_feed_brings(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let (stage, cx) = cx.add_window_view(|_, _| Feed {
        candles: [].into(),
        width: 400.,
    });
    let year: Vec<_> = (0..525_600).map(|id| candle(id, 10., 11.)).collect();
    let feeds = [
        (400., vec![candle(0, 3., 3.)]),
        (400., vec![candle(0, f64::NAN, 3.), candle(1, 0., 0.)]),
        (0., vec![candle(0, 1., 2.), candle(1, 2., 1.)]),
        (30., vec![candle(0, 1., 2.), candle(0, 2., 1.)]),
        (400., vec![candle(0, f64::INFINITY, f64::NAN)]),
        (400., year),
        (100., (0..9).map(|id| candle(id, 1e6, 1e6)).collect()),
    ];
    for (width, candles) in feeds {
        stage.update(cx, |stage, cx| {
            stage.width = width;
            stage.candles = candles.into();
            cx.notify();
        });
        for x in [5., 90.] {
            cx.simulate_mouse_move(point(px(x), px(100.)), None, Modifiers::default());
            frames(cx, 2);
        }
    }
    // A trade ten times a second, each before the last has settled.
    for trade in 0..20 {
        stage.update(cx, |stage, cx| {
            let mut candles = stage.candles.to_vec();
            if let Some(last) = candles.last_mut() {
                last.close = 1e6 + f64::from(trade);
            }
            stage.candles = candles.into();
            cx.notify();
        });
        frames(cx, 6);
    }
}

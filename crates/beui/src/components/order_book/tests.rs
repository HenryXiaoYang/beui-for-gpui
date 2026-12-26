use super::*;
use gpui::{Context, KeyUpEvent, Keystroke, Modifiers, Render, TestAppContext, VisualTestContext};
use std::{cell::RefCell, time::Duration};

fn levels(pairs: &[(f64, f64)]) -> Vec<OrderBookLevel> {
    pairs.iter().map(|pair| (*pair).into()).collect()
}

#[test]
fn levels_are_sorted_merged_and_added_up() {
    let bids = levels(&[(99., 1.), (100., 2.), (99., 3.), (98., 5.), (97., 9.)]);
    let asks = levels(&[
        (102., 4.),
        (101., 6.),
        (0., 1.),
        (103., 0.),
        (f64::NAN, 1.),
        (104., f64::INFINITY),
    ]);
    let book = Book::new(bids, asks, 3);
    let flat = |levels: &[DepthLevel]| -> Vec<_> {
        let flat = levels.iter();
        flat.map(|level| (level.price, level.size, level.total))
            .collect()
    };
    assert_eq!(
        flat(&book.bids),
        [(100., 2., 2.), (99., 4., 6.), (98., 5., 11.)]
    );
    assert_eq!(flat(&book.asks), [(101., 6., 6.), (102., 4., 10.)]);
    assert_eq!((book.midpoint(), book.spread()), (Some(100.5), Some(1.)));
    assert_eq!(book.balance(), Some(11. / 21.));

    let summary = model::summarize(&book.bids[..2], BookSide::Bid);
    assert_eq!((summary.levels, summary.size), (2, 6.));
    assert_eq!((summary.quote, summary.average_price), (596., 596. / 6.));

    let half = Book::new(Vec::new(), levels(&[(101., 6.)]), 3);
    assert_eq!((half.midpoint(), half.balance()), (None, Some(0.)));
    assert_eq!(Book::new(Vec::new(), Vec::new(), 3).balance(), None);
}

struct Stage {
    bids: Vec<(f64, f64)>,
    asks: Vec<(f64, f64)>,
    levels: usize,
    controlled: Option<Option<ActiveLevel>>,
    log: Rc<RefCell<Vec<String>>>,
}

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (active, selected) = (self.log.clone(), self.log.clone());
        let app = cx.entity();
        let mut book = OrderBook::new("book", self.bids.clone(), self.asks.clone())
            .levels(self.levels)
            .on_active_level_change(move |level, _, cx| {
                app.update(cx, |stage, cx| {
                    if let Some(controlled) = &mut stage.controlled {
                        *controlled = level;
                        cx.notify();
                    }
                });
                let level = level.map_or("none".into(), |level| level.price.to_string());
                active.borrow_mut().push(level);
            })
            .on_level_select(move |level, side, _, _| {
                let sold = format!("{side:?} {} of {}", level.size, level.price);
                selected.borrow_mut().push(sold);
            })
            // The sides alone: rows of 32 pixels from the top.
            .child(OrderBookSide::new(BookSide::Ask))
            .child(OrderBookSide::new(BookSide::Bid))
            .child(OrderBookDepthSummary::new());
        if let Some(level) = self.controlled {
            book = book.active_level(level);
        }
        let page = div().size_full().child(div().w(px(302.)).child(book));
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

type Log = Rc<RefCell<Vec<String>>>;

fn stage(cx: &mut TestAppContext) -> (Entity<Stage>, Log, &mut VisualTestContext) {
    cx.update(crate::init);
    let log = Log::default();
    let (stage, cx) = cx.add_window_view(|_, _| Stage {
        bids: vec![(99., 1.), (98., 2.), (97., 3.)],
        asks: vec![(101., 1.), (102., 2.), (103., 3.)],
        levels: 9,
        controlled: None,
        log: log.clone(),
    });
    cx.simulate_resize(size(px(400.), px(400.)));
    cx.update(|window, _| window.activate_window());
    frames(cx, 2);
    (stage, log, cx)
}

fn hover(cx: &mut VisualTestContext, y: f32) {
    cx.simulate_mouse_move(point(px(150.), px(y)), None, Modifiers::default());
    frames(cx, 2);
}

fn keys(cx: &mut VisualTestContext, keys: &'static str) {
    for key in keys.split(' ') {
        let keystroke = Keystroke::parse(key).unwrap();
        cx.simulate_keystrokes(key);
        cx.simulate_event(KeyUpEvent { keystroke });
        frames(cx, 2);
    }
}

fn drain(log: &Log) -> Vec<String> {
    std::mem::take(&mut *log.borrow_mut())
}

#[gpui::test]
fn the_pointer_inspects_levels(cx: &mut TestAppContext) {
    let (stage, log, cx) = stage(cx);
    // The best ask, the worst one, the best bid, and away.
    for y in [80., 82., 10., 110., 380.] {
        hover(cx, y);
    }
    assert_eq!(drain(&log), ["101", "103", "99", "none"]);

    // Under a resting pointer the level that slides there is inspected.
    hover(cx, 110.);
    stage.update(cx, |stage, cx| {
        stage.bids.insert(0, (99.5, 4.));
        cx.notify();
    });
    frames(cx, 3);
    assert_eq!(drain(&log), ["99", "99.5"]);
    stage.update(cx, |stage, cx| {
        stage.bids.clear();
        cx.notify();
    });
    frames(cx, 3);
    assert_eq!(drain(&log), ["none"]);
}

#[gpui::test]
fn an_app_that_controls_the_level_is_told_once(cx: &mut TestAppContext) {
    let (stage, log, cx) = stage(cx);
    stage.update(cx, |stage, cx| {
        stage.controlled = Some(None);
        cx.notify();
    });
    for y in [80., 82., 110., 380.] {
        hover(cx, y);
    }
    assert_eq!(drain(&log), ["101", "99", "none"]);
}

#[gpui::test]
fn prices_are_buttons(cx: &mut TestAppContext) {
    let (stage, log, cx) = stage(cx);
    let tree = crate::aria::testing::tree(cx);
    assert!(!tree.contains("polite"), "nothing is inspected: {tree}");
    cx.simulate_click(point(px(26.), px(16.)), Modifiers::default());
    frames(cx, 2);
    assert!(drain(&log).contains(&"Ask 3 of 103".to_string()));
    keys(cx, "tab enter");
    assert_eq!(drain(&log), ["102", "Ask 2 of 102"]);

    // The focus stays in place when its level is gone.
    stage.update(cx, |stage, cx| {
        stage.asks.remove(1);
        cx.notify();
    });
    frames(cx, 3);
    assert_eq!(drain(&log), ["101"]);
    stage.update(cx, |stage, cx| {
        stage.asks = vec![(101.5, 7.), (103.5, 8.)];
        cx.notify();
    });
    frames(cx, 3);
    assert_eq!(drain(&log), ["101.5"]);
    keys(cx, "enter tab enter");
    assert_eq!(drain(&log), ["Ask 7 of 101.5", "none", "99", "Bid 1 of 99"]);
}

#[gpui::test]
fn deep_empty_and_odd_books(cx: &mut TestAppContext) {
    let (stage, log, cx) = stage(cx);
    let deep = |direction: f64| -> Vec<(f64, f64)> {
        let level = |i: i32| (5000. + direction * f64::from(i + 1), f64::from(i % 7 + 1));
        (0..2000).map(level).collect()
    };
    for tick in 0..20 {
        stage.update(cx, |stage, cx| {
            stage.levels = 2000;
            stage.bids = deep(-1.);
            stage.asks = deep(1.);
            stage.asks.rotate_left(tick);
            stage.asks[0].1 += tick as f64;
            cx.notify();
        });
        frames(cx, 1);
    }
    hover(cx, 10.);
    assert_eq!(drain(&log), ["7000"]);
    for odd in [Vec::new(), vec![(1., f64::MAX), (2., f64::MAX)]] {
        stage.update(cx, |stage, cx| {
            stage.asks = odd.clone();
            stage.bids = odd;
            cx.notify();
        });
        frames(cx, 40);
    }
}

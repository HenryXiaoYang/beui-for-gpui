use super::*;
use gpui::{Global, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext};

/// What the caller hears.
#[derive(Default)]
struct Log {
    orders: Vec<PredictionMarketOrder>,
    trades: Vec<(String, f64)>,
}

impl Global for Log {}

struct Stage;

impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let ticket = PredictionMarket::new("ticket")
            // One row of them, so that the button is where it is pressed.
            .quick_amounts([10.])
            .on_change(|order, _, cx| cx.global_mut::<Log>().orders.push(order.clone()))
            .on_trade(|order, quote, _, cx| {
                let trade = (order.amount.to_string(), quote.amount);
                cx.global_mut::<Log>().trades.push(trade);
            });
        div().size_full().child(ticket)
    }
}

fn stage(cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Log::default());
    });
    let (_, cx) = cx.add_window_view(|_, _| Stage);
    pass(cx, 16);
    cx
}

fn pass(cx: &mut VisualTestContext, milliseconds: u64) {
    cx.executor()
        .advance_clock(Duration::from_millis(milliseconds));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
}

fn press(cx: &mut VisualTestContext, x: f32, y: f32) {
    let at = point(px(x), px(y));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    pass(cx, 16);
}

const FIELD: (f32, f32) = (200., 250.);
const TRADE: (f32, f32) = (200., 490.);
const SELL: (f32, f32) = (102., 38.);

fn typed(cx: &mut VisualTestContext, keys: &str) {
    press(cx, FIELD.0, FIELD.1);
    cx.simulate_keystrokes(keys);
    pass(cx, 16);
}

fn trades(cx: &mut VisualTestContext) -> Vec<(String, f64)> {
    cx.update(|_, cx| cx.global::<Log>().trades.clone())
}

#[gpui::test]
fn a_trade_is_reported_once_it_is_filled(cx: &mut TestAppContext) {
    let cx = stage(cx);
    typed(cx, "1 2 x . 3 4 5");
    let last = cx.update(|_, cx| cx.global::<Log>().orders.last().cloned());
    assert_eq!(last.map(|order| order.amount), Some("12.34".into()));
    press(cx, TRADE.0, TRADE.1);
    // Pressing it again while it is busy does nothing.
    press(cx, TRADE.0, TRADE.1);
    assert!(trades(cx).is_empty());
    pass(cx, 700);
    assert_eq!(trades(cx), [("12.34".to_owned(), 12.34)]);
    pass(cx, 2000);
    assert_eq!(trades(cx).len(), 1);
}

#[gpui::test]
fn an_order_that_cant_be_placed_is_refused(cx: &mut TestAppContext) {
    let cx = stage(cx);
    press(cx, TRADE.0, TRADE.1);
    typed(cx, "5 0 1");
    press(cx, TRADE.0, TRADE.1);
    pass(cx, 700);
    assert!(trades(cx).is_empty());
    // The press puts the caret before the last digit.
    typed(cx, "backspace");
    press(cx, TRADE.0, TRADE.1);
    pass(cx, 700);
    assert_eq!(trades(cx), [("51".to_owned(), 51.)]);
}

#[gpui::test]
fn changing_the_order_takes_a_trade_back(cx: &mut TestAppContext) {
    let cx = stage(cx);
    typed(cx, "9");
    press(cx, TRADE.0, TRADE.1);
    pass(cx, 300);
    press(cx, SELL.0, SELL.1);
    pass(cx, 700);
    assert!(trades(cx).is_empty());
    // It would have gone through otherwise.
    press(cx, 40., SELL.1);
    typed(cx, "9");
    press(cx, TRADE.0, TRADE.1);
    pass(cx, 700);
    assert_eq!(trades(cx).len(), 1);
    let orders = cx.update(|_, cx| cx.global::<Log>().orders.clone());
    let sell = PredictionMarketOrder {
        mode: PredictionMarketMode::Sell,
        ..Default::default()
    };
    assert!(orders.contains(&sell));
}

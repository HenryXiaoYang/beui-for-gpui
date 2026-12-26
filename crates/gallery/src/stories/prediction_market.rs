use beui::{
    prediction_market::{PredictionMarket, PredictionMarketOrder, PredictionMarketOutcome},
    prelude::*,
};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let order = window.use_keyed_state("order", cx, |_, _| PredictionMarketOrder {
        outcome: "yes".into(),
        amount: "115".into(),
        ..Default::default()
    });
    let value = order.read(cx).clone();
    let market = PredictionMarket::new("market")
        .outcomes([
            PredictionMarketOutcome::new("yes", "Yes", 0.167),
            PredictionMarketOutcome::new("no", "No", 0.834),
        ])
        .value(value)
        .on_change(move |next, _, cx| {
            order.update(cx, |order, cx| {
                *order = next.clone();
                cx.notify();
            })
        })
        .balance(500.)
        .positions([("yes", 125.), ("no", 48.)])
        .quick_amounts([1., 5., 10., 100.]);
    div()
        .flex()
        .w_full()
        .items_center()
        .justify_center()
        .child(market)
        .into_any_element()
}

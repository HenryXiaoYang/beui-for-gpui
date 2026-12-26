use beui::{
    button::{Button, ButtonSize, ButtonVariant},
    format::{round, to_fixed},
    motion::now,
    order_book::{
        BookSide, OrderBook, OrderBookBalance, OrderBookDepthSummary, OrderBookHeader,
        OrderBookSide, OrderBookSpread,
    },
    prelude::*,
};
use gpui::{Context, Task};
use std::time::Duration;

const BEAT: f64 = 0.95;
const ASK_SIZES: [f64; 9] = [284., 574., 363., 278., 1800., 2200., 1100., 1200., 782.];
const BID_SIZES: [f64; 9] = [194., 543., 314., 592., 715., 744., 789., 735., 1100.];

struct Market {
    tick: i32,
    playing: Option<Task<()>>,
    selected: Option<f64>,
}

impl Market {
    fn play(&mut self, cx: &mut Context<Self>) {
        let mut next = now(cx) + BEAT;
        self.playing = Some(cx.spawn(async move |this, cx| {
            loop {
                let wait = cx.update(|cx| next - now(cx)).max(0.);
                next += BEAT;
                let timer = cx
                    .background_executor()
                    .timer(Duration::from_secs_f64(wait));
                timer.await;
                let step = this.update(cx, |this, cx| {
                    this.tick += 1;
                    cx.notify();
                });
                if step.is_err() {
                    break;
                }
            }
        }));
    }
}

/// Illustrative. A third of the levels changes on each beat.
fn side(tick: i32, sizes: [f64; 9], direction: i32) -> Vec<(f64, f64)> {
    let level = |(index, size): (i32, f64)| {
        let phase = (index + i32::from(direction == 1)) % 3;
        let last = tick - (tick + phase) % 3;
        let price = 245.85 + f64::from(direction * (index + 1)) * 0.15;
        let wave = (f64::from(last) * 1.3 + f64::from(index) * 2.1 + f64::from(direction)).sin();
        let size = if last <= 0 {
            size
        } else {
            round(size * (1. + wave * 0.32))
        };
        (round(price * 100.) / 100., size)
    };
    (0..).zip(sizes).map(level).collect()
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let market = window.use_keyed_state("market", cx, |_, cx| {
        let mut market = Market {
            tick: 0,
            playing: None,
            selected: None,
        };
        market.play(cx);
        market
    });
    let (tick, playing, selected) = {
        let market = market.read(cx);
        (market.tick, market.playing.is_some(), market.selected)
    };
    let button = |id: &'static str, label: &'static str| {
        Button::new(id)
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .label(label)
    };
    let toggle = {
        let market = market.clone();
        button("play", if playing { "Pause" } else { "Resume" }).on_click(move |_, _, cx| {
            market.update(cx, |market, cx| {
                if market.playing.take().is_none() {
                    market.play(cx);
                }
                cx.notify();
            })
        })
    };
    let step = {
        let market = market.clone();
        button("step", "Step").on_click(move |_, _, cx| {
            market.update(cx, |market, cx| {
                market.playing = None;
                market.tick += 1;
                cx.notify();
            })
        })
    };
    let book = OrderBook::new("book", side(tick, BID_SIZES, -1), side(tick, ASK_SIZES, 1))
        .base_symbol("SOL")
        .quote_symbol("USD")
        .aria_label("Simulated SOL / USD order book")
        .on_level_select(move |level, _, _, cx| {
            market.update(cx, |market, cx| {
                market.selected = Some(level.price);
                cx.notify();
            })
        })
        .child(OrderBookHeader::new())
        .child(OrderBookSide::new(BookSide::Ask))
        .child(OrderBookSpread::new())
        .child(OrderBookSide::new(BookSide::Bid))
        .child(OrderBookDepthSummary::new())
        .child(OrderBookBalance::new());
    let note = match selected {
        None => "Click a price to use it, for example in an order ticket.".to_string(),
        Some(price) => format!("Selected {} USD", to_fixed(price, 2)),
    };
    let tag = div()
        .rounded_full()
        .border_1()
        .border_color(theme.border)
        .px_2()
        .py_0p5()
        .type_px(11., 11. * 20. / 14.)
        .font_weight(gpui::FontWeight::NORMAL)
        .text_color(theme.muted_foreground)
        .child(text("SIMULATED").tracking(0.05));
    div()
        .w_full()
        .max_w(px(520.))
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_3()
                .px_1()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .type_sm()
                        .medium()
                        .child(text("SOL / USD"))
                        .child(tag),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(toggle)
                        .child(step),
                ),
        )
        .child(book)
        .child(
            div()
                .px_1()
                .type_xs()
                .text_color(theme.muted_foreground)
                .child(text(note)),
        )
        .into_any_element()
}

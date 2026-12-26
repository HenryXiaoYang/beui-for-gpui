use beui::{
    button::{Button, ButtonSize, ButtonVariant},
    candlestick_chart::{Candle, CandlestickChart, CandlestickChartLegend, CandlestickChartPlot},
    format::NumberFormat,
    motion::now,
    prelude::*,
};
use gpui::{Context, Task};
use std::{rc::Rc, time::Duration};

const STEP: usize = 300;
const START: usize = 12 * 3600;
const BEAT: f64 = 0.9;

struct Market {
    tick: usize,
    candles: Rc<[Candle]>,
    playing: Option<Task<()>>,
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
                if this.update(cx, |this, cx| this.step(cx)).is_err() {
                    break;
                }
            }
        }));
    }

    /// Folds a simulated trade into the live candle. Every eighth beat opens a new one.
    fn step(&mut self, cx: &mut Context<Self>) {
        self.tick += 1;
        let tick = self.tick as f64;
        let mut candles = self.candles.to_vec();
        if let Some(last) = candles.last_mut() {
            let drift = (tick * 1.7).sin() * 0.0012 + (tick * 0.6).cos() * 0.0006;
            let price = last.close * (1. + drift);
            last.close = price;
            last.high = last.high.max(price);
            last.low = last.low.min(price);
            last.volume += 12. + tick.sin().abs() * 30.;
            if self.tick.is_multiple_of(8) {
                candles.remove(0);
                let opened = START + (47 + self.tick / 8) * STEP;
                candles.push(candle(opened, [price; 4], 0.));
            }
        }
        self.candles = candles.into();
        cx.notify();
    }
}

fn candle(seconds: usize, [open, high, low, close]: [f64; 4], volume: f64) -> Candle {
    Candle {
        id: seconds.to_string().into(),
        label: format!("{:02}:{:02}", seconds / 3600 % 24, seconds % 3600 / 60).into(),
        open,
        high,
        low,
        close,
        volume,
    }
}

/// Illustrative.
fn seed_candles() -> Rc<[Candle]> {
    let mut close = 2380.;
    (0..48)
        .map(|index| {
            let (open, i) = (close, index as f64);
            close = open * (1. + (i * 0.7).sin() * 0.004 + (i * 0.23).cos() * 0.003);
            let reach = (close - open).abs() * 0.6 + 1.5 + (i * 1.9).sin().abs() * 3.;
            let high = open.max(close) + reach * (i * 1.3).cos().abs();
            let low = open.min(close) - reach * (i * 0.9).sin().abs();
            let volume = 120. + (i * 0.6).sin().abs() * 420.;
            candle(START + index * STEP, [open, high, low, close], volume)
        })
        .collect()
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let market = window.use_keyed_state("market", cx, |_, cx| {
        let mut market = Market {
            tick: 0,
            candles: seed_candles(),
            playing: None,
        };
        market.play(cx);
        market
    });
    let (candles, playing) = {
        let market = market.read(cx);
        (market.candles.clone(), market.playing.is_some())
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
    let step = button("step", "Step").on_click(move |_, _, cx| {
        market.update(cx, |market, cx| {
            market.playing = None;
            market.step(cx);
        })
    });
    div()
        .w_full()
        .max_w(px(768.))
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
                        .child(text("ETH / USD · 5m"))
                        .child(
                            div()
                                .rounded_full()
                                .border_1()
                                .border_color(theme.border)
                                .px_2()
                                .py_0p5()
                                .type_px(11., 11. * 20. / 14.)
                                .font_weight(gpui::FontWeight::NORMAL)
                                .text_color(theme.muted_foreground)
                                .child(text("SIMULATED").tracking(0.05)),
                        ),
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
        .child(
            CandlestickChart::new("eth", candles.clone())
                .last_price(candles.last().map(|candle| candle.close))
                .label("Simulated ETH / USD, 5 minute candles")
                .format_price(|value| NumberFormat::new().decimals(2).format(value))
                .child(CandlestickChartLegend::new())
                .child(CandlestickChartPlot::new().height(px(320.)).mt_4()),
        )
        .into_any_element()
}

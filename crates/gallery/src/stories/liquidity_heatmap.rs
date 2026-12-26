use beui::{
    button::{Button, ButtonSize, ButtonVariant},
    format::{round, to_fixed},
    liquidity_heatmap::{LiquidityHeatmap, LiquiditySnapshot},
    prelude::*,
};
use std::rc::Rc;

/// Illustrative.
fn snapshots(phase: f64) -> Rc<[LiquiditySnapshot]> {
    let snapshot = |minute: u32| {
        let time = f64::from(minute);
        let price = 245.5 + (time * 0.27 + phase * 0.4).sin() * 1.2 + time * 0.035;
        let level = |row: u32| {
            let row = f64::from(row);
            let near = |distance: f64, width: f64| (-distance.powi(2) / width).exp();
            let shelf = near(row - 4. - (time * 0.18 + phase).sin() * 0.7, 0.8)
                + near(row - 13. + (time * 0.15 + phase).cos() * 0.8, 1.2);
            let noise = ((row * 12.9 + time * 7.3 + phase * 2.1).sin() + 1.) / 2.;
            let most = 1500. + (time * 0.3 + phase).sin() * 450.;
            (250. - row * 0.5, round(90. + noise * 350. + shelf * most))
        };
        let label = format!("14:{:02}", minute * 2);
        LiquiditySnapshot::new(minute.to_string(), label, (0..18).map(level)).price(price)
    };
    (0..24).map(snapshot).collect()
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let state = window.use_keyed_state("depth", cx, |_, _| (0., snapshots(0.)));
    let depth = state.read(cx).1.clone();
    let quiet = |line: &'static str| div().text_color(theme.muted_foreground).child(text(line));
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap_6()
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_4()
                .child(
                    div()
                        .child(
                            div()
                                .font_family(beui::font::DISPLAY)
                                .type_sm()
                                .medium()
                                .child(text("Where liquidity rests")),
                        )
                        .child(quiet("SOL / USD · Simulated depth").mt_1().type_xs()),
                )
                .child(
                    Button::new("resimulate")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .gap_2()
                        .child(lucide::REFRESH_CW.size_3p5())
                        .label("Resimulate")
                        .on_click(move |_, _, cx| {
                            state.update(cx, |(phase, depth), cx| {
                                *phase += 1.;
                                *depth = snapshots(*phase);
                                cx.notify();
                            })
                        }),
                ),
        )
        .child(
            LiquidityHeatmap::new("depth", depth)
                .max_size(2400.)
                .unit("SOL")
                .format_price(|price| format!("${}", to_fixed(price, 2))),
        )
        .child(
            quiet("Brighter bands hold more liquidity · White line tracks price")
                .text_center()
                .type_ratio(11.),
        )
        .into_any_element()
}

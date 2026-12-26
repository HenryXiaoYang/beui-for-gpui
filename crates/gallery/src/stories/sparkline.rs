use beui::{
    button::{Button, ButtonSize, ButtonVariant},
    format::{NumberFormat, to_fixed},
    prelude::*,
    sparkline::{Sparkline, SparklineVariant},
};
use jiff::{Span, civil::date};

/// How many of the 60 samples show.
const WINDOW: usize = 30;

fn walk(seed: u64, start: f64, drift: f64, noise: f64) -> Vec<f64> {
    let (mut state, mut value) = (seed, start);
    let step = |_| {
        state = state * 16807 % 2147483647;
        value = (value + drift + (state as f64 / 2147483647. - 0.5) * noise).max(0.);
        (value * 100.).round() / 100.
    };
    (0..WINDOW * 2).map(step).collect()
}

fn money(value: f64) -> String {
    format!("${}K", to_fixed(value, 1))
}

fn whole(value: f64) -> String {
    NumberFormat::new().format(value.round())
}

fn percent(value: f64) -> String {
    format!("{}%", to_fixed(value, 2))
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let offset = window.use_keyed_state("offset", cx, |_, _| 0usize);
    let first = *offset.read(cx);
    let shown = |values: Vec<f64>| values[first..first + WINDOW].to_vec();
    let days: Vec<String> = (first..first + WINDOW)
        .map(|day| {
            let day = date(2026, 9, 1).saturating_add(Span::new().days(day as i64));
            day.strftime("%b %-d").to_string()
        })
        .collect();
    let users = shown(walk(49, 1800., 4., 160.));
    type Write = fn(f64) -> String;
    let cards: [(&str, Vec<f64>, u32, Write); 3] = [
        ("Revenue", shown(walk(14, 42., 0.6, 7.)), 0x2563eb, money),
        ("Active users", users.clone(), 0x0d9488, whole),
        (
            "Error rate",
            shown(walk(49, 2.4, -0.03, 0.5)),
            0xe11d48,
            percent,
        ),
    ];
    let cards = cards.map(|(title, data, color, write)| {
        let last = write(data.last().copied().unwrap_or(0.));
        let line = Sparkline::new(title, format!("{title}, last 30 days"), data)
            .labels(days.clone())
            .variant(SparklineVariant::Area)
            .color(rgb(color))
            .height(px(40.))
            .show_delta()
            .format_value(write);
        // Fewer errors is good news.
        let line = if title == "Error rate" {
            line.invert_delta()
        } else {
            line
        };
        div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_3()
            .rounded_2xl()
            .border_1()
            .border_color(theme.border)
            .bg(theme.card)
            .p_4()
            .child(
                div()
                    .h_5()
                    .flex()
                    .justify_between()
                    .gap_2()
                    .child(
                        // On the baseline of the value.
                        div()
                            .pt(px(3.))
                            .type_xs()
                            .text_color(theme.muted_foreground)
                            .child(text(title)),
                    )
                    .child(div().mono().type_sm().medium().child(text(last).tabular())),
            )
            // In beUI it is inline, and the line of text it is in reaches further down.
            .child(div().pb(px(6.5)).child(line))
    });
    let wide = window.viewport_size().width >= px(640.);
    div()
        .w_full()
        .max_w(px(768.))
        .flex()
        .flex_col()
        .gap_6()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    div()
                        .type_sm()
                        .text_color(theme.muted_foreground)
                        .child(text("Last 30 days, demo data")),
                )
                .child(
                    Button::new("add")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .label("Add sample")
                        .disabled(first >= WINDOW)
                        .on_click(move |_, _, cx| {
                            offset.update(cx, |offset, cx| {
                                *offset = (*offset + 1).min(WINDOW);
                                cx.notify();
                            });
                        }),
                ),
        )
        .child(
            div()
                .grid()
                .when(wide, |this| this.grid_cols(3))
                .gap_3()
                .children(cards),
        )
        .child(
            div()
                .rounded_2xl()
                .border_1()
                .border_color(theme.border)
                .bg(theme.card)
                .p_4()
                .pb(px(22.5))
                .child(
                    div()
                        .mb_3()
                        .type_xs()
                        .text_color(theme.muted_foreground)
                        .child(text("Interactive: hover, drag or use the arrow keys")),
                )
                .child(
                    Sparkline::new("interactive", "Active users, last 30 days", users)
                        .labels(days)
                        .color(rgb(0x0d9488))
                        .height(px(48.))
                        .stroke_width(2.)
                        .interactive()
                        .format_value(whole),
                ),
        )
        .into_any_element()
}

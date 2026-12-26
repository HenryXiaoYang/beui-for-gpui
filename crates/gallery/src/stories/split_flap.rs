use beui::{prelude::*, split_flap::SplitFlap};
use std::time::Duration;

type Departure = [&'static str; 3];

const BOARDS: [[Departure; 4]; 3] = [
    [
        ["08:15", "LISBON", "BOARDING"],
        ["08:40", "OSLO", "ON TIME"],
        ["09:05", "KYOTO", "DELAYED"],
        ["09:30", "DENVER", "ON TIME"],
    ],
    [
        ["08:40", "OSLO", "BOARDING"],
        ["09:05", "KYOTO", "DELAYED"],
        ["09:30", "DENVER", "ON TIME"],
        ["09:55", "NAIROBI", "ON TIME"],
    ],
    [
        ["09:05", "KYOTO", "GATE 12"],
        ["09:30", "DENVER", "BOARDING"],
        ["09:55", "NAIROBI", "ON TIME"],
        ["10:20", "SANTIAGO", "CANCELED"],
    ],
];

const COLUMNS: [(&str, usize); 3] = [("Time", 5), ("Destination", 8), ("Status", 8)];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    let board = window.use_keyed_state("board", cx, |_, cx| {
        cx.spawn(async move |board, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(4500))
                    .await;
                let next = board.update(cx, |board, cx| {
                    *board = (*board + 1) % BOARDS.len();
                    cx.notify();
                });
                if next.is_err() {
                    break;
                }
            }
        })
        .detach();
        0
    });
    let rows = BOARDS[*board.read(cx)];
    let column = |(column, (label, length)): (usize, (&'static str, usize))| {
        div()
            .flex()
            .flex_col()
            .gap(px(18. * 0.3))
            .child(
                div()
                    .pb_1()
                    .type_xs()
                    .medium()
                    .text_color(muted)
                    .child(text(label)),
            )
            .children(rows.into_iter().enumerate().map(|(row, departure)| {
                SplitFlap::new((label, row), departure[column])
                    .length(length)
                    .initial_value("")
                    .delay(Duration::from_secs_f32(row as f32 * 0.12))
            }))
    };
    div()
        .flex()
        .gap(px(18. * 0.6))
        .type_lg()
        .children(COLUMNS.into_iter().enumerate().map(column))
        .into_any_element()
}

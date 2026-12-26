use beui::{
    animated_badge::{AnimatedBadge, AnimatedBadgeSize, AnimatedBadgeStatus},
    prelude::*,
};
use std::time::Duration;

const STATES: [(AnimatedBadgeStatus, &str); 4] = [
    (AnimatedBadgeStatus::Loading, "Syncing"),
    (AnimatedBadgeStatus::Success, "Synced"),
    (AnimatedBadgeStatus::Warning, "Review"),
    (AnimatedBadgeStatus::Danger, "Failed"),
];

const SMALL: [(AnimatedBadgeStatus, &str); 6] = [
    (AnimatedBadgeStatus::Neutral, "Queued"),
    (AnimatedBadgeStatus::Info, "Live"),
    (AnimatedBadgeStatus::Loading, "Indexing"),
    (AnimatedBadgeStatus::Success, "Verified"),
    (AnimatedBadgeStatus::Warning, "Pending"),
    (AnimatedBadgeStatus::Danger, "Blocked"),
];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let active = window.use_keyed_state("active", cx, |_, cx: &mut gpui::Context<usize>| {
        cx.spawn(async move |active, cx| {
            loop {
                let timer = cx.background_executor().timer(Duration::from_millis(1600));
                timer.await;
                let next = active.update(cx, |active, cx| {
                    *active = (*active + 1) % STATES.len();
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
    let (status, label) = STATES[*active.read(cx)];
    // `sm:grid-cols-3`
    let columns = if window.viewport_size().width >= px(640.) {
        3
    } else {
        2
    };
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_6()
        .child(
            div()
                .flex()
                .h_16()
                .items_center()
                .justify_center()
                .child(AnimatedBadge::new("sync").status(status).label(label)),
        )
        .child(
            div()
                .grid()
                .grid_cols(columns)
                .gap_2()
                .children(SMALL.map(|(status, label)| {
                    AnimatedBadge::new(label)
                        .status(status)
                        .size(AnimatedBadgeSize::Sm)
                        .label(label)
                })),
        )
        .into_any_element()
}

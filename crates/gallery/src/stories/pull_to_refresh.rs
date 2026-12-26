use beui::{Filter, prelude::*, pull_to_refresh::PullToRefresh};
use gpui::ScrollHandle;
use std::time::Duration;

const UPDATES: [(Icon, &str, &str, &str); 5] = [
    (
        lucide::GIT_PULL_REQUEST,
        "Motion review approved",
        "The pull request is ready to merge.",
        "4m",
    ),
    (
        lucide::MESSAGE_CIRCLE,
        "New component feedback",
        "The spring feels much closer to native now.",
        "18m",
    ),
    (
        lucide::CIRCLE_CHECK,
        "Registry checks passed",
        "All component files resolved successfully.",
        "31m",
    ),
    (
        lucide::BELL,
        "Preview deployed",
        "The latest build is ready to inspect.",
        "1h",
    ),
    (
        lucide::MESSAGE_CIRCLE,
        "Docs comment resolved",
        "The usage example now covers async refreshes.",
        "2h",
    ),
];
const LATEST: (Icon, &str, &str, &str) = (
    lucide::BELL,
    "You’re all caught up",
    "The activity feed was refreshed just now.",
    "now",
);
const HEADER: f32 = 73.;

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let count = window.use_keyed_state("count", cx, |_, _| 0);
    let scroll = window
        .use_keyed_state("scroll", cx, |_, _| ScrollHandle::new())
        .read(cx)
        .clone();
    let refreshed = *count.read(cx);

    let header = div()
        .size_full()
        .flex()
        .items_center()
        .justify_between()
        .border_b_1()
        .border_color(theme.border)
        .bg(alpha(theme.background, 0.9))
        .px_5()
        .py_4()
        .child(
            div()
                .child(
                    div()
                        .type_base()
                        .medium()
                        .text_color(theme.foreground)
                        .child(text("Activity")),
                )
                .child(
                    div()
                        .type_xs()
                        .text_color(theme.muted_foreground)
                        .child(text("Pull down to check for updates")),
                ),
        )
        .child(
            div()
                .flex_none()
                .rounded_full()
                .bg(theme.muted)
                .px_2p5()
                .py_1()
                .mono()
                .type_ratio(11.)
                .text_color(theme.muted_foreground)
                .child(text(if refreshed == 0 {
                    "live".into()
                } else {
                    format!("{refreshed} refreshed")
                })),
        );
    // `sticky top-0`: it comes after what scrolls under it.
    let header = div()
        .absolute()
        .left_0()
        .right_0()
        .top((-scroll.offset().y).max(px(0.)))
        .h(px(HEADER))
        .child(effect(header).backdrop(Filter::Blur(12.)));

    let updates: Vec<_> = (refreshed > 0)
        .then_some(LATEST)
        .into_iter()
        .chain(UPDATES)
        .collect();
    let last = updates.len() - 1;
    let articles = updates
        .into_iter()
        .enumerate()
        .map(|(nth, (icon, title, detail, time))| {
            div()
                .flex()
                .gap_3()
                .px_3()
                .py_4()
                .when(nth < last, |this| {
                    this.border_b_1().border_color(theme.border)
                })
                .child(
                    div()
                        .relative()
                        .size_9()
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .border_1()
                        .border_color(theme.border)
                        .bg(theme.card)
                        .text_color(theme.muted_foreground)
                        .child({
                            let black = alpha(gpui::black(), 0.1);
                            box_shadow(
                                px(18.),
                                [
                                    shadow(0., 1., 3., 0., black),
                                    shadow(0., 1., 2., -1., black),
                                ],
                            )
                            .border(1.)
                        })
                        .child(icon),
                )
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .child(
                            div()
                                .flex()
                                .items_start()
                                .justify_between()
                                .gap_3()
                                .child(
                                    div()
                                        .type_sm()
                                        .medium()
                                        .text_color(theme.foreground)
                                        .child(text(title)),
                                )
                                .child(
                                    div()
                                        .flex_none()
                                        .mono()
                                        .type_ratio(11.)
                                        .text_color(theme.muted_foreground)
                                        .child(text(time)),
                                ),
                        )
                        .child(
                            div()
                                .mt_1()
                                .type_px(12., 19.5)
                                .text_color(theme.muted_foreground)
                                .child(text(detail)),
                        ),
                )
        });
    let feed = PullToRefresh::new("feed")
        .aria_label("Activity feed")
        .track_scroll(&scroll)
        .h(px(480.))
        .on_refresh(move |_, cx| {
            let count = count.clone();
            cx.spawn(async move |cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(900))
                    .await;
                cx.update(|cx| {
                    count.update(cx, |count, cx| {
                        *count += 1;
                        cx.notify();
                    })
                });
                Ok::<_, ()>(())
            })
        })
        .child(div().h(px(HEADER)))
        .child(div().px_2().pb_3().children(articles))
        .child(header);

    let radius = px(24.);
    div()
        .flex()
        .min_h(px(544.))
        .w_full()
        .items_center()
        .justify_center()
        .p_4()
        .child(
            div()
                .relative()
                .w_full()
                .max_w(px(384.))
                .rounded(radius)
                .border_1()
                .border_color(theme.border)
                .bg(theme.background)
                .child(
                    box_shadow(
                        radius,
                        [shadow(0., 25., 50., -12., alpha(gpui::black(), 0.25))],
                    )
                    .border(1.),
                )
                // Inside the border.
                .child(effect(feed).rounded(px(23.)).clip()),
        )
        .into_any_element()
}

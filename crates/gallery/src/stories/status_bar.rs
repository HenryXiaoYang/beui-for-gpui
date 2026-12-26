use beui::{
    button::{Button, ButtonSize, ButtonVariant},
    prelude::*,
    status_bar::{
        StatusBar, StatusBarDatum, StatusBarLegend, StatusBarPlot, StatusBarStatus,
        StatusBarTooltip,
    },
};
use jiff::{ToSpan as _, civil::date};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let incident = window.use_keyed_state("incident", cx, |_, _| false);
    let replay = window.use_keyed_state("replay", cx, |_, _| 0usize);
    let (failing, run) = (*incident.read(cx), *replay.read(cx));
    let statuses = &StatusBarStatus::defaults(cx)[..3];
    let button = |id: &'static str, label: &'static str| {
        Button::new(id)
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .label(label)
    };
    let heading = |name: &'static str, status: &'static str| {
        div()
            .flex()
            .items_center()
            .justify_between()
            .type_sm()
            .child(div().medium().child(text(name)))
            .child(div().text_color(theme.muted_foreground).child(text(status)))
    };
    div()
        .w_full()
        .max_w(px(672.))
        .flex()
        .flex_col()
        .gap_6()
        // In beUI the margin of the last chart's hidden table.
        .pb_3()
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    div()
                        .type_sm()
                        .text_color(theme.muted_foreground)
                        .child(text("48 days of status")),
                )
                .child(
                    div()
                        .flex()
                        .gap_1()
                        .child(button("replay-button", "Replay").on_click(move |_, _, cx| {
                            replay.update(cx, |run, cx| {
                                *run += 1;
                                cx.notify();
                            })
                        }))
                        .child(
                            button(
                                "incident-button",
                                if failing {
                                    "Resolve incident"
                                } else {
                                    "Simulate incident"
                                },
                            )
                            .on_click(move |_, _, cx| {
                                incident.update(cx, |failing, cx| {
                                    *failing = !*failing;
                                    cx.notify();
                                })
                            }),
                        ),
                ),
        )
        .child(
            StatusBar::new(("api", run), history(true, failing))
                .statuses(statuses.to_vec())
                .aria_label("API status")
                .child(heading(
                    "API",
                    if failing { "Degraded" } else { "Operational" },
                ))
                .child(StatusBarPlot::new())
                .child(StatusBarTooltip::new()),
        )
        .child(
            StatusBar::new(("website", run), history(false, false))
                .statuses(statuses.to_vec())
                .aria_label("Website status")
                .border_t_1()
                .border_color(theme.border)
                .pt_6()
                .child(heading("Website", "Operational"))
                .child(StatusBarPlot::new())
                .child(StatusBarTooltip::new())
                .child(StatusBarLegend::new().pt_2()),
        )
        .into_any_element()
}

/// Illustrative. A period keeps its identity when the incident changes the last three.
fn history(slow: bool, failing: bool) -> impl Iterator<Item = StatusBarDatum> {
    (0..48).map(move |i| {
        let day = date(2026, 8, 21) + i64::from(i).days();
        let (status, description) = match i {
            46 if failing => ("outage", "Requests failed for 4 minutes."),
            45.. if failing => ("degraded", "Elevated response times."),
            8 if slow => ("degraded", "Elevated response times for 12 minutes."),
            _ => ("operational", "All checks passed."),
        };
        let label = day.strftime("%b %-d").to_string();
        StatusBarDatum::new(day.to_string(), label, status).description(description)
    })
}

use beui::{
    expandable_tabs::{ExpandableTabs, ExpandableTabsItem},
    prelude::*,
};

type Row = (&'static str, Icon);

const TABS: [(&str, &str, Icon, &[Row]); 5] = [
    (
        "launch",
        "Launch",
        lucide::ROCKET,
        &[
            ("Release Brief", lucide::FILE_TEXT),
            ("Launch Checklist", lucide::CLIPBOARD_CHECK),
            ("Campaign Notes", lucide::MEGAPHONE),
            ("Rollout Calendar", lucide::CALENDAR_CLOCK),
            ("Ship Build", lucide::CLOUD_UPLOAD),
        ],
    ),
    (
        "inbox",
        "Inbox",
        lucide::INBOX,
        &[
            ("Client Feedback", lucide::MESSAGE_CIRCLE),
            ("Team Requests", lucide::USERS),
            ("Approval Notes", lucide::BADGE_CHECK),
        ],
    ),
    (
        "flows",
        "Flows",
        lucide::WORKFLOW,
        &[
            ("Trigger Map", lucide::GIT_BRANCH),
            ("Webhook Runs", lucide::WEBHOOK),
            ("Retry Queue", lucide::REFRESH_CW),
        ],
    ),
    (
        "assets",
        "Assets",
        lucide::PACKAGE_OPEN,
        &[
            ("Brand Kit", lucide::SWATCH_BOOK),
            ("Mockup Library", lucide::IMAGES),
            ("Design Tokens", lucide::BRUSH),
            ("Export Queue", lucide::CLOUD_UPLOAD),
        ],
    ),
    (
        "status",
        "Status",
        lucide::CHART_SPLINE,
        &[
            ("Activation", lucide::GAUGE),
            ("Conversion", lucide::CHART_SPLINE),
            ("Incidents", lucide::SIREN),
        ],
    ),
];

fn menu(rows: &'static [Row], window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let rows = rows.iter().map(|(label, icon)| {
        window.with_id(*label, |window| {
            let pointer = pointer("pointer", window, cx);
            let muted = if pointer.hovered { 1. } else { 0. };
            let muted = animated("muted", muted, Transition::CSS, window, cx);
            let row = div()
                .id(*label)
                .flex()
                .h_8()
                .w_full()
                .items_center()
                .gap_3()
                .rounded_full()
                .px_3()
                .type_sm()
                .medium()
                .bg(alpha(theme.muted, muted))
                .tab_index(0)
                .role(gpui::Role::Button)
                .aria_label(*label)
                .child(icon.size_4().text_color(theme.muted_foreground))
                .child(div().flex_1().child(text(*label)))
                .child(
                    lucide::CHEVRON_RIGHT
                        .size_4()
                        .text_color(theme.muted_foreground),
                );
            pointer.track(row)
        })
    });
    div().flex().flex_col().gap_0p5().w(px(274.)).children(rows)
}

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    let mut tabs = ExpandableTabs::new("tabs");
    for (id, label, icon, rows) in TABS {
        tabs = tabs.item(
            ExpandableTabsItem::new(id, label)
                .icon(icon)
                .content(move |window, cx| menu(rows, window, cx)),
        );
    }
    div()
        .flex()
        .min_h(px(352.))
        .w_full()
        .items_end()
        .justify_center()
        .child(tabs)
        .into_any_element()
}

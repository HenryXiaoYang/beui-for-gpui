use beui::{bouncy_accordion::*, prelude::*};

const ITEMS: [(&str, &str, &str, Icon); 6] = [
    (
        "brief",
        "Release Brief",
        "Collect launch notes, owners, and risks in one compact handoff before the release window opens.",
        lucide::FILE_TEXT,
    ),
    (
        "launch",
        "Launch Checklist",
        "Verify copy, links, analytics, rollback steps, and final approvals without leaving the queue.",
        lucide::SHIELD_CHECK,
    ),
    (
        "campaign",
        "Campaign Notes",
        "Keep channel-specific notes close to the task while preserving a calm collapsed list.",
        lucide::RADIO_TOWER,
    ),
    (
        "calendar",
        "Rollout Calendar",
        "Plan announcements, staging checks, reminders, and quiet periods around the same timeline.",
        lucide::CALENDAR_CLOCK,
    ),
    (
        "ship",
        "Ship Build",
        "Track the current artifact, deploy status, and final sign-off before marking the release complete.",
        lucide::PACKAGE_CHECK,
    ),
    (
        "archive",
        "Archive Assets",
        "Move final copy, images, and source files into the campaign folder once the rollout is done.",
        lucide::FOLDER_KANBAN,
    ),
];

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    let items = ITEMS.map(|(id, title, description, icon)| {
        BouncyAccordionItem::new(id, title)
            .description(text(description))
            .icon(icon)
    });
    div()
        .flex()
        .min_h_96()
        .w_full()
        .items_center()
        .justify_center()
        .child(
            div().w_full().max_w(px(384.)).h(px(480.)).child(
                BouncyAccordion::new("accordion")
                    .items(items)
                    .default_value(Some("calendar".into())),
            ),
        )
        .into_any_element()
}

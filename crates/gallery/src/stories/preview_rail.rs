use beui::{
    prelude::*,
    preview_rail::{PreviewRail, PreviewRailItem},
};
use gpui::Axis;

const ITEMS: [(&str, &str, &str); 14] = [
    (
        "dashboard",
        "Dashboard",
        "Return to your workspace overview and recent activity.",
    ),
    (
        "components",
        "Components",
        "Browse motion primitives for React and Next.js.",
    ),
    (
        "blocks",
        "Blocks",
        "Explore composed, product-ready interface blocks.",
    ),
    (
        "playground",
        "Playground",
        "Tune motion values and preview behavior live.",
    ),
    (
        "docs",
        "Documentation",
        "Read installation, usage, and API reference notes.",
    ),
    (
        "changelog",
        "Changelog",
        "Review newly launched components and improvements.",
    ),
    (
        "sponsors",
        "Sponsors",
        "Support continued development of the open-source library.",
    ),
    (
        "pro",
        "beUI Pro",
        "Get premium components and lifetime access.",
    ),
    (
        "examples",
        "Examples",
        "See components composed in practical interface patterns.",
    ),
    (
        "templates",
        "Templates",
        "Start from polished layouts built with beUI components.",
    ),
    (
        "guides",
        "Guides",
        "Learn how to combine motion primitives effectively.",
    ),
    (
        "community",
        "Community",
        "Discover what other builders are creating with beUI.",
    ),
    (
        "github",
        "GitHub",
        "View the source, report issues, and contribute improvements.",
    ),
    (
        "about",
        "About",
        "Learn more about the ideas and people behind beUI.",
    ),
];

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    let rail = |id: &'static str| {
        PreviewRail::new(id)
            .items(ITEMS.map(|(id, label, description)| {
                PreviewRailItem::new(id, label)
                    .description(description)
                    .href(format!("#{id}"))
            }))
            .default_active_id("docs")
            // The addresses lead nowhere outside of beUI's page.
            .on_item_select(|_, _, _| {})
            .mx_auto()
            .w_full()
            .max_w(px(672.))
    };
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap_8()
        .child(rail("vertical").h(px(360.)))
        .child(rail("horizontal").orientation(Axis::Horizontal).h(px(280.)))
        .into_any_element()
}

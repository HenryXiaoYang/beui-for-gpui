use beui::{
    prelude::*,
    tabs::{Tab, Tabs, TabsIcons, TabsVariant},
    text::tracking,
};

pub fn story(_: &mut Window, cx: &mut App) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    let panel = |content: &'static str| div().type_sm().text_color(muted).child(text(content));
    let section = |title: &'static str, tabs: Tabs| {
        let title = text(title.to_uppercase()).tracking(tracking::WIDER);
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .type_ratio(11.)
                    .medium()
                    .text_color(muted)
                    .child(title),
            )
            .child(tabs)
    };
    let labels = [
        "Overview",
        "Activity",
        "Analytics",
        "Members",
        "Billing",
        "Settings",
    ];
    let mut overflow = Tabs::new("overflow")
        .sound(true)
        .default_value("Overview")
        .w_full()
        .max_w(px(320.));
    for label in labels {
        overflow = overflow.tab(Tab::new(label, label));
    }
    div()
        .flex()
        .flex_col()
        .w_full()
        .max_w(px(448.))
        .gap_8()
        .child(section(
            "Pill",
            Tabs::new("pill")
                .sound(true)
                .default_value("overview")
                .tab(Tab::new("overview", "Overview"))
                .tab(Tab::new("activity", "Activity"))
                .tab(Tab::new("settings", "Settings"))
                .content("overview", panel("High-level summary."))
                .content("activity", panel("Recent events."))
                .content("settings", panel("Preferences.")),
        ))
        .child(section("Overflow", overflow))
        .child(section(
            "Segment",
            Tabs::new("segment")
                .sound(true)
                .default_value("day")
                .variant(TabsVariant::Segment)
                .tab(Tab::new("day", "Day"))
                .tab(Tab::new("week", "Week"))
                .tab(Tab::new("month", "Month")),
        ))
        .child(section(
            "Icon on selected",
            Tabs::new("icons")
                .sound(true)
                .default_value("home")
                .icons(TabsIcons::Selected)
                .tab(Tab::new("home", "Home").icon(|| lucide::HOUSE.size_3p5()))
                .tab(Tab::new("stats", "Stats").icon(|| lucide::CHART_COLUMN.size_3p5()))
                .tab(Tab::new("alerts", "Alerts").icon(|| lucide::BELL.size_3p5())),
        ))
        .child(section(
            "Underline",
            Tabs::new("underline")
                .sound(true)
                .default_value("all")
                .variant(TabsVariant::Underline)
                .tab(Tab::new("all", "All"))
                .tab(Tab::new("open", "Open"))
                .tab(Tab::new("closed", "Closed")),
        ))
        .into_any_element()
}

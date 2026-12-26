use beui::{multi_select::*, palette, prelude::*};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    let select = MultiSelect::new("teams")
        .default_value(["design", "engineering"])
        .placeholder("Choose teams")
        .aria_label("Search teams")
        .list_label("Teams")
        .empty("No teams found.")
        .entry(
            MultiSelectGroup::new()
                .entry(MultiSelectLabel::new("Product teams"))
                .entry(option("design", "Design", palette::ROSE_500))
                .entry(option("engineering", "Engineering", palette::SKY_500))
                .entry(option("product", "Product", palette::AMBER_500))
                .entry(option("research", "Research", palette::CYAN_500)),
        )
        .entry(
            MultiSelectGroup::new()
                .entry(MultiSelectLabel::new("Business teams"))
                .entry(option("marketing", "Marketing", palette::EMERALD_500))
                .entry(option("operations", "Operations", palette::SLATE_500)),
        );
    div()
        .flex()
        .min_h(px(420.))
        .w_full()
        .items_start()
        .justify_center()
        .px_4()
        .pt_24()
        .child(div().w_full().max_w(px(384.)).child(select))
        .into_any_element()
}

fn option(value: &'static str, label: &'static str, color: gpui::Rgba) -> MultiSelectItem {
    MultiSelectItem::new(value)
        .label(label)
        .content(move |_, _| {
            div()
                .flex()
                .items_center()
                .gap_2p5()
                .child(lucide::CIRCLE.px(10.).filled(color).text_color(color))
                .child(text(label))
        })
}

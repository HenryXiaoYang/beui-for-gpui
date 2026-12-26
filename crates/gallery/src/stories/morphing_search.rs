use beui::{
    morphing_search::{MorphingSearch, MorphingSearchItem},
    prelude::*,
};

fn items() -> [MorphingSearchItem; 5] {
    [
        MorphingSearchItem::new("project-folder", "Project Folder")
            .description("Block · Files and previews")
            .keywords(["files", "overlay"])
            .icon(lucide::FOLDER_OPEN),
        MorphingSearchItem::new("motion-components", "Motion components")
            .description("Collection · Interaction primitives")
            .keywords(["animation", "components"])
            .icon(lucide::BLOCKS),
        MorphingSearchItem::new("agent-interfaces", "Agent interfaces")
            .description("Collection · AI building blocks")
            .keywords(["ai", "chat"])
            .icon(lucide::BOT),
        MorphingSearchItem::new("installation", "Installation guide")
            .description("Documentation · Add your first component")
            .keywords(["setup", "shadcn"])
            .icon(lucide::BOOK_OPEN),
        MorphingSearchItem::new("design-tokens", "Design tokens")
            .description("Documentation · Color, type, and motion")
            .keywords(["theme", "styles"])
            .icon(lucide::PALETTE),
    ]
}

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .w_full()
        .max_w(px(352.))
        .items_center()
        .gap_3()
        .child(
            MorphingSearch::new("search")
                .items(items())
                .placeholder("Find components"),
        )
        .child(
            MorphingSearch::new("compact")
                .items(items())
                .placeholder("Find components")
                .shortcut("")
                .icon_only(true),
        )
        .into_any_element()
}

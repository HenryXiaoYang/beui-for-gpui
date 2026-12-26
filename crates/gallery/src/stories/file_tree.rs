use beui::{
    file_tree::{FileTree, FileTreeFile, FileTreeFolder},
    palette,
    prelude::*,
};
use gpui::Rgba;

pub fn story(_: &mut Window, cx: &mut App) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    let icon = |icon: Icon, color: Rgba| div().text_color(color).child(icon);
    let braces = || icon(lucide::BRACES, palette::SKY_500);
    let tree = FileTree::new("project")
        .default_value("file-tree")
        .default_expanded(["app", "components"])
        .aria_label("Project files")
        .child(
            FileTreeFolder::new("app", "app")
                .child(
                    FileTreeFolder::new("components", "components")
                        .child(FileTreeFile::new("file-tree", "file-tree.tsx").icon(braces()))
                        .child(FileTreeFile::new("button", "button.tsx").icon(braces())),
                )
                .child(
                    FileTreeFile::new("page", "page.tsx")
                        .icon(icon(lucide::FILE_CODE_CORNER, palette::SKY_500)),
                )
                .child(
                    FileTreeFile::new("styles", "globals.css")
                        .icon(icon(lucide::PALETTE, palette::PINK_500)),
                ),
        )
        .child(
            FileTreeFolder::new("public", "public")
                .child(FileTreeFile::new("logo", "logo.svg"))
                .child(FileTreeFile::new("grid", "grid.svg")),
        )
        .child(
            FileTreeFile::new("package", "package.json")
                .icon(icon(lucide::FILE_BRACES_CORNER, palette::AMBER_500)),
        )
        .child(
            FileTreeFile::new("readme", "README.md")
                .icon(div().text_color(muted).child(lucide::FILE_TEXT)),
        );
    div()
        .flex()
        .items_start()
        .justify_center()
        .min_h(px(420.))
        .w_full()
        .px_4()
        .pt_10()
        .child(div().w_full().max_w(px(320.)).p_2().child(tree))
        .into_any_element()
}

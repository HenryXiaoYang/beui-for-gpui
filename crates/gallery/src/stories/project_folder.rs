use beui::{
    palette,
    prelude::*,
    project_folder::{ProjectFolder, ProjectFolderPreview},
};
use gpui::{Rgba, black};

fn preview(id: &'static str, color: Rgba, mark: &'static str) -> ProjectFolderPreview {
    let line = || {
        div()
            .absolute()
            .left_3()
            .right_3()
            .h(px(1.))
            .bg(alpha(black(), 0.1))
    };
    ProjectFolderPreview::new(id, move |_, _| {
        div()
            .relative()
            .size_full()
            .bg(color)
            .child(
                div()
                    .absolute()
                    .left_3()
                    .top_3()
                    .h_2()
                    .w_8()
                    .rounded_full()
                    .bg(alpha(black(), 0.15)),
            )
            .child(line().top_8())
            .child(line().top_11())
            .child(
                div()
                    .absolute()
                    .bottom_3()
                    .right_3()
                    .type_sm()
                    .medium()
                    .text_color(alpha(black(), 0.5))
                    .child(text(mark)),
            )
    })
}

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    let folder = ProjectFolder::new("folder", "Brand direction")
        .description("Updated recently")
        .count(5)
        .previews([
            preview("moss", palette::EMERALD_200, "A"),
            preview("clay", palette::ORANGE_200, "B"),
            preview("sky", palette::SKY_200, "C"),
            preview("rose", palette::ROSE_200, "D"),
            preview("sand", palette::AMBER_100, "E"),
        ])
        .on_click(|_, _| {});
    let archive = ProjectFolder::new("archive", "Archived material from the first exhibition")
        .description("Nobody has touched it for years")
        .previews([ProjectFolderPreview::new("sheet", |_, _| {
            div().size_full().bg(palette::SKY_200)
        })])
        .item_label("sheet")
        .h_48()
        .w(px(208.))
        .disabled(true);
    let preview = div()
        .flex()
        .min_h(px(320.))
        .w_full()
        .items_center()
        .justify_center()
        .px_6()
        .py_10()
        .child(folder);
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(preview)
        .child(div().absolute().top_4().left_4().child(archive))
        .into_any_element()
}

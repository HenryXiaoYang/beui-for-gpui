use beui::{font, palette, prelude::*, sortable_stack::SortableList, text::tracking};

#[derive(Clone)]
struct Task {
    id: &'static str,
    title: &'static str,
    detail: &'static str,
    icon: Icon,
    tint: gpui::Rgba,
    color: gpui::Rgba,
}

fn tasks(dark: bool) -> [Task; 4] {
    let task = |id, title, detail, icon, [light, tint, bright]: [gpui::Rgba; 3]| Task {
        id,
        title,
        detail,
        icon,
        tint,
        color: if dark { bright } else { light },
    };
    use palette::*;
    [
        task(
            "research",
            "Collect references",
            "Find the right direction",
            lucide::FILE_TEXT,
            [AMBER_600, AMBER_500, AMBER_400],
        ),
        task(
            "design",
            "Explore the visual system",
            "Type, color, and composition",
            lucide::PALETTE,
            [ROSE_600, ROSE_500, ROSE_400],
        ),
        task(
            "build",
            "Build the first prototype",
            "Make the interaction tangible",
            lucide::LAYERS,
            [BLUE_600, BLUE_500, BLUE_400],
        ),
        task(
            "ship",
            "Ship something useful",
            "Polish the details and release",
            lucide::ROCKET,
            [EMERALD_600, EMERALD_500, EMERALD_400],
        ),
    ]
}

pub fn story(_: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let heading = div()
        .child(
            div()
                .mb_1()
                .type_ratio(11.)
                .medium()
                .text_color(theme.muted_foreground)
                .child(text("IN THE STUDIO").tracking(0.18)),
        )
        .child(
            div()
                .font_family(font::DISPLAY)
                .type_lg()
                .medium()
                .child(text("Make room for what matters.").tracking(tracking::TIGHT)),
        );
    let count = div()
        .flex_none()
        .type_xs()
        .text_color(theme.muted_foreground)
        .child(text("04 tasks").tabular());
    let list = SortableList::new("tasks", |task: &Task| task.id, |task| task.title)
        .default_items(tasks(theme.dark))
        .aria_label("Studio priorities")
        .content(move |list, _, _| {
            let rows = list.items().iter().enumerate().map(|(index, task)| {
                list.item(task.id)
                    .child(list.handle(task.id))
                    .child(div().min_w_0().flex_1().child(row(task, index, &theme)))
            });
            div()
                .child(list.group().items(rows))
                .child(list.undo_button())
        });
    let preview = div()
        .w_full()
        .max_w(px(448.))
        .child(
            div()
                .mb_5()
                .flex()
                .items_end()
                .justify_between()
                .gap_4()
                .px_1()
                .child(heading)
                .child(count),
        )
        .child(list);
    // Disabled, and put together by the list itself.
    let locked = SortableList::new("locked", |id: &&str| *id, |_| "Locked")
        .default_items(["locked"])
        .render_item(|_, _, _, _| div().type_sm().child(text("Locked")))
        .show_undo(false)
        .disabled(true);
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(preview)
        .child(
            div()
                .absolute()
                .bottom_2()
                .left_4()
                .w(px(240.))
                .child(locked),
        )
        .into_any_element()
}

fn row(task: &Task, index: usize, theme: &beui::Theme) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_3()
        .child(
            div()
                .flex()
                .flex_none()
                .size_10()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(alpha(task.tint, 0.1))
                .text_color(task.color)
                .child(task.icon.px(18.)),
        )
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(div().type_sm().medium().child(text(task.title)))
                .child(
                    div()
                        .mt_0p5()
                        .type_xs()
                        .text_color(theme.muted_foreground)
                        .child(text(task.detail)),
                ),
        )
        .child(
            div()
                .type_ratio(11.)
                .text_color(theme.muted_foreground)
                .child(text(format!("{:02}", index + 1)).tabular()),
        )
        .child(
            div()
                .flex()
                .text_color(theme.border)
                .child(lucide::CIRCLE.px(14.)),
        )
}

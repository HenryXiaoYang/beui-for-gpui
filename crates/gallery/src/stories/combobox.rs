use beui::{combobox::*, palette, prelude::*};

struct Workspace {
    value: &'static str,
    label: &'static str,
    detail: &'static str,
    group: &'static str,
    icon: Icon,
    /// Tailwind's 400, 700 and 300.
    colors: [gpui::Rgba; 3],
}

const GROUPS: [&str; 2] = ["Recent", "Workspaces"];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let value = window.use_keyed_state("value", cx, |_, _| SharedString::from("studio"));
    let combobox = Combobox::new("workspace")
        .sound(true)
        .value(Some(value.read(cx).clone()))
        .on_change(move |picked, _, cx| value.write(cx, picked.clone()))
        .aria_label("Search workspaces")
        .placeholder("Search workspaces…")
        .list_label("Workspaces")
        .empty("No workspaces found.")
        .h_12()
        .px_2p5()
        .panel_style(|panel| panel.w_72())
        .entries(GROUPS.into_iter().enumerate().map(|(nth, group)| {
            ComboboxGroup::new()
                .entries((nth > 0).then(ComboboxSeparator::new))
                .entry(ComboboxLabel::new(group))
                .entries(
                    workspaces()
                        .into_iter()
                        .filter(|workspace| workspace.group == group)
                        .map(option),
                )
        }));
    let preview = div()
        .w_full()
        .max_w(px(288.))
        .child(
            div()
                .mb_2()
                .type_xs()
                .medium()
                .text_color(cx.theme().muted_foreground)
                .child(text("Workspace")),
        )
        .child(combobox);
    let cities =
        (0..150).map(|nth| ComboboxItem::new(format!("City {}", nth + 1)).disabled(nth % 4 == 2));
    let long = Combobox::new("long")
        .default_value("City 2")
        .entries(cities);
    let disabled = Combobox::new("disabled")
        .disabled(true)
        .default_value("City 2")
        .entry(ComboboxItem::new("City 2"));
    div()
        .relative()
        .flex()
        .size_full()
        .items_center()
        .justify_center()
        .child(preview)
        .child(div().absolute().bottom_4().left_4().w(px(240.)).child(long))
        .child(
            div()
                .absolute()
                .top_4()
                .right_4()
                .w(px(240.))
                .child(disabled),
        )
        .into_any_element()
}

fn option(workspace: Workspace) -> ComboboxItem {
    ComboboxItem::new(workspace.value)
        .label(workspace.label)
        .keywords([workspace.detail, workspace.group])
        .py_2()
        .content(move |_, cx| {
            let theme = *cx.theme();
            let [mark, light, dark] = workspace.colors;
            div()
                .flex()
                .min_w_0()
                .items_center()
                .gap_2p5()
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .size_7()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .bg(alpha(mark, 0.2))
                        .text_color(if theme.dark { dark } else { light })
                        .child(workspace.icon.size_3p5()),
                )
                .child(
                    div()
                        .min_w_0()
                        .child(
                            div()
                                .medium()
                                .text_color(theme.foreground)
                                .child(text(workspace.label).truncate()),
                        )
                        .child(
                            div()
                                .type_xs()
                                .text_color(theme.muted_foreground)
                                .child(text(workspace.detail).truncate()),
                        ),
                )
        })
}

fn workspaces() -> [Workspace; 4] {
    use palette::*;
    [
        Workspace {
            value: "studio",
            label: "Design studio",
            detail: "12 projects",
            group: "Recent",
            icon: lucide::COMPONENT,
            colors: [AMBER_400, AMBER_700, AMBER_300],
        },
        Workspace {
            value: "product",
            label: "Product team",
            detail: "8 projects",
            group: "Recent",
            icon: lucide::LAYERS,
            colors: [SKY_400, SKY_700, SKY_300],
        },
        Workspace {
            value: "playground",
            label: "Playground",
            detail: "24 experiments",
            group: "Workspaces",
            icon: lucide::BLOCKS,
            colors: [EMERALD_400, EMERALD_700, EMERALD_300],
        },
        Workspace {
            value: "archive",
            label: "Component archive",
            detail: "41 components",
            group: "Workspaces",
            icon: lucide::BOX,
            colors: [ROSE_400, ROSE_700, ROSE_300],
        },
    ]
}

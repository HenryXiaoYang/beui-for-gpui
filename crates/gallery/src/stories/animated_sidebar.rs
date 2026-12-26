use beui::{
    animated_sidebar::{
        AnimatedSidebar, AnimatedSidebarClose, AnimatedSidebarContent, AnimatedSidebarFooter,
        AnimatedSidebarGroup, AnimatedSidebarGroupContent, AnimatedSidebarGroupLabel,
        AnimatedSidebarHeader, AnimatedSidebarInset, AnimatedSidebarMenu,
        AnimatedSidebarMenuButton, AnimatedSidebarMenuItem, AnimatedSidebarMenuSub,
        AnimatedSidebarMenuSubButton, AnimatedSidebarProvider, AnimatedSidebarRail,
        AnimatedSidebarTrigger, with_animated_sidebar,
    },
    font,
    prelude::*,
    text::tracking,
};
use gpui::{Entity, Role};

const DESTINATIONS: [(&str, Icon, &[&str]); 7] = [
    (
        "People",
        lucide::CIRCLE_USER_ROUND,
        &["All people", "Recent activity", "Segments"],
    ),
    ("Companies", lucide::BUILDING_2, &[]),
    (
        "Opportunities",
        lucide::TARGET,
        &["Pipeline", "Forecast", "Closed deals"],
    ),
    ("Tasks", lucide::LIST_TODO, &[]),
    ("Notes", lucide::NOTEBOOK_TABS, &[]),
    (
        "Workflows",
        lucide::WORKFLOW,
        &["Automations", "Runs", "Templates"],
    ),
    ("Dashboard", lucide::LAYOUT_GRID, &[]),
];

struct Workspace {
    active: &'static str,
    section: Option<&'static str>,
}

fn show(state: &Entity<Workspace>, page: &'static str) -> impl Fn(&mut Window, &mut App) + use<> {
    let state = state.clone();
    move |_, cx| {
        state.update(cx, |state, cx| {
            state.active = page;
            cx.notify();
        })
    }
}

fn header(muted: Hsla) -> impl IntoElement {
    with_animated_sidebar(move |sidebar, _, cx| {
        let theme = *cx.theme();
        let mark = div()
            .flex()
            .flex_none()
            .size_7()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(theme.muted)
            .text_color(theme.foreground)
            .child(lucide::COMMAND);
        let company = div()
            .id("company")
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap_2()
            .tab_index(0)
            .role(Role::Button)
            .aria_label("Acme Inc")
            .cursor_pointer()
            .child(
                div()
                    .min_w_0()
                    .type_sm()
                    .medium()
                    .text_color(theme.foreground)
                    .child(text("Acme Inc").truncate()),
            )
            .child(
                div()
                    .flex_none()
                    .text_color(muted)
                    .child(lucide::CHEVRONS_UP_DOWN.size_3p5()),
            );
        div()
            .flex()
            .min_h_11()
            .items_center()
            .gap_3()
            .overflow_hidden()
            .px_2()
            .child(mark)
            .when(!sidebar.is_collapsed(), |this| this.child(company))
            .when(sidebar.is_mobile(), |this| {
                let close = AnimatedSidebarClose::new("close").child(lucide::X);
                this.child(close.ml_auto().text_color(muted))
            })
    })
}

fn footer() -> impl IntoElement {
    with_animated_sidebar(|sidebar, window, cx| {
        let theme = *cx.theme();
        let pointer = pointer("account", window, cx);
        let ground = if pointer.hovered {
            theme.muted
        } else {
            gpui::transparent_black()
        };
        let ground = animated("account-ground", ground, Transition::CSS, window, cx);
        let portrait = div()
            .flex()
            .flex_none()
            .size_9()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(rgb(0xd5ff66))
            .type_xs()
            .medium()
            .text_color(rgb(0x172000))
            .child(text("AS"));
        let name = div()
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .type_sm()
                    .medium()
                    .text_color(theme.foreground)
                    .child(text("Ava Stone").truncate()),
            )
            .child(
                div()
                    .type_xs()
                    .text_color(theme.muted_foreground)
                    .child(text("ava@solace.app").truncate()),
            );
        pointer
            .track(div().id("account"))
            .flex()
            .min_h_11()
            .w_full()
            .items_center()
            .gap_3()
            .overflow_hidden()
            .rounded_full()
            .p_1()
            .bg(ground)
            .tab_index(0)
            .role(Role::Button)
            .aria_label("Ava Stone")
            .cursor_pointer()
            .child(portrait)
            .when(!sidebar.is_collapsed(), |this| {
                this.child(name).child(
                    div()
                        .flex_none()
                        .text_color(theme.muted_foreground)
                        .child(lucide::CHEVRON_RIGHT),
                )
            })
    })
}

fn trigger(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let pointer = pointer("trigger", window, cx);
    let (ground, color) = if pointer.hovered {
        (theme.muted, theme.foreground)
    } else {
        (gpui::transparent_black(), theme.muted_foreground)
    };
    let ground = animated("trigger-ground", ground, Transition::CSS, window, cx);
    let color = animated("trigger-color", color, Transition::CSS, window, cx);
    AnimatedSidebarTrigger::new("trigger").child(
        pointer
            .track(div().id("hover"))
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(ground)
            .text_color(color)
            .child(lucide::PANEL_LEFT),
    )
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let edge = alpha(theme.foreground, 0.08);
    let muted = theme.muted_foreground;
    let state = window.use_keyed_state("workspace", cx, |_, _| Workspace {
        active: "People",
        section: None,
    });
    let (active, section) = (state.read(cx).active, state.read(cx).section);
    let wide = window.viewport_size().width >= px(640.);

    let shortcut = |label: &'static str, icon: Icon| {
        AnimatedSidebarMenuButton::new(label, label)
            .icon(icon)
            .on_select(show(&state, label))
    };
    let shortcuts = AnimatedSidebarMenu::new("shortcuts")
        .highlight_whole_items(true)
        .child(AnimatedSidebarMenuItem::new("search").child(shortcut("Search", lucide::SEARCH)))
        .child(
            AnimatedSidebarMenuItem::new("assistant")
                .child(shortcut("AI Assistant", lucide::SPARKLES)),
        )
        .child(
            AnimatedSidebarMenuItem::new("inbox")
                .child(shortcut("Inbox", lucide::INBOX).badge(text("4"))),
        );
    let destinations = DESTINATIONS.map(|(label, icon, pages)| {
        let nested = !pages.is_empty();
        let toggled = state.clone();
        let button = AnimatedSidebarMenuButton::new(label, label)
            .icon(icon)
            .active(active == label || pages.contains(&active))
            .on_select(move |_, cx| {
                toggled.update(cx, |state, cx| {
                    if !nested {
                        state.active = label;
                    }
                    let open = nested && state.section != Some(label);
                    state.section = open.then_some(label);
                    cx.notify();
                })
            });
        let item = AnimatedSidebarMenuItem::new(label);
        if !nested {
            return item.child(button);
        }
        let open = section == Some(label);
        item.child(button.expanded(open))
            .child(
                AnimatedSidebarMenuSub::new()
                    .open(open)
                    .children(pages.iter().map(|page| {
                        AnimatedSidebarMenuSubButton::new(*page, *page)
                            .active(active == *page)
                            .on_select(show(&state, page))
                    })),
            )
    });
    let sidebar = AnimatedSidebar::new()
        .aria_label("Solace workspace")
        .panel_style(move |panel| panel.h_full().border_color(edge))
        .child(AnimatedSidebarHeader::new().pb_2().child(header(muted)))
        .child(
            AnimatedSidebarContent::new()
                .pt_1()
                .child(
                    AnimatedSidebarGroup::new()
                        .pb_2()
                        .child(AnimatedSidebarGroupContent::new().child(shortcuts)),
                )
                .child(
                    AnimatedSidebarGroup::new()
                        .pt_1()
                        .child(AnimatedSidebarGroupLabel::new("Workspaces"))
                        .child(AnimatedSidebarGroupContent::new().child(
                            AnimatedSidebarMenu::new("destinations").children(destinations),
                        )),
                ),
        )
        .child(
            AnimatedSidebarFooter::new()
                .gap_3()
                .border_0()
                .child(footer()),
        )
        .child(AnimatedSidebarRail::new());

    let bar = div()
        .flex()
        .flex_none()
        .h_16()
        .items_center()
        .gap_3()
        .border_b_1()
        .border_color(theme.border)
        .px_4()
        .child(trigger(window, cx))
        .child(div().h_5().w(px(1.)).bg(theme.border))
        .child(
            div()
                .type_sm()
                .medium()
                .text_color(theme.foreground)
                .child(text(active)),
        );
    let greeting = div()
        .child(
            div()
                .type_xs()
                .medium()
                .text_color(muted)
                .child(text("Wednesday, July 29")),
        )
        .child(
            div()
                .mt_2()
                .max_w(px(448.))
                .map(|this| {
                    if wide {
                        this.type_2xl()
                    } else {
                        this.type_xl()
                    }
                })
                .medium()
                .font_family(font::DISPLAY)
                .text_color(theme.foreground)
                .child(text("Good morning, Ava.").tracking(tracking::TIGHT)),
        )
        .child(
            div()
                .mt_2()
                .max_w(px(448.))
                .type_px(14., 24.)
                .text_color(muted)
                .child(text(
                    "Your workspace stays in place while the navigation folds down to a focused \
                     icon rail.",
                )),
        );
    let status = div()
        .flex()
        .items_end()
        .justify_between()
        .border_t_1()
        .border_color(theme.border)
        .pt_4()
        .child(
            div()
                .child(
                    div()
                        .type_ratio(11.)
                        .text_color(muted)
                        .child(text("ACTIVE VIEW").tracking(0.16)),
                )
                .child(
                    div()
                        .mt_1()
                        .type_sm()
                        .medium()
                        .text_color(theme.foreground)
                        .child(text(active)),
                ),
        )
        .when(wide, |this| {
            this.child(
                div()
                    .type_xs()
                    .text_color(muted)
                    .child(text("Press ⌘B to toggle")),
            )
        });
    let page = AnimatedSidebarInset::new().min_h_0().child(bar).child(
        div()
            .flex()
            .flex_1()
            .flex_col()
            .min_h_0()
            .justify_between()
            .overflow_hidden()
            .map(|this| if wide { this.p_7() } else { this.p_5() })
            .child(greeting)
            .child(status),
    );
    let provider = AnimatedSidebarProvider::new("workspace")
        .h_full()
        .min_h_0()
        .bg(theme.background)
        .child(sidebar)
        .child(page);
    div()
        .w_full()
        .map(|this| if wide { this.p_3() } else { this.py_2() })
        .child(
            div()
                .h(px(720.))
                .rounded(px(16.))
                .border_1()
                .border_color(edge)
                .child(effect(provider).rounded(px(15.)).clip()),
        )
        .into_any_element()
}

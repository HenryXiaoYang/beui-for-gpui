use beui::{
    ai_sidebar::{AiSidebar, SidebarResource},
    animated_sidebar::{
        AnimatedSidebar, AnimatedSidebarContent, AnimatedSidebarGroup, AnimatedSidebarGroupContent,
        AnimatedSidebarInset, AnimatedSidebarMenu, AnimatedSidebarMenuButton,
        AnimatedSidebarMenuItem, AnimatedSidebarProvider, AnimatedSidebarRail,
        AnimatedSidebarTrigger, SidebarCollapsible,
    },
    font,
    prelude::*,
    text::tracking,
};
use gpui::{linear_color_stop, linear_gradient};
use std::time::Duration;

const ACTIONS: [(&str, Icon); 5] = [
    ("New workspace", lucide::SQUARE_PEN),
    ("Pull requests", lucide::GIT_PULL_REQUEST),
    ("Sites", lucide::LAYOUT_GRID),
    ("Scheduled", lucide::CLOCK_3),
    ("Extensions", lucide::PLUG),
];

struct Workspace {
    active: SharedString,
    items: Vec<SidebarResource>,
}

fn resources() -> Vec<SidebarResource> {
    let project = |id: &'static str, label: &'static str| SidebarResource::project(id, label);
    let file = |id: &'static str, label: &'static str| SidebarResource::file(id, label);
    let bookmark = |id: &'static str, label: &'static str| SidebarResource::bookmark(id, label);
    vec![
        project("design-system", "Design system"),
        project("client-portal", "Client portal"),
        project("marketing-site", "Marketing website"),
        project("platform", "Platform").children([
            file("api", "API migration"),
            file("billing", "Billing states"),
            bookmark("docs", "Read platform docs"),
        ]),
        project("mobile-app", "Mobile app"),
        SidebarResource::folder("research-lab", "Research lab"),
        project("agent-workspace", "Agent workspace").children([
            file(
                "resource-review",
                "Review resource sidebar interaction details",
            ),
            file("release-offer", "Prepare release announcement"),
            bookmark("haptics", "Explore interaction feedback"),
            file("promotion", "Plan launch distribution"),
            bookmark("motion-research", "Research motion implementation patterns"),
        ]),
        file("release-notes", "Release notes"),
    ]
}

fn find_label(items: &[SidebarResource], id: &str) -> Option<SharedString> {
    items.iter().find_map(|item| {
        if item.id == id {
            Some(item.label.clone())
        } else {
            find_label(&item.children, id)
        }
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
    AnimatedSidebarTrigger::new("trigger").ml(px(-8.)).child(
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

/// `bg-gradient-to-t from-background via-background/80 to-transparent`.
fn fade(background: Hsla) -> impl IntoElement {
    let part = |from: f32, to: f32| {
        div().h_4().bg(linear_gradient(
            180.,
            linear_color_stop(alpha(background, from), 0.),
            linear_color_stop(alpha(background, to), 1.),
        ))
    };
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .child(part(0., 0.8))
        .child(part(0.8, 1.))
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let edge = alpha(theme.foreground, 0.08);
    let muted = theme.muted_foreground;
    let state = window.use_keyed_state("workspace", cx, |_, _| Workspace {
        active: "resource-review".into(),
        items: resources(),
    });
    let Workspace { active, items } = state.read(cx);
    let (active, items) = (active.clone(), items.clone());
    let active_label = find_label(&items, &active).unwrap_or(active.clone());
    let wide = window.viewport_size().width >= px(640.);

    let actions = ACTIONS.map(|(label, icon)| {
        AnimatedSidebarMenuItem::new(label).child(
            AnimatedSidebarMenuButton::new(label, label)
                .icon(icon.size_4())
                .on_select(|_, _| {})
                .font_weight(gpui::FontWeight::NORMAL)
                .text_color(theme.foreground),
        )
    });
    let (select, change) = (state.clone(), state.clone());
    let tree = AiSidebar::new("resources")
        .items(items)
        .active(Some(active))
        .default_expanded(["platform", "agent-workspace"])
        .on_active_change(move |id, _, cx| {
            select.update(cx, |state, cx| {
                state.active = id.clone();
                cx.notify();
            });
        })
        .on_items_change(move |items, _, cx| {
            change.update(cx, |state, cx| {
                state.items = items.to_vec();
                cx.notify();
            });
        })
        .on_move(|_, _, cx| {
            cx.spawn(async move |cx| {
                let wait = Duration::from_millis(450);
                cx.background_executor().timer(wait).await;
                Ok(())
            })
        });
    let projects = AnimatedSidebarGroup::new()
        .min_h_0()
        .flex_1()
        .px_1()
        .py_0()
        .child(
            // `AnimatedSidebarGroupLabel` is always in capitals.
            div()
                .flex_none()
                .mb_1()
                .h_8()
                .px_2()
                .type_xs()
                .medium()
                .text_color(muted)
                .child(text("Projects")),
        )
        .child(
            AnimatedSidebarGroupContent::new()
                .relative()
                .min_h_0()
                .flex_1()
                .overflow_hidden()
                .child(
                    div()
                        .id("scroll")
                        .size_full()
                        .overflow_y_scroll()
                        .pb_8()
                        .child(tree),
                )
                .child(fade(theme.background)),
        );
    let sidebar = AnimatedSidebar::new()
        .aria_label("Workspace resources")
        .collapsible(SidebarCollapsible::Offcanvas)
        .min_h_0()
        .panel_style(move |panel| panel.h_full().bg(theme.background))
        .child(
            AnimatedSidebarContent::new()
                .h_full()
                .gap_4()
                .px_2()
                .py_4()
                .child(
                    AnimatedSidebarGroup::new().flex_none().px_1().py_0().child(
                        AnimatedSidebarGroupContent::new().child(
                            AnimatedSidebarMenu::new("actions")
                                .gap_1()
                                .children(actions),
                        ),
                    ),
                )
                .child(projects),
        )
        .child(AnimatedSidebarRail::new());

    let bar = div()
        .flex()
        .flex_none()
        .h(px(56.))
        .items_center()
        .justify_between()
        .gap_4()
        .border_b_1()
        .border_color(theme.border)
        .px_5()
        .child(
            div()
                .flex()
                .min_w_0()
                .items_center()
                .gap_3()
                .child(trigger(window, cx))
                .child(
                    div()
                        .min_w_0()
                        .child(
                            div()
                                .type_ratio(11.)
                                .medium()
                                .text_color(muted)
                                .child(text("WORKSPACE").tracking(0.14)),
                        )
                        .child(
                            div()
                                .type_sm()
                                .medium()
                                .text_color(theme.foreground)
                                .child(text("Agent workspace").truncate()),
                        ),
                ),
        )
        .child(
            div()
                .flex_none()
                .rounded_full()
                .bg(theme.muted)
                .px_2p5()
                .py_1()
                .type_ratio(11.)
                .medium()
                .text_color(muted)
                .child(text("Draft")),
        );
    let notes = [
        "Folders only reveal their contents.",
        "Files can be selected, moved, or renamed.",
        "Rejected moves return to their previous location.",
    ];
    let copy = div()
        .mx_auto()
        .max_w(px(576.))
        .child(
            div()
                .type_xs()
                .text_color(muted)
                .child(text("Selected resource")),
        )
        .child(
            div()
                .mt_2()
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
                .child(text(active_label).tracking(tracking::TIGHT)),
        )
        .child(
            div()
                .mt_3()
                .max_w(px(512.))
                .type_px(14., 24.)
                .text_color(muted)
                .child(text(
                    "Keep the resource tree predictable while files move between projects, labels \
                     overflow, and folders expand around the current selection.",
                )),
        )
        .child(
            div()
                .mt_8()
                .border_t_1()
                .border_color(theme.border)
                .pt_6()
                .child(
                    div()
                        .type_sm()
                        .medium()
                        .text_color(theme.foreground)
                        .child(text("Interaction notes")),
                )
                .child(
                    div()
                        .mt_3()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .type_px(14., 24.)
                        .text_color(muted)
                        .children(notes.map(|note| div().child(text(note)))),
                ),
        );
    let page = AnimatedSidebarInset::new()
        .min_h_0()
        .bg(theme.background)
        .child(bar)
        .child(
            div()
                .id("page")
                .min_h_0()
                .flex_1()
                .overflow_y_scroll()
                .p(px(if wide { 32. } else { 24. }))
                .child(copy),
        );
    let provider = AnimatedSidebarProvider::new("workspace")
        .sidebar_width(px(256.))
        .h_full()
        .min_h_0()
        .w_full()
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

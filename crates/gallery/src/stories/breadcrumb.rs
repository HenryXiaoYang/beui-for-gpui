use beui::{
    breadcrumb::{Breadcrumb, BreadcrumbItem},
    interaction::focus_visible,
    prelude::*,
};
use gpui::{CursorStyle, Entity, FocusHandle};

const PATH: [&str; 7] = [
    "Workspace",
    "Projects",
    "Website",
    "Design system",
    "Components",
    "Navigation",
    "Breadcrumb",
];

struct Place {
    depth: usize,
    page: FocusHandle,
}

fn go(place: &Entity<Place>, depth: usize, window: &mut Window, cx: &mut App) {
    place.update(cx, |place, cx| {
        place.depth = depth;
        cx.notify();
    });
    place.read(cx).page.clone().focus(window, cx);
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let place = window.use_keyed_state("place", cx, |_, cx| Place {
        depth: 5,
        page: cx.focus_handle(),
    });
    let Place { depth, ref page } = *place.read(cx);
    let items = PATH[..=depth].iter().enumerate().map(|(index, label)| {
        let item = if index == depth {
            BreadcrumbItem::page(*label, *label).track_focus(page)
        } else {
            let place = place.clone();
            BreadcrumbItem::link(*label, *label, move |window, cx| {
                go(&place, index, window, cx)
            })
        };
        if index == 0 {
            item.icon(lucide::HOUSE)
        } else {
            item
        }
    });
    let wide = window.viewport_size().width >= px(640.);
    let path = Breadcrumb::new("path")
        .min_h(px(if wide { 32. } else { 68. }))
        .max_items(3)
        .items(items);
    let next = match PATH.get(depth + 1) {
        Some(next) => deeper(next, depth + 1, &place, window, cx).into_any_element(),
        None => div()
            .py_3()
            .text_center()
            .type_sm()
            .text_color(theme.muted_foreground)
            .child(text("Choose a parent path to go back."))
            .into_any_element(),
    };
    div()
        .w_full()
        .max_w(px(512.))
        .px_4()
        .flex()
        .flex_col()
        .gap_8()
        .child(path)
        .child(
            div()
                .min_h_20()
                .border_t_1()
                .border_color(alpha(theme.border, 0.6))
                .pt_5()
                .child(next),
        )
        .into_any_element()
}

fn deeper(
    label: &'static str,
    depth: usize,
    place: &Entity<Place>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let focus = window
        .use_keyed_state("next-focus", cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    let ringed = focus_visible("next-ring", &focus, window, cx);
    let pointer = pointer("next-pointer", window, cx);
    let background = if pointer.hovered {
        alpha(theme.muted, 0.4)
    } else {
        gpui::transparent_black()
    };
    let background = animated("next-background", background, Transition::CSS, window, cx);
    let place = place.clone();
    let button = div()
        .id("next")
        .relative()
        .flex()
        .w_full()
        .items_center()
        .gap_3()
        .rounded_full()
        .border_1()
        .border_color(alpha(theme.border, 0.6))
        .bg(background)
        .px_4()
        .py_3()
        .type_sm()
        .cursor(CursorStyle::PointingHand)
        .track_focus(&focus.tab_index(0).tab_stop(true))
        .on_click(move |_, window, cx| go(&place, depth, window, cx))
        .when(ringed, |this| {
            this.child(box_shadow(px(9999.), [ring(2., theme.ring)]).border(1.))
        })
        .child(
            div()
                .flex_none()
                .text_color(theme.muted_foreground)
                .child(lucide::FOLDER.size_4()),
        )
        .child(div().flex_1().child(text(label)))
        .child(
            div()
                .flex_none()
                .text_color(theme.muted_foreground)
                .child(lucide::ARROW_UP_RIGHT.size_3p5()),
        );
    pointer.track(button)
}

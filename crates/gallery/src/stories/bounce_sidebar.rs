use beui::{
    bounce_sidebar::{BounceSidebar, BounceSidebarItem},
    prelude::*,
};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let active = window.use_keyed_state("active", cx, |_, _| SharedString::from("components"));
    let destinations = [
        ("overview", "Overview"),
        ("components", "Components"),
        ("motion", "Motion"),
        ("templates", "Templates"),
        ("changelog", "Changelog"),
    ];
    div()
        .flex()
        .min_h(px(360.))
        .w_full()
        .items_center()
        .justify_center()
        .child(
            BounceSidebar::new("sections")
                .items(destinations.map(|(id, label)| BounceSidebarItem::new(id, label)))
                .value(active.read(cx).clone())
                .on_change(move |value, _, cx| {
                    active.update(cx, |active, cx| {
                        *active = value.clone();
                        cx.notify();
                    });
                })
                .aria_label("beUI sections")
                .w(px(208.))
                .type_base(),
        )
        .into_any_element()
}

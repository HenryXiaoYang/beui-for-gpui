use beui::{Filter, prelude::*, scroll_animation::Parallax};
use gpui::{ObjectFit, ScrollHandle, img};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let scroll = window
        .use_keyed_state("scroll", cx, |_, _| ScrollHandle::new())
        .read(cx)
        .clone();
    let note = |label: &'static str| {
        div()
            .flex()
            .flex_none()
            .h_80()
            .items_center()
            .justify_center()
            .type_sm()
            .text_color(theme.muted_foreground)
            .child(text(label))
    };
    let badge = effect(
        div()
            .rounded_full()
            .bg(alpha(theme.background, 0.85))
            .px_5()
            .py_2()
            .type_base()
            .medium()
            .text_color(theme.foreground)
            .child(text("Parallax")),
    )
    .rounded(px(20.))
    .backdrop(Filter::Blur(8.));
    let avatar = div()
        .relative()
        .size_12()
        .child(box_shadow(
            px(24.),
            [
                shadow(0., 10., 15., -3., gpui::black().opacity(0.1)),
                shadow(0., 4., 6., -4., gpui::black().opacity(0.1)),
            ],
        ))
        .child(
            div()
                .size_full()
                .rounded_full()
                .border_2()
                .border_color(theme.background)
                .child(
                    img("https://picsum.photos/seed/beui-avatar/120/120")
                        .size_full()
                        .rounded_full()
                        .object_fit(ObjectFit::Cover),
                ),
        );
    let scene = div()
        .relative()
        .flex_none()
        .h_96()
        .overflow_hidden()
        .child(
            Parallax::new("backdrop")
                .container(&scroll)
                .speed(-0.6)
                .absolute()
                .left_0()
                .right_0()
                .top(px(-96.))
                .h(px(576.))
                .child(
                    img("https://picsum.photos/seed/beui-parallax/800/600")
                        .size_full()
                        .object_fit(ObjectFit::Cover),
                ),
        )
        .child(
            Parallax::new("label")
                .container(&scroll)
                .speed(0.5)
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .child(badge),
        )
        .child(
            Parallax::new("avatar")
                .container(&scroll)
                .speed(0.9)
                .absolute()
                .bottom_4()
                .right_4()
                .child(avatar),
        );
    div()
        .relative()
        .h(px(600.))
        .w_full()
        .max_w(px(672.))
        .rounded(px(16.))
        .border_1()
        .border_color(theme.border)
        .bg(theme.card)
        .child(
            effect(
                div()
                    .id("scroller")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .child(note("Scroll down ↓"))
                    .child(scene)
                    .child(note("↑ Scroll up")),
            )
            .rounded(px(15.))
            .clip(),
        )
        .into_any_element()
}

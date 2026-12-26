use beui::{
    Filter,
    prelude::*,
    scroll_animation::{ScrollTo, SmoothScroll, scroll_target},
};

const SECTIONS: [(&str, &str); 4] = [
    ("sec-intro", "Intro"),
    ("sec-features", "Features"),
    ("sec-pricing", "Pricing"),
    ("sec-faq", "FAQ"),
];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let links = SECTIONS.map(|(id, label)| link(id, label, window, cx).into_any_element());
    let nav = div()
        .flex()
        .gap_1p5()
        .border_b_1()
        .border_color(theme.border)
        .bg(alpha(theme.background, 0.8))
        .p_2()
        .children(links);
    let section = |(id, label): (&'static str, &'static str)| {
        scroll_target(
            id,
            div()
                .flex()
                .h_64()
                .items_center()
                .justify_center()
                .type_lg()
                .medium()
                .text_color(theme.foreground)
                .child(text(label)),
        )
    };
    SmoothScroll::new("scroll-to")
        .h_80()
        .w_full()
        .max_w(px(512.))
        .rounded(px(16.))
        .border_1()
        .border_color(theme.border)
        .bg(theme.card)
        // The navigation's place in the flow.
        .child(div().h(px(45.)))
        .children(SECTIONS.map(section))
        .pinned(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .child(effect(nav).backdrop(Filter::Blur(8.))),
        )
        .into_any_element()
}

fn link(
    id: &'static str,
    label: &'static str,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let theme = *cx.theme();
    window.with_id(id, |window| {
        let pointer = pointer("pointer", window, cx);
        let (background, color) = if pointer.hovered {
            (theme.muted, theme.foreground)
        } else {
            (gpui::transparent_black(), theme.muted_foreground)
        };
        let background = animated("background", background, Transition::CSS, window, cx);
        let color = animated("color", color, Transition::CSS, window, cx);
        ScrollTo::new(id)
            .to(id)
            .aria_label(label)
            .offset(px(-48.))
            .rounded_full()
            .child(
                pointer.track(
                    div()
                        .id("face")
                        .rounded_full()
                        .px_3()
                        .py_1()
                        .type_sm()
                        .bg(background)
                        .text_color(color)
                        .child(text(label).nowrap()),
                ),
            )
    })
}

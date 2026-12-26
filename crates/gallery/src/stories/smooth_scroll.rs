use beui::{
    Filter,
    prelude::*,
    scroll_animation::{ScrollTo, SmoothScroll},
};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let section = |n: usize| {
        div()
            .rounded(px(16.))
            .bg(alpha(theme.muted, 0.6))
            .px_3()
            .py_4()
            .type_sm()
            .text_color(theme.muted_foreground)
            .child(text(format!("Section {n}")))
    };
    SmoothScroll::new("smooth-scroll")
        .h_64()
        .w_full()
        .max_w(px(512.))
        .rounded(px(16.))
        .border_1()
        .border_color(theme.border)
        .bg(theme.card)
        .child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .p_4()
                // The button's place in the flow.
                .pb(px(52.))
                .children((1..=16).map(section)),
        )
        .pinned(scroll_top_button(window, cx))
        .into_any_element()
}

fn scroll_top_button(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = *cx.theme();
    let pointer = pointer("top-pointer", window, cx);
    let background = alpha(theme.background, if pointer.hovered { 1. } else { 0.8 });
    let background = animated("top-background", background, Transition::CSS, window, cx);
    let face = div()
        .id("face")
        .size_9()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_1()
        .border_color(theme.border)
        .bg(background)
        .child(lucide::ARROW_UP.size_4().text_color(theme.foreground));
    ScrollTo::new("top")
        .aria_label("Scroll to top")
        .absolute()
        .bottom_3()
        .right(px(12.))
        .rounded_full()
        .child(
            effect(pointer.track(face))
                .rounded(px(18.))
                .backdrop(Filter::Blur(8.)),
        )
}

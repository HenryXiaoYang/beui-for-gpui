use beui::{Filter, prelude::*, scroll_animation::ScrollProgress};
use gpui::ScrollHandle;

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let scroll = window
        .use_keyed_state("scroll", cx, |_, _| ScrollHandle::new())
        .read(cx)
        .clone();
    let row = |n: usize| {
        div()
            .rounded(px(16.))
            .bg(alpha(theme.muted, 0.6))
            .px_3()
            .py_4()
            .type_sm()
            .text_color(theme.muted_foreground)
            .child(text(format!("Section {n}")))
    };
    let rows = div()
        .id("rows")
        .h_64()
        .overflow_y_scroll()
        .track_scroll(&scroll)
        .child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .p_4()
                .children((1..=18).map(row)),
        );
    let ring = div()
        .absolute()
        .right_3()
        .top_3()
        .rounded_full()
        .bg(alpha(theme.background, 0.7))
        .p_1()
        .child(ScrollProgress::circle("ring").container(&scroll).size(36.));
    let inside = div()
        .relative()
        .child(rows)
        .child(ScrollProgress::bar("bar").container(&scroll).height(3.))
        .child(effect(ring).rounded(px(22.)).backdrop(Filter::Blur(8.)));
    div()
        .w_full()
        .max_w(px(512.))
        .rounded(px(16.))
        .border_1()
        .border_color(theme.border)
        .bg(theme.card)
        .child(effect(inside).rounded(px(15.)).clip())
        .into_any_element()
}

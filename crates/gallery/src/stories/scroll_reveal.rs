use beui::{prelude::*, scroll_animation::ScrollReveal};
use gpui::ScrollHandle;
use std::time::Duration;

const CARDS: [&str; 4] = [
    "Spring slide",
    "Blur in",
    "Staggered by delay",
    "Reveal once",
];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let scroll = window
        .use_keyed_state("scroll", cx, |_, _| ScrollHandle::new())
        .read(cx)
        .clone();
    let note = |label: &'static str| {
        div()
            .text_center()
            .type_sm()
            .text_color(theme.muted_foreground)
            .child(text(label))
    };
    let card = |(i, label): (usize, &'static str)| {
        ScrollReveal::new(label)
            .container(&scroll)
            .once(false)
            .delay(Duration::from_millis(50) * i as u32)
            .rounded(px(16.))
            .border_1()
            .border_color(theme.border)
            .bg(alpha(theme.muted, 0.5))
            .px_4()
            .py_16()
            .text_center()
            .type_base()
            .medium()
            .text_color(theme.foreground)
            .child(text(label))
    };
    div()
        .h_80()
        .w_full()
        .max_w(px(512.))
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
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_16()
                            .p_6()
                            .child(note("Scroll ↓"))
                            .children(CARDS.into_iter().enumerate().map(card))
                            .child(note("End")),
                    ),
            )
            .rounded(px(15.))
            .clip(),
        )
        .into_any_element()
}

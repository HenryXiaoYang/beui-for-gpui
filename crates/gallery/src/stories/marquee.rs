use beui::{marquee::Marquee, prelude::*};

const LOGOS: [&str; 8] = [
    "Vercel", "Linear", "Stripe", "Figma", "GitHub", "Notion", "Loom", "Raycast",
];

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .w_full()
        .child(
            Marquee::new("marquee")
                .speed(25.)
                .items(LOGOS.len(), |index, _, cx| {
                    let theme = cx.theme();
                    div()
                        .mx_4()
                        .flex()
                        .h_12()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .border_1()
                        .border_color(theme.border)
                        .bg(theme.card)
                        .px_6()
                        .type_sm()
                        .medium()
                        .text_color(theme.foreground)
                        .child(text(LOGOS[index]).nowrap())
                }),
        )
        .into_any_element()
}

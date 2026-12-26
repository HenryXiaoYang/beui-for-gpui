use beui::{prelude::*, text::tracking, tilt_card::TiltCard};

pub fn story(_: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    div()
        .flex()
        .items_center()
        .justify_center()
        .p_6()
        .child(
            TiltCard::new("card")
                .w(px(280.))
                .border_1()
                .border_color(theme.border)
                .bg(theme.card)
                .p_8()
                .child(
                    div()
                        .type_xs()
                        .text_color(theme.muted_foreground)
                        .child(text("PREMIUM").tracking(tracking::WIDER)),
                )
                .child(
                    div()
                        .mt_2()
                        .type_2xl()
                        .font_family(beui::font::DISPLAY)
                        .medium()
                        .text_color(theme.foreground)
                        .child(text("Tilt me")),
                )
                .child(
                    div()
                        .mt_3()
                        .type_sm()
                        .text_color(theme.muted_foreground)
                        .child(text(
                            "Move your cursor across the card to see 3D tilt + glare.",
                        )),
                ),
        )
        .into_any_element()
}

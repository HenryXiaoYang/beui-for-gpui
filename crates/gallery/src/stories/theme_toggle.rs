use beui::{
    prelude::*,
    theme_toggle::{RevealStart, ThemeToggle, ThemeVariant},
};

pub fn story(_: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let toggles = [
        (ThemeVariant::Rectangle, "Rectangle"),
        (ThemeVariant::Circle, "Circle"),
        (ThemeVariant::CircleBlur, "Circle blur"),
        (ThemeVariant::Blinds, "Blinds"),
    ];
    div()
        .flex()
        .size_full()
        .items_center()
        .justify_center()
        .gap_5()
        .children(toggles.map(|(variant, label)| {
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap_2()
                .child(
                    ThemeToggle::new(label)
                        .variant(variant)
                        .start(RevealStart::BottomUp)
                        .icon_size(20.)
                        .rounded_full()
                        .border_1()
                        .border_color(theme.border)
                        .bg(theme.background)
                        .p_2p5(),
                )
                .child(
                    div()
                        .type_ratio(11.)
                        .text_color(theme.muted_foreground)
                        .child(text(label)),
                )
        }))
        .into_any_element()
}

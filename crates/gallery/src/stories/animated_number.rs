use beui::{
    number::{AnimatedNumber, NumberFormat},
    prelude::*,
    text::tracking,
};

pub fn story(_: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let line =
        |content: &'static str, color| div().type_xs().text_color(color).child(text(content));
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .child(line("Monthly recurring revenue", theme.muted_foreground))
        .child(
            AnimatedNumber::new("revenue", 129480.)
                .format(|value| {
                    NumberFormat::new()
                        .currency("$")
                        .max_decimals(0)
                        .format(value)
                })
                .tracking(tracking::TIGHT)
                .type_4xl()
                .semibold(),
        )
        .child(line("+12.4% vs last month", theme.success))
        .into_any_element()
}

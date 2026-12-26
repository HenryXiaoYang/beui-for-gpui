use beui::{collapsible::*, prelude::*};

pub fn story(_: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    Collapsible::new("collapsible")
        .max_w(px(384.))
        .rounded_3xl()
        .border_1()
        .border_color(theme.border)
        .bg(theme.background)
        .p_2()
        .trigger(CollapsibleTrigger::new().label("More details").indicator())
        .content(
            CollapsibleContent::new()
                .px_3()
                .pb_3()
                .pt_1()
                .type_px(14., 24.)
                .text_color(theme.muted_foreground)
                .child(text(
                    "Keep extra information tucked away until you need it.",
                )),
        )
        .into_any_element()
}

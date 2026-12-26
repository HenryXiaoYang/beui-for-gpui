use beui::{collapsible::*, prelude::*};

pub fn story(_: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let disabled = Collapsible::new("disabled")
        .disabled(true)
        .rounded_3xl()
        .border_1()
        .border_color(theme.border)
        .bg(theme.background)
        .p_2()
        .trigger(CollapsibleTrigger::new().label("Disabled").indicator(true))
        .content(CollapsibleContent::new().child(text("Never seen")));
    let details = Collapsible::new("collapsible")
        .max_w(px(384.))
        .rounded_3xl()
        .border_1()
        .border_color(theme.border)
        .bg(theme.background)
        .p_2()
        .trigger(
            CollapsibleTrigger::new()
                .label("More details")
                .indicator(true),
        )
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
        );
    let above = div().absolute().top_1().left_4().w(px(448.));
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(above.child(disabled))
        .child(details)
        .into_any_element()
}

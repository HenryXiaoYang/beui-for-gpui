use beui::{
    notification_stack::{NotificationStack, NotificationStackItem},
    palette,
    prelude::*,
};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    let notifications = [
        NotificationStackItem::new("import-failed", "Orders import failed")
            .description("42s · TimeoutError at Step 2")
            .trailing(|_, cx| {
                let color = match cx.theme().dark {
                    true => palette::AMBER_400,
                    false => palette::AMBER_500,
                };
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .text_color(color)
                    .child(lucide::ROTATE_CW.size_3p5())
                    .child(text("2"))
            }),
        NotificationStackItem::new("sla-breach", "SLA breach")
            .description("2m 11s · Data enrichment"),
        NotificationStackItem::new("sync-fixed", "Product sync auto-fixed")
            .description("5m · 404 on GET /products"),
    ];
    div()
        .flex()
        .w_full()
        .items_center()
        .justify_center()
        .pt(px(208.))
        .pb_6()
        .child(NotificationStack::new("notifications", notifications))
        .into_any_element()
}

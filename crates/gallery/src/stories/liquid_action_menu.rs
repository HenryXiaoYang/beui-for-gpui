use beui::{
    liquid_action_menu::{LiquidAction, LiquidActionMenu, LiquidAlign, LiquidSide},
    prelude::*,
};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let status = window.use_keyed_state("status", cx, |_, _| "Pick an action");
    let action = |id: &'static str, label: &'static str, icon, message: &'static str| {
        let status = status.clone();
        LiquidAction::new(id, label)
            .icon(icon)
            .on_select(move |_, cx| {
                status.update(cx, |status, cx| {
                    *status = message;
                    cx.notify();
                });
            })
    };
    div()
        .relative()
        .flex()
        .min_h(px(420.))
        .w_full()
        .items_end()
        .justify_center()
        .pb_16()
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top_6()
                .text_center()
                .type_sm()
                .text_color(cx.theme().muted_foreground)
                .child(text(*status.read(cx)).id("status").live()),
        )
        .child(LiquidActionMenu::new("actions").items([
            action("upload", "Upload file", lucide::UPLOAD, "Upload started"),
            action("note", "New note", lucide::SQUARE_PEN, "Note created"),
            action("share", "Share link", lucide::LINK_2, "Link copied"),
            action("scan", "Scan", lucide::SCAN_LINE, "Scanner opened"),
        ]))
        .child(
            div().absolute().left_4().top_16().child(
                LiquidActionMenu::new("down")
                    .side(LiquidSide::Bottom)
                    .align(LiquidAlign::Start)
                    .gap(px(14.))
                    .items([
                        LiquidAction::new("copy", "Copy"),
                        LiquidAction::new("move", "Move to folder").disabled(true),
                    ]),
            ),
        )
        .into_any_element()
}

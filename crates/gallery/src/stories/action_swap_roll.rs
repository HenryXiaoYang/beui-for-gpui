use beui::{
    action_swap::{
        ActionSwapButton, ActionSwapButtonSize, ActionSwapButtonVariant, ActionSwapItem,
    },
    prelude::*,
};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_center()
        .gap_3()
        .child(ActionSwapButton::new("text").roll().items([
            ActionSwapItem::new("idle", "Save"),
            ActionSwapItem::new("done", "Saved"),
        ]))
        .child(
            ActionSwapButton::new("icon")
                .roll()
                .variant(ActionSwapButtonVariant::Outline)
                .size(ActionSwapButtonSize::Icon)
                .items([
                    ActionSwapItem::new("light", "Light")
                        .icon(lucide::SUN)
                        .aria_label("Use light theme"),
                    ActionSwapItem::new("dark", "Dark")
                        .icon(lucide::MOON)
                        .aria_label("Use dark theme"),
                ]),
        )
        .child(
            ActionSwapButton::new("cta")
                .roll()
                .variant(ActionSwapButtonVariant::Primary)
                .items([
                    ActionSwapItem::new("send", "Send invite").icon(lucide::SEND),
                    ActionSwapItem::new("sent", "Invite sent").icon(lucide::SPARKLES),
                ]),
        )
        .into_any_element()
}

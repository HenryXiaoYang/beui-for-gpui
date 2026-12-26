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
        .child(ActionSwapButton::new("text").items([
            ActionSwapItem::new("copy", "Copy"),
            ActionSwapItem::new("copied", "Copied"),
        ]))
        .child(
            ActionSwapButton::new("icon")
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
                .variant(ActionSwapButtonVariant::Primary)
                .items([
                    ActionSwapItem::new("copy", "Copy link").icon(lucide::COPY),
                    ActionSwapItem::new("copied", "Copied").icon(lucide::CHECK),
                ]),
        )
        .into_any_element()
}

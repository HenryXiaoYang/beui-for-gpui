use beui::{
    action_swap::{ActionSwapButton, ActionSwapButtonVariant, ActionSwapItem},
    prelude::*,
};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .w_full()
        .justify_center()
        .child(
            ActionSwapButton::new("cta")
                .cascade()
                .variant(ActionSwapButtonVariant::Primary)
                .items([
                    ActionSwapItem::new("copy", "Copy link").icon(lucide::COPY),
                    ActionSwapItem::new("copied", "Copied!")
                        .icon(lucide::CHECK)
                        .aria_label("Copied"),
                ]),
        )
        .into_any_element()
}

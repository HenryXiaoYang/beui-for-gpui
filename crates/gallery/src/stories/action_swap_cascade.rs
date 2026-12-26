use beui::{
    action_swap::{
        ActionSwapButton, ActionSwapButtonSize, ActionSwapButtonVariant, ActionSwapItem,
    },
    prelude::*,
};

fn items() -> [ActionSwapItem; 2] {
    [
        ActionSwapItem::new("copy", "Copy link").icon(lucide::COPY),
        ActionSwapItem::new("copied", "Copied!")
            .icon(lucide::CHECK)
            .aria_label("Copied"),
    ]
}

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    let button = |id: &'static str| ActionSwapButton::new(id).items(items());
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(
            button("cta")
                .cascade()
                .variant(ActionSwapButtonVariant::Primary),
        )
        .child(
            div()
                .absolute()
                .bottom_4()
                .left_4()
                .flex()
                .items_center()
                .gap_3()
                .child(
                    button("ghost")
                        .cascade()
                        .variant(ActionSwapButtonVariant::Ghost)
                        .size(ActionSwapButtonSize::Sm),
                )
                .child(
                    button("outline")
                        .roll()
                        .variant(ActionSwapButtonVariant::Outline)
                        .size(ActionSwapButtonSize::Lg),
                )
                .child(button("icon").size(ActionSwapButtonSize::Icon))
                .child(button("disabled").disabled(true)),
        )
        .into_any_element()
}

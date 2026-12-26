use beui::{
    button::{Button, ButtonVariant},
    confetti::{Confetti, confetti_layer},
    prelude::*,
};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let celebrate = bounds_tracker("celebrate-bounds", window, cx);
    let small = bounds_tracker("small-bounds", window, cx);
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_center()
        .gap_3()
        .child(
            Button::new("celebrate")
                .relative()
                .child(celebrate.probe())
                .child(lucide::PARTY_POPPER)
                .label("Celebrate")
                .on_click(move |_, window, cx| {
                    Confetti::new()
                        .from_element(&celebrate, cx)
                        .throw(window, cx)
                        .detach();
                }),
        )
        .child(
            Button::new("small")
                .variant(ButtonVariant::Secondary)
                .relative()
                .child(small.probe())
                .label("Small pop")
                .on_click(move |_, window, cx| {
                    Confetti::new()
                        .from_element(&small, cx)
                        .count(30)
                        .power(0.6)
                        .throw(window, cx)
                        .detach();
                }),
        )
        .child(confetti_layer())
        .into_any_element()
}

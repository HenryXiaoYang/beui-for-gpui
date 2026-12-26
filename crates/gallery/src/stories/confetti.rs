use beui::{
    button::{Button, ButtonVariant},
    confetti::{Confetti, confetti_layer},
    prelude::*,
};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let celebrate = bounds_tracker("celebrate-bounds", window, cx);
    let small = bounds_tracker("small-bounds", window, cx);
    let preview = div()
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
        );
    // What the preview doesn't show.
    let sideways = div()
        .id("sideways")
        .absolute()
        .left_2()
        .top_2()
        .size_10()
        .rounded(px(10.))
        .bg(cx.theme().muted)
        .on_click(|_, window, cx| {
            Confetti::new()
                .count(40)
                .colors([rgb(0xdc2626), rgb(0x2563eb)])
                .angle(20.)
                .spread(10.)
                .power(1.5)
                .throw(window, cx)
                .detach();
        });
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(preview)
        .child(sideways)
        .child(confetti_layer())
        .into_any_element()
}

use beui::{
    button::{Button, ButtonSize, ButtonVariant},
    prelude::*,
};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    let row = || div().flex().flex_wrap().items_center().justify_center().gap_3();
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_6()
        .child(
            row()
                .child(Button::new("continue").sound().label("Continue").child(lucide::ARROW_RIGHT))
                .child(
                    Button::new("download").sound()
                        .variant(ButtonVariant::Secondary)
                        .child(lucide::DOWNLOAD)
                        .label("Download"),
                )
                .child(Button::new("outline").sound().variant(ButtonVariant::Outline).label("Outline"))
                .child(Button::new("ghost").sound().variant(ButtonVariant::Ghost).label("Ghost")),
        )
        .child(
            row()
                .child(Button::new("small").sound().size(ButtonSize::Sm).label("Small"))
                .child(Button::new("medium").sound().label("Medium"))
                .child(Button::new("large").sound().size(ButtonSize::Lg).label("Large"))
                .child(
                    Button::new("delete").sound()
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Icon)
                        .aria_label("Delete")
                        .child(lucide::TRASH_2),
                ),
        )
        .child(
            row()
                .child(Button::new("ripple").sound().ripple().label("Ripple"))
                .child(Button::new("tap").sound().variant(ButtonVariant::Outline).ripple().label("Tap me")),
        )
        .into_any_element()
}

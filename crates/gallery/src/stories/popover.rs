use beui::{
    button::{Button, ButtonVariant},
    field::{Field, field},
    overlay::{Align, Side},
    popover::Popover,
    prelude::*,
};
use gpui::{Entity, accesskit::HasPopup};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let width = window.use_keyed_state("width", cx, |window, cx| {
        Field::new(window, cx).with_text("100%")
    });
    let height = window.use_keyed_state("height", cx, |window, cx| {
        Field::new(window, cx).with_text("auto")
    });
    let edit = Popover::new("edit")
        .aria_label("Dimensions")
        .align(Align::Start)
        .trigger(|popover, _, _| {
            Button::new("button")
                .variant(ButtonVariant::Secondary)
                .track_focus(&popover.focus_handle)
                .opens(HasPopup::Dialog, popover.open)
                .label("Edit profile")
        })
        .w_72()
        .content(move |_, window, cx| {
            let theme = *cx.theme();
            div()
                .child(
                    div()
                        .type_sm()
                        .medium()
                        .text_color(theme.foreground)
                        .child(text("Dimensions")),
                )
                .child(
                    div()
                        .mt_1()
                        .type_xs()
                        .text_color(theme.muted_foreground)
                        .child(text("Set the width and height for the layer.")),
                )
                .child(
                    div()
                        .mt_3()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(row("Width", &width, window, cx))
                        .child(row("Height", &height, window, cx)),
                )
        });
    let hover = Popover::new("hover")
        .aria_label("More context")
        .open_on_hover(true)
        .side(Side::Top)
        .trigger(|popover, _, _| {
            Button::new("button")
                .variant(ButtonVariant::Outline)
                .track_focus(&popover.focus_handle)
                .opens(HasPopup::Dialog, popover.open)
                .label("Hover me")
        })
        .w_56()
        .content(|_, _, cx| {
            div()
                .type_sm()
                .text_color(cx.theme().foreground)
                .child(text(
                    "Opens on hover, with a grace window so you can move into the panel.",
                ))
        });
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_center()
        .gap_4()
        .child(edit)
        .child(hover)
        .into_any_element()
}

fn row(
    label: &'static str,
    state: &Entity<Field>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let focused = state.read(cx).is_focused(window);
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .type_sm()
        .child(div().text_color(theme.muted_foreground).child(text(label)))
        .child(
            div()
                .relative()
                .flex()
                .items_center()
                .h_8()
                .w_32()
                .rounded_full()
                .border_1()
                .border_color(theme.border)
                .bg(theme.background)
                .px_3()
                .text_color(theme.foreground)
                .when(focused, |this| {
                    let ring = ring(2., alpha(theme.foreground, 0.2));
                    this.child(box_shadow(px(16.), [ring]).border(1.))
                })
                .child(field(state)),
        )
}

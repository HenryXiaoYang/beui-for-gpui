use beui::{
    number::{DigitSwap, DigitSwapDirection},
    prelude::*,
};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let state = window.use_keyed_state("revealed", cx, |_, _| false);
    let revealed = *state.read(cx);
    let focus = window
        .use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone();
    let ringed = beui::interaction::focus_visible("ringed", &focus, window, cx);
    let pointer = pointer("pointer", window, cx);
    let clear = gpui::transparent_black();
    let background = if pointer.hovered { theme.muted } else { clear };
    let background = animated("background", background, Transition::CSS, window, cx);
    let button = div()
        .id("animate")
        .relative()
        .track_focus(&focus)
        .role(gpui::Role::Button)
        .aria_label(if revealed {
            "Animate masked number"
        } else {
            "Animate card number"
        })
        .aria_toggled(revealed.into())
        .on_click(move |_, _, cx| {
            state.update(cx, |revealed, cx| {
                *revealed = !*revealed;
                cx.notify();
            })
        })
        .h_10()
        .flex()
        .items_center()
        .self_start()
        .rounded_full()
        .border_1()
        .border_color(theme.border)
        .bg(background)
        .px_5()
        .type_sm()
        .medium()
        .when(ringed, |this| {
            this.child(box_shadow(px(20.), [ring(2., theme.ring)]).border(1.))
        })
        .child(text("Animate"));
    div()
        .flex()
        .flex_col()
        .w_80()
        .gap_5()
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .type_xs()
                        .medium()
                        .text_color(theme.muted_foreground)
                        .child(text("Card number")),
                )
                .child(
                    DigitSwap::new(
                        "card",
                        if revealed {
                            "4242 4242 4242 0806"
                        } else {
                            "•••• •••• •••• 0806"
                        },
                    )
                    .animation_key(if revealed { "revealed" } else { "masked" })
                    .direction(if revealed {
                        DigitSwapDirection::Up
                    } else {
                        DigitSwapDirection::Down
                    })
                    .glyph_color(if revealed {
                        theme.foreground
                    } else {
                        theme.muted_foreground
                    })
                    .suffix_color(4, theme.foreground)
                    .tracking(0.08)
                    .mono()
                    .type_lg(),
                ),
        )
        .child(pointer.track(button))
        .into_any_element()
}

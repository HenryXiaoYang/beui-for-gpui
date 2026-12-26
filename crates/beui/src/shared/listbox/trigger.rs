//! What the fields of Combobox and Multi Select have in common.

use super::{props::Props, state::State};
use crate::{icon::IconElement, prelude::*};
use gpui::{Div, Entity, MouseButton, Stateful};

/// Gives `field` its border and focus ring, and what presses and keys do.
pub(crate) fn trigger_box(
    field: Stateful<Div>,
    state: &Entity<State>,
    props: &Props,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = *cx.theme();
    let pointer = pointer("trigger-pointer", window, cx);
    let border = if pointer.hovered {
        theme.border_strong
    } else {
        theme.border
    };
    let border = animated("trigger-border", border, Transition::CSS, window, cx);
    let focused = state.read(cx).root.contains_focused(window, cx);
    let mut field = field
        .relative()
        .w_full()
        .min_w(px(208.))
        .cursor_text()
        .border_1()
        .border_color(border)
        .type_sm()
        .text_color(theme.foreground);
    field.style().refine(&props.style);
    if props.disabled {
        return effect(field).opacity(0.5).into_any_element();
    }
    let radius = field.style().corner_radii.top_left;
    let radius = radius.map_or(px(0.), |radius| radius.to_pixels(window.rem_size()));
    let (pressed, keys) = (state.downgrade(), state.downgrade());
    pointer
        .track(field)
        .when(focused, |this| {
            this.child(box_shadow(radius, [ring(2., alpha(theme.foreground, 0.2))]).border(1.))
        })
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            // The press must not take the focus from the text again.
            window.prevent_default();
            pressed
                .update(cx, |state, cx| {
                    state.focus(window, cx);
                    state.set_open(true, window, cx);
                })
                .ok();
        })
        // Before the text field, which moves its caret with the same keys.
        .capture_key_down(move |event, window, cx| {
            let used = keys.update(cx, |state, cx| state.key(event, window, cx));
            if used.unwrap_or(false) {
                cx.stop_propagation();
            }
        })
        .into_any_element()
}

pub(crate) fn chevrons(cx: &App) -> IconElement {
    let color = cx.theme().muted_foreground;
    lucide::CHEVRONS_UP_DOWN.size_4().text_color(color)
}

//! The text field for an answer in the reader's own words.

use crate::{
    field::{Field, FieldEvent, field},
    prelude::*,
};
use gpui::{Entity, MouseButton, Subscription};
use std::rc::Rc;

type OnText = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

struct Watched {
    field: Entity<Field>,
    on_change: OnText,
    _subscription: Subscription,
}

/// beUI's input as this card styles it: 40px high, with small text and a border that doesn't
/// darken on focus, none of which [`crate::input::Input`] can do.
pub(super) fn reply(
    value: SharedString,
    placeholder: SharedString,
    label: SharedString,
    disabled: bool,
    on_change: OnText,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let watched = window.use_keyed_state("reply", cx, |window, cx| {
        let field = cx.new(|cx| Field::new(window, cx).with_text(value.clone()));
        let subscription = cx.subscribe_in(
            &field,
            window,
            |this: &mut Watched, field, event, window, cx| {
                if *event == FieldEvent::Change {
                    let text = SharedString::from(field.read(cx).text().to_owned());
                    (this.on_change.clone())(text, window, cx);
                }
                // Puts the value back if it is controlled and hasn't changed.
                cx.notify();
            },
        );
        Watched {
            field,
            on_change: on_change.clone(),
            _subscription: subscription,
        }
    });
    let state = watched.update(cx, |watched, _| {
        watched.on_change = on_change;
        watched.field.clone()
    });
    state.update(cx, |field, cx| {
        field.set_disabled(disabled, cx);
        field.set_text(value, cx);
        field.set_placeholder(placeholder, cx);
    });
    let focused = state.read(cx).is_focused(window) && !disabled;
    let pressed = state.clone();
    div()
        .id("reply")
        .relative()
        .h_10()
        .rounded_full()
        .border_1()
        .border_color(theme.border)
        .when(focused, |this| {
            let ring = ring(2., alpha(theme.ring, 0.4));
            this.child(box_shadow(px(20.), [ring]).border(1.))
        })
        .when(disabled, |this| this.opacity(0.6))
        .child(
            div()
                .id("text")
                .size_full()
                .flex()
                .items_center()
                .px_4()
                .type_sm()
                .text_color(theme.foreground)
                .when(!disabled, |this| {
                    this.cursor_text()
                        .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                            // The line of text hears of its own presses.
                            if !window.default_prevented() {
                                window.prevent_default();
                                pressed.update(cx, |field, cx| field.press(event, window, cx));
                            }
                        })
                })
                .child(
                    field(&state)
                        .aria_label(label)
                        .placeholder_color(alpha(theme.muted_foreground, 0.6)),
                ),
        )
}

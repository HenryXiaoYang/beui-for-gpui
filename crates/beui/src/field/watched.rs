//! A field inside of a component, which is the app's or the component's own.

use super::{Field, FieldEvent};
use crate::prelude::*;
use gpui::{Context, Entity, Subscription};
use std::rc::Rc;

pub(crate) type OnText = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// What a component was told about its text.
#[derive(Default)]
pub(crate) struct Watched {
    /// The app's.
    pub field: Option<Entity<Field>>,
    /// The text, if the app controls it.
    pub value: Option<SharedString>,
    /// The first text of a field of its own.
    pub default_value: SharedString,
    pub on_change: Option<OnText>,
    pub on_submit: Option<OnText>,
}

struct State {
    field: Entity<Field>,
    on_change: Option<OnText>,
    on_submit: Option<OnText>,
    _subscription: Subscription,
}

impl State {
    fn new(field: Entity<Field>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let subscription = cx.subscribe_in(&field, window, |this, field, event, window, cx| {
            let handler = match event {
                FieldEvent::Change => this.on_change.clone(),
                FieldEvent::Submit => this.on_submit.clone(),
                _ => None,
            };
            if let Some(handler) = handler {
                let text = field.read(cx).text().to_owned();
                handler(&text, window, cx);
            }
            // Puts the value back if it is controlled and hasn't changed.
            cx.notify();
        });
        Self {
            field,
            on_change: None,
            on_submit: None,
            _subscription: subscription,
        }
    }
}

impl Watched {
    /// The field to show. Call it on every render.
    pub fn field(self, window: &mut Window, cx: &mut App) -> Entity<Field> {
        let state = window.use_keyed_state("field", cx, |window, cx| {
            let field = self.field.clone().unwrap_or_else(|| {
                cx.new(|cx| Field::new(window, cx).with_text(self.default_value))
            });
            State::new(field, window, cx)
        });
        let field = state.update(cx, |state, cx| {
            if let Some(field) = self.field.filter(|field| *field != state.field) {
                *state = State::new(field, window, cx);
            }
            state.on_change = self.on_change;
            state.on_submit = self.on_submit;
            state.field.clone()
        });
        if let Some(value) = self.value {
            field.update(cx, |field, cx| field.set_text(value, cx));
        }
        field
    }
}

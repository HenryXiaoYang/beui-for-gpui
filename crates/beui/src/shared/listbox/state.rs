//! What a list remembers, and what changes it.

use super::{
    cursor::{self, Cursor},
    list::Scroll,
    options::OnSelect,
};
use crate::{
    field::{Field, FieldEvent},
    prelude::*,
    shared::menu::step,
};
use gpui::{Context, Entity, FocusHandle, Focusable as _, KeyDownEvent, Subscription};
use std::rc::Rc;

pub(crate) type OnChange = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;
pub(super) type OnOpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;
pub(super) type OnQueryChange = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// How the list acts, as last rendered.
#[derive(Clone, Default)]
pub(super) struct Rules {
    /// A pick adds or removes one value and leaves the list open.
    pub multiple: bool,
    pub disabled: bool,
    pub sound: bool,
    pub on_change: Option<OnChange>,
    pub on_open_change: Option<OnOpenChange>,
    pub on_query_change: Option<OnQueryChange>,
}

pub(crate) struct State {
    pub field: Entity<Field>,
    /// Everything but the panel. Focus that leaves it closes the list.
    pub root: FocusHandle,
    // What the caller controls is changed here too, and put right by the next render if the
    // caller disagrees.
    pub open: bool,
    pub query: SharedString,
    pub values: Vec<SharedString>,
    /// What the list is filtered by: the query, or the last one while the panel closes, so that
    /// the list doesn't fill up again as it leaves.
    pub list_query: SharedString,
    pub(super) was_open: bool,
    /// The window went away while the field had the focus. Coming back to it opens nothing.
    away: bool,
    pub(super) cursor: Option<Cursor>,
    pub(super) enabled: Vec<(SharedString, Option<OnSelect>)>,
    pub(super) rules: Rules,
    pub(super) scroll: Scroll,
    _subscriptions: [Subscription; 3],
}

impl State {
    pub(super) fn new(
        open: bool,
        query: SharedString,
        values: Vec<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let field = cx.new(|cx| Field::new(window, cx));
        let root = cx.focus_handle();
        let subscriptions = [
            cx.observe(&field, |_, _, cx| cx.notify()),
            cx.subscribe_in(&field, window, |this, field, event, window, cx| {
                match event {
                    FieldEvent::Change => {
                        let text = SharedString::from(field.read(cx).text().to_string());
                        this.set_open(true, window, cx);
                        this.set_query(text, window, cx);
                    }
                    // GPUI is drawing now.
                    FieldEvent::Focus if !std::mem::take(&mut this.away) => {
                        cx.defer_in(window, |this, window, cx| this.set_open(true, window, cx))
                    }
                    FieldEvent::Blur => this.away = field.read(cx).is_focused(window),
                    _ => {}
                }
            }),
            cx.on_focus_out(&root, window, |_, _, window, cx| {
                cx.defer_in(window, |this, window, cx| {
                    let elsewhere =
                        window.focused(cx).is_some() && !this.root.contains_focused(window, cx);
                    if this.open && elsewhere {
                        this.set_open(false, window, cx);
                    }
                })
            }),
        ];
        Self {
            field,
            root,
            open,
            list_query: query.clone(),
            query,
            values,
            was_open: false,
            away: false,
            cursor: None,
            enabled: Vec::new(),
            rules: Rules::default(),
            scroll: Scroll::default(),
            _subscriptions: subscriptions,
        }
    }

    pub(crate) fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.rules.disabled && open {
            return;
        }
        if self.rules.sound && open != self.open {
            if open {
                crate::sounds::OPEN.play(cx);
            } else {
                crate::sounds::CLOSE.play(cx);
            }
        }
        self.set_open_quietly(open, window, cx);
    }

    fn set_open_quietly(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if open != self.open {
            self.open = open;
            if let Some(on_open_change) = &self.rules.on_open_change {
                on_open_change(open, window, cx);
            }
        }
        if !open {
            self.set_query("".into(), window, cx);
        }
        cx.notify();
    }

    fn set_query(&mut self, query: SharedString, window: &mut Window, cx: &mut Context<Self>) {
        if self.query == query {
            return;
        }
        self.query = query;
        if let Some(on_query_change) = &self.rules.on_query_change {
            on_query_change(&self.query, window, cx);
        }
        cx.notify();
    }

    fn set_values(
        &mut self,
        values: Vec<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.values = values;
        if let Some(on_change) = &self.rules.on_change {
            on_change(&self.values, window, cx);
        }
        cx.notify();
    }

    pub(crate) fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        let focus = self.field.focus_handle(cx);
        // Its element has to be painted before it can take focus.
        window.defer(cx, move |window, cx| focus.focus(window, cx));
    }

    /// Picks an option, as a click on it or Enter does.
    pub(super) fn pick(
        &mut self,
        value: SharedString,
        on_select: Option<OnSelect>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(on_select) = on_select {
            on_select(&value, window, cx);
        }
        if self.rules.multiple {
            let mut values = self.values.clone();
            values.retain(|other| *other != value);
            if values.len() == self.values.len() {
                values.push(value);
            }
            self.set_values(values, window, cx);
            self.set_query("".into(), window, cx);
        } else {
            if self.rules.sound {
                crate::sounds::SELECT.play(cx);
            }
            self.set_values(vec![value], window, cx);
            // The pick has made its own sound.
            self.set_open_quietly(false, window, cx);
        }
        self.focus(window, cx);
    }

    pub(crate) fn remove(&mut self, value: &str, window: &mut Window, cx: &mut Context<Self>) {
        let mut values = self.values.clone();
        values.retain(|other| other != value);
        if values.len() < self.values.len() {
            self.set_values(values, window, cx);
        }
    }

    /// Takes the options that can be active now. A cursor that is off them doesn't come back.
    pub(super) fn enable(&mut self, enabled: Vec<(SharedString, Option<OnSelect>)>) {
        self.enabled = enabled;
        if cursor::live(self.cursor.as_ref(), &self.list_query, &self.enabled).is_none() {
            self.cursor = None;
        }
    }

    /// The place of the active option among the enabled ones.
    pub(super) fn active(&self) -> Option<usize> {
        let selected = self.values.first();
        cursor::active(
            self.cursor.as_ref(),
            &self.list_query,
            selected,
            &self.enabled,
        )
    }

    pub(super) fn point_at(&mut self, value: &SharedString, cx: &mut Context<Self>) {
        let cursor = Cursor {
            value: value.clone(),
            query: self.list_query.clone(),
        };
        if self.cursor.as_ref() != Some(&cursor) {
            self.cursor = Some(cursor);
            cx.notify();
        }
    }

    /// A key on its way to the text field. Says whether it was one for the list.
    pub(crate) fn key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.field.read(cx).is_focused(window) {
            return false;
        }
        let key = event.keystroke.key.as_str();
        match key {
            "down" | "up" | "enter" if !self.open => self.set_open(true, window, cx),
            "down" | "up" | "home" | "end" if self.open => {
                if let Some(to) = step(key, self.active(), self.enabled.len()) {
                    let value = self.enabled[to].0.clone();
                    self.point_at(&value, cx);
                }
            }
            "enter" => {
                if let Some(at) = self.active() {
                    let (value, on_select) = self.enabled[at].clone();
                    self.pick(value, on_select, window, cx);
                }
            }
            "backspace" if self.rules.multiple && self.query.is_empty() => {
                match self.values.last().cloned() {
                    Some(last) => self.remove(&last, window, cx),
                    None => return false,
                }
            }
            _ => return false,
        }
        true
    }
}

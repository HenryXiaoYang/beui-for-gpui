//! The part of the API that Combobox and Multi Select have in common.

use super::{
    options::{Filter, Part, fuzzy, label_of},
    state::{OnChange, OnOpenChange, OnQueryChange, Rules, State},
};
use crate::{
    overlay::{Align, Side},
    prelude::*,
};
use gpui::Entity;
use std::rc::Rc;

pub(crate) struct Props {
    pub id: ElementId,
    pub values: Option<Vec<SharedString>>,
    pub default_values: Vec<SharedString>,
    pub on_change: Option<OnChange>,
    pub multiple: bool,
    pub sound: bool,
    pub open: Option<bool>,
    pub default_open: bool,
    pub on_open_change: Option<OnOpenChange>,
    pub query: Option<SharedString>,
    pub default_query: SharedString,
    pub on_query_change: Option<OnQueryChange>,
    pub filter: Filter,
    pub disabled: bool,
    pub entries: Vec<Part>,
    pub empty: SharedString,
    pub label: SharedString,
    pub list_label: SharedString,
    pub side: Side,
    pub align: Align,
    pub gap: Pixels,
    pub avoid_collisions: bool,
    pub panel: StyleRefinement,
    /// The trigger's.
    pub style: StyleRefinement,
}

impl Props {
    pub(crate) fn new(id: ElementId) -> Self {
        Self {
            id,
            values: None,
            default_values: Vec::new(),
            on_change: None,
            multiple: false,
            sound: false,
            open: None,
            default_open: false,
            on_open_change: None,
            query: None,
            default_query: "".into(),
            on_query_change: None,
            filter: Rc::new(fuzzy),
            disabled: false,
            entries: Vec::new(),
            empty: "No options found.".into(),
            label: "Search options".into(),
            list_label: "Options".into(),
            side: Side::Bottom,
            align: Align::Start,
            gap: px(6.),
            avoid_collisions: true,
            panel: StyleRefinement::default(),
            style: StyleRefinement::default(),
        }
    }

    pub(crate) fn label_of(&self, value: &str) -> Option<SharedString> {
        label_of(&self.entries, value)
    }

    /// Brings the state up to date with what the caller controls. Call it first on every render,
    /// inside the component's id.
    pub(crate) fn state(&mut self, window: &mut Window, cx: &mut App) -> Entity<State> {
        let state = window.use_keyed_state("listbox", cx, |window, cx| {
            let query = self.default_query.clone();
            let values = std::mem::take(&mut self.default_values);
            State::new(self.default_open, query, values, window, cx)
        });
        state.update(cx, |state, cx| {
            if let Some(open) = self.open {
                state.open = open;
            }
            if let Some(query) = &self.query {
                state.query = query.clone();
            }
            if let Some(values) = self.values.take() {
                state.values = values;
            }
            state.rules = Rules {
                multiple: self.multiple,
                disabled: self.disabled,
                sound: self.sound,
                on_change: self.on_change.clone(),
                on_open_change: self.on_open_change.clone(),
                on_query_change: self.on_query_change.clone(),
            };
            if state.open {
                state.list_query = state.query.clone();
            }
            if state.open && !state.was_open {
                state.focus(window, cx);
            }
            state.was_open = state.open;
            let (field, disabled) = (state.field.clone(), self.disabled);
            field.update(cx, |field, cx| field.set_disabled(disabled, cx));
        });
        state
    }
}

/// The methods that set [`Props`], for a component that keeps them in `props`.
macro_rules! listbox_methods {
    ($name:ident) => {
        impl $name {
            /// Adds an option, a group, a label or a separator.
            pub fn entry(self, entry: impl Into<$crate::shared::listbox::ListEntry>) -> Self {
                self.entries([entry])
            }

            /// Adds many entries after those that are there, such as `values.map(ListItem::new)`.
            pub fn entries(
                mut self,
                entries: impl IntoIterator<Item = impl Into<$crate::shared::listbox::ListEntry>>,
            ) -> Self {
                let entries = entries.into_iter().map(|entry| entry.into().0);
                self.props.entries.extend(entries);
                self
            }

            /// Whether the list is open, for controlled use.
            pub fn open(mut self, open: bool) -> Self {
                self.props.open = Some(open);
                self
            }

            /// Whether the list starts open when that isn't controlled.
            pub fn default_open(mut self, open: bool) -> Self {
                self.props.default_open = open;
                self
            }

            /// Called with the new state when the list opens or closes.
            pub fn on_open_change(
                mut self,
                handler: impl Fn(bool, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.props.on_open_change = Some(std::rc::Rc::new(handler));
                self
            }

            /// The search text, for controlled use.
            pub fn query(mut self, query: impl Into<SharedString>) -> Self {
                self.props.query = Some(query.into());
                self
            }

            /// The search text to start with when it isn't controlled.
            pub fn default_query(mut self, query: impl Into<SharedString>) -> Self {
                self.props.default_query = query.into();
                self
            }

            /// Called with the new search text when it changes, which it also does as the list
            /// closes and clears it.
            pub fn on_query_change(
                mut self,
                handler: impl Fn(&str, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.props.on_query_change = Some(std::rc::Rc::new(handler));
                self
            }

            /// Says whether an option matches the search, from its value, the search text, and its
            /// label followed by its keywords. By default the letters of the search text have to
            /// appear in that order.
            pub fn filter(
                mut self,
                filter: impl Fn(&str, &str, &[&str]) -> bool + 'static,
            ) -> Self {
                self.props.filter = std::rc::Rc::new(filter);
                self
            }

            /// Dims the component and stops it from opening and changing.
            pub fn disabled(mut self, disabled: bool) -> Self {
                self.props.disabled = disabled;
                self
            }

            /// Shown when no option matches. "No options found." by default.
            pub fn empty(mut self, message: impl Into<SharedString>) -> Self {
                self.props.empty = message.into();
                self
            }

            /// Names the text field for assistive technology. "Search options" by default.
            pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
                self.props.label = label.into();
                self
            }

            /// Names the list for assistive technology. "Options" by default.
            pub fn list_label(mut self, label: impl Into<SharedString>) -> Self {
                self.props.list_label = label.into();
                self
            }

            /// The preferred side of the field, below by default. Only
            /// [`Side::Top`]($crate::overlay::Side::Top) and
            /// [`Side::Bottom`]($crate::overlay::Side::Bottom) are possible.
            pub fn side(mut self, side: $crate::overlay::Side) -> Self {
                self.props.side = side;
                self
            }

            /// How a panel of another width than the field lines up with it.
            pub fn align(mut self, align: $crate::overlay::Align) -> Self {
                self.props.align = align;
                self
            }

            /// The gap between the field and the panel. 6px by default.
            pub fn side_offset(mut self, offset: impl Into<Pixels>) -> Self {
                self.props.gap = offset.into();
                self
            }

            /// Whether the panel goes to the other side when it doesn't fit and there is more room.
            /// It does by default.
            pub fn avoid_collisions(mut self, avoid: bool) -> Self {
                self.props.avoid_collisions = avoid;
                self
            }

            /// Styles the panel, which is as wide as the field by default and never narrower:
            /// `.panel_style(|panel| panel.w_72())`.
            pub fn panel_style(
                mut self,
                change: impl FnOnce(StyleRefinement) -> StyleRefinement,
            ) -> Self {
                self.props.panel = change(std::mem::take(&mut self.props.panel));
                self
            }
        }

        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.props.style
            }
        }
    };
}
pub(crate) use listbox_methods;

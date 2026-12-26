//! Combobox.

use crate::{
    field::field,
    prelude::*,
    shared::listbox::{Look, Panel, Props, chevrons, listbox_methods, trigger_box},
};
use std::rc::Rc;

pub use crate::shared::listbox::{
    ListEntry as ComboboxEntry, ListGroup as ComboboxGroup, ListItem as ComboboxItem,
    ListLabel as ComboboxLabel, ListSeparator as ComboboxSeparator,
};

/// A text field that searches a list of options and shows the one that is selected.
///
/// The arrow keys move through the options while the field keeps the focus, Enter picks, Escape
/// closes. It is as wide as its parent. `Styled` applies to the field.
///
/// ```
/// # use beui::{combobox::*, prelude::*};
/// Combobox::new("framework")
///     .placeholder("Search frameworks…")
///     .default_value("next")
///     .on_change(|value, _, _| println!("{value}"))
///     .entry(ComboboxItem::new("next").label("Next.js"))
///     .entry(
///         ComboboxGroup::new()
///             .entry(ComboboxLabel::new("Others"))
///             .entry(ComboboxItem::new("astro").label("Astro").keywords(["islands"])),
///     );
/// ```
#[derive(IntoElement)]
pub struct Combobox {
    props: Props,
    placeholder: SharedString,
}

impl Combobox {
    /// An empty list with nothing selected. The selection and the search are kept under `id`, so it
    /// must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            props: Props::new(id.into()),
            placeholder: "Search…".into(),
        }
    }

    /// The selected value, for controlled use.
    pub fn value(mut self, value: Option<impl Into<SharedString>>) -> Self {
        self.props.values = Some(value.map(Into::into).into_iter().collect());
        self
    }

    /// The value to start with when it isn't controlled.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.props.default_values = vec![value.into()];
        self
    }

    /// Called with the value of the option that was picked.
    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.props.on_change = Some(Rc::new(move |values, window, cx| {
            if let Some(value) = values.first() {
                handler(value, window, cx);
            }
        }));
        self
    }

    /// Shown in the field while it is empty. "Search…" by default.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Plays a soft sweep as the list opens and closes, and a tick for a pick.
    pub fn sound(mut self, sound: bool) -> Self {
        self.props.sound = sound;
        self
    }
}

listbox_methods!(Combobox);

impl RenderOnce for Combobox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            mut props,
            placeholder,
        } = self;
        let theme = *cx.theme();
        let id = props.id.clone();
        window.with_id(id.clone(), |window| {
            let state = props.state(window, cx);
            let (open, root, shown) = {
                let state = state.read(cx);
                let shown = if state.open {
                    Some(state.query.clone())
                } else {
                    let value = state.values.first();
                    value.and_then(|value| props.label_of(value))
                };
                (state.open, state.root.clone(), shown.unwrap_or_default())
            };
            state.read(cx).field.clone().update(cx, |field, cx| {
                field.set_text(shown.as_str(), cx);
                field.set_placeholder(placeholder, cx);
            });
            let text_field = field(&state.read(cx).field)
                .aria_label(props.label.clone())
                .combobox(open);
            let input = div()
                .flex()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap_2()
                .child(lucide::SEARCH.size_4().text_color(theme.muted_foreground))
                .child(div().flex_1().min_w_0().child(text_field));
            let anchor = bounds_tracker("trigger-bounds", window, cx);
            let trigger = div()
                .id("trigger")
                .flex()
                .items_center()
                .h_10()
                .justify_between()
                .gap_3()
                .rounded_full()
                .px_4()
                .child(input)
                .child(chevrons(cx));
            let trigger = trigger_box(trigger, &state, &props, window, cx);
            let look = Look {
                highlight: theme.muted,
                lights_selected: false,
            };
            let panel = Panel {
                state: &state,
                anchor: &anchor,
                look,
            };
            let panel = panel.render(props, window, cx);
            div()
                .id(id)
                .relative()
                .w_full()
                .track_focus(&root)
                .child(anchor.probe())
                .child(trigger)
                .children(panel)
        })
    }
}

#[cfg(test)]
mod tests;

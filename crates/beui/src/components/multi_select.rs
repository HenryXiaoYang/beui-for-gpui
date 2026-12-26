//! Multi Select.

mod chips;

use crate::{
    field::field,
    prelude::*,
    shared::listbox::{Look, Panel, Props, chevrons, listbox_methods, trigger_box},
};
use chips::{Chips, DrawChip};
use std::rc::Rc;

pub use crate::shared::listbox::{
    ListEntry as MultiSelectEntry, ListGroup as MultiSelectGroup, ListItem as MultiSelectItem,
    ListLabel as MultiSelectLabel, ListSeparator as MultiSelectSeparator,
};

/// A text field that searches a list of options and holds a chip for each one that is selected.
///
/// The arrow keys move through the options while the field keeps the focus, Enter adds or removes
/// the active one, Backspace in an empty field removes the last chip, and Escape closes the list.
/// It is as wide as its parent. `Styled` applies to the field.
///
/// ```
/// # use beui::{multi_select::*, prelude::*};
/// MultiSelect::new("teams")
///     .placeholder("Choose teams")
///     .default_value(["design"])
///     .on_change(|values, _, _| println!("{values:?}"))
///     .entry(MultiSelectItem::new("design").label("Design"))
///     .entry(MultiSelectItem::new("research").label("Research").keywords(["science"]));
/// ```
#[derive(IntoElement)]
pub struct MultiSelect {
    props: Props,
    placeholder: SharedString,
    input_placeholder: SharedString,
    remove_label: SharedString,
    search_icon: bool,
    chip: Option<DrawChip>,
}

impl MultiSelect {
    /// A closed list without options. `id` is unique among its siblings, and the selection, the
    /// search text and whether the list is open are kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        let mut props = Props::new(id.into());
        props.multiple = true;
        Self {
            props,
            placeholder: "Select options".into(),
            input_placeholder: "Search…".into(),
            remove_label: "Remove {label}".into(),
            search_icon: false,
            chip: None,
        }
    }

    /// The selected values, for controlled use. The list opens at the first one.
    pub fn value(mut self, values: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.props.values = Some(values.into_iter().map(Into::into).collect());
        self
    }

    /// The values to start with when they aren't controlled.
    pub fn default_value(
        mut self,
        values: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.props.default_values = values.into_iter().map(Into::into).collect();
        self
    }

    /// Called with all the selected values when one is added or removed.
    pub fn on_change(
        mut self,
        handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.props.on_change = Some(Rc::new(handler));
        self
    }

    /// Shown while nothing is selected and the list is closed. "Select options" by default.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Shown where the search text goes while nothing is selected. "Search…" by default.
    pub fn input_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.input_placeholder = placeholder.into();
        self
    }

    /// Shows a search icon before the search text.
    pub fn search_icon(mut self, search_icon: bool) -> Self {
        self.search_icon = search_icon;
        self
    }

    /// Draws what is in a chip, before its remove button, from the option's value and label.
    pub fn chip<E: IntoElement>(
        mut self,
        draw: impl Fn(&SharedString, &SharedString) -> E + 'static,
    ) -> Self {
        self.chip = Some(Rc::new(move |value, label| {
            draw(value, label).into_any_element()
        }));
        self
    }

    /// Names a chip's button for assistive technology. `{label}` stands for the option's label.
    /// "Remove {label}" by default.
    pub fn remove_label(mut self, label: impl Into<SharedString>) -> Self {
        self.remove_label = label.into();
        self
    }
}

listbox_methods!(MultiSelect);

impl RenderOnce for MultiSelect {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            mut props,
            placeholder,
            input_placeholder,
            remove_label,
            search_icon,
            chip,
        } = self;
        let theme = *cx.theme();
        let id = props.id.clone();
        window.with_id(id.clone(), |window| {
            let state = props.state(window, cx);
            let (open, root, query, values, text_field) = {
                let state = state.read(cx);
                (
                    state.open,
                    state.root.clone(),
                    state.query.clone(),
                    state.values.clone(),
                    state.field.clone(),
                )
            };
            text_field.update(cx, |field, cx| {
                field.set_text(query.as_str(), cx);
                let hint = if values.is_empty() {
                    input_placeholder
                } else {
                    "".into()
                };
                field.set_placeholder(hint, cx);
            });
            let hint = (values.is_empty() && !open).then(|| {
                div()
                    .text_color(theme.muted_foreground)
                    .child(text(placeholder))
            });
            let labels = values
                .iter()
                .map(|value| {
                    let label = props.label_of(value);
                    label.unwrap_or_else(|| value.clone())
                })
                .collect();
            let anchor = bounds_tracker("trigger-bounds", window, cx);
            let around = bounds_tracker("chips-bounds", window, cx);
            let chips = Chips {
                state: &state,
                around: &around,
                trigger: &anchor,
                values,
                labels,
                draw: chip,
                remove_label,
                disabled: props.disabled,
            };
            let chips = chips.render(window, cx);
            let input = div()
                .flex()
                .flex_1()
                .min_w_20()
                .items_center()
                .gap_1p5()
                .when(search_icon, |this| {
                    this.child(lucide::SEARCH.size_3p5().text_color(theme.muted_foreground))
                })
                .child(
                    div().flex().flex_1().h_7().min_w_12().items_center().child(
                        field(&text_field)
                            .aria_label(props.label.clone())
                            .combobox(open),
                    ),
                );
            let trigger = div()
                .id("trigger")
                .flex()
                .items_center()
                .min_h_11()
                .gap_2()
                .rounded(px(22.))
                .px_2p5()
                .py_1p5()
                .child(
                    div()
                        .relative()
                        .flex()
                        .flex_1()
                        .min_w_0()
                        .flex_wrap()
                        .items_center()
                        .gap_1p5()
                        .child(around.probe())
                        .children(hint)
                        .children(chips)
                        .child(input),
                )
                .child(chevrons(cx));
            let trigger = trigger_box(trigger, &state, &props, window, cx);
            let panel = Panel {
                state: &state,
                anchor: &anchor,
                look: Look {
                    highlight: alpha(theme.foreground, 0.07),
                    lights_selected: true,
                },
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

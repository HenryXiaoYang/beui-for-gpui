//! What goes in a menu.

use crate::prelude::*;
use std::rc::Rc;

pub(crate) type Action = Rc<dyn Fn(&mut Window, &mut App)>;
type OnPick = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Anything that goes in a menu. Every kind of row converts into it, and [`MenuEntry::element`]
/// takes whatever else you want to show.
pub struct MenuEntry(pub(crate) Vec<Part>);

pub(crate) enum Part {
    Row(Box<Row>),
    Label {
        text: SharedString,
        inset: bool,
        style: Box<StyleRefinement>,
    },
    Separator(Box<StyleRefinement>),
    Element(AnyElement),
}

pub(crate) struct Row {
    pub id: ElementId,
    pub kind: RowKind,
    pub icon: Option<Icon>,
    pub children: Vec<AnyElement>,
    pub text: Option<SharedString>,
    pub shortcut: Option<SharedString>,
    pub inset: bool,
    pub disabled: bool,
    pub tone: MenuTone,
    pub close_on_select: Option<bool>,
    pub action: Option<Action>,
    pub style: StyleRefinement,
}

pub(crate) enum RowKind {
    Item,
    Checkbox(bool),
    Radio {
        value: SharedString,
        checked: bool,
    },
    Sub {
        entries: Vec<Part>,
        style: Box<StyleRefinement>,
        gap: Pixels,
    },
}

impl Row {
    fn new(id: impl Into<ElementId>, kind: RowKind) -> Self {
        Self {
            id: id.into(),
            kind,
            icon: None,
            children: Vec::new(),
            text: None,
            shortcut: None,
            inset: false,
            disabled: false,
            tone: MenuTone::default(),
            close_on_select: None,
            action: None,
            style: StyleRefinement::default(),
        }
    }
}

impl MenuEntry {
    /// Content that isn't a row, such as a header or a spinner. The keyboard skips it.
    pub fn element(element: impl IntoElement) -> Self {
        Self(vec![Part::Element(element.into_any_element())])
    }
}

/// The color of a row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuTone {
    /// The menu's own text color.
    #[default]
    Default,
    /// Red, for dangerous actions.
    Destructive,
}

/// What every kind of row can do.
macro_rules! row {
    ($name:ident) => {
        impl $name {
            /// The row's text, which typeahead matches too.
            pub fn label(mut self, label: impl Into<SharedString>) -> Self {
                let label = label.into();
                self.0.text.get_or_insert_with(|| label.clone());
                self.child(text(label))
            }

            /// An icon before everything else in the row, in the menu's own size and color. Add
            /// one as a child instead to choose them yourself.
            pub fn icon(mut self, icon: Icon) -> Self {
                self.0.icon = Some(icon);
                self
            }

            /// What typeahead matches when it isn't the label.
            pub fn text_value(mut self, text: impl Into<SharedString>) -> Self {
                self.0.text = Some(text.into());
                self
            }

            /// Dims the row. The pointer and the keyboard pass over it.
            pub fn disabled(mut self, disabled: bool) -> Self {
                self.0.disabled = disabled;
                self
            }
        }

        impl ParentElement for $name {
            fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
                self.0.children.extend(elements);
            }
        }

        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.0.style
            }
        }
    };
}

/// What rows that choose something can do.
macro_rules! choice {
    ($name:ident) => {
        impl $name {
            /// Keys shown at the end of the row. It doesn't bind them.
            pub fn shortcut(mut self, keys: impl Into<SharedString>) -> Self {
                self.0.shortcut = Some(keys.into());
                self
            }

            /// Whether choosing the row closes the whole menu. By default it does, except for
            /// checkbox and radio rows of a dropdown menu, whose check can be seen landing.
            pub fn close_on_select(mut self, close: bool) -> Self {
                self.0.close_on_select = Some(close);
                self
            }
        }
    };
}

/// A row that does something.
pub struct MenuItem(Row);
row!(MenuItem);
choice!(MenuItem);

impl MenuItem {
    /// `id` has to be unique in its menu. The row is empty until it has a [`label`](Self::label) or
    /// children.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self(Row::new(id, RowKind::Item))
    }

    /// Called when the row is chosen by click, Enter or Space.
    pub fn on_select(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.0.action = Some(Rc::new(handler));
        self
    }

    /// Red for what can't be undone: [`MenuTone::Destructive`].
    pub fn tone(mut self, tone: MenuTone) -> Self {
        self.0.tone = tone;
        self
    }

    /// Indents the row to line up with rows that start with an icon.
    pub fn inset(mut self, inset: bool) -> Self {
        self.0.inset = inset;
        self
    }
}

/// A row that turns something on and off, with a check at its end.
pub struct MenuCheckboxItem(Row);
row!(MenuCheckboxItem);
choice!(MenuCheckboxItem);

impl MenuCheckboxItem {
    /// `id` has to be unique in its menu. The app keeps `checked` and changes it in
    /// [`on_change`](Self::on_change).
    pub fn new(id: impl Into<ElementId>, checked: bool) -> Self {
        Self(Row::new(id, RowKind::Checkbox(checked)))
    }

    /// Called with the new state when the row is chosen.
    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        let checked = matches!(self.0.kind, RowKind::Checkbox(true));
        self.0.action = Some(Rc::new(move |window, cx| handler(!checked, window, cx)));
        self
    }
}

/// One choice of a [`MenuRadioGroup`].
pub struct MenuRadioItem(Row);
row!(MenuRadioItem);
choice!(MenuRadioItem);

impl MenuRadioItem {
    /// Checked while `value` is the group's.
    pub fn new(value: impl Into<SharedString>) -> Self {
        let value = value.into();
        let id = value.clone();
        let checked = false;
        Self(Row::new(id, RowKind::Radio { value, checked }))
    }
}

/// Rows of which one is checked.
pub struct MenuRadioGroup {
    value: SharedString,
    items: Vec<Row>,
    on_change: Option<OnPick>,
}

impl MenuRadioGroup {
    /// `value` is that of the checked row.
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            items: Vec::new(),
            on_change: None,
        }
    }

    /// Adds a choice.
    pub fn item(mut self, item: MenuRadioItem) -> Self {
        self.items.push(item.0);
        self
    }

    /// Adds many choices after those that are there.
    pub fn items(mut self, items: impl IntoIterator<Item = MenuRadioItem>) -> Self {
        self.items.extend(items.into_iter().map(|item| item.0));
        self
    }

    /// Called with a row's value when it is chosen, also when it was already checked.
    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

/// A row that opens a menu of its own beside it, on hover, click or the right arrow key. What
/// `Styled` and children set is the row; [`panel_style`](Self::panel_style) styles the menu.
pub struct MenuSub(Row);
row!(MenuSub);

impl MenuSub {
    /// `id` has to be unique in its menu. The row is empty until it has a [`label`](Self::label) or
    /// children.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self(Row::new(
            id,
            RowKind::Sub {
                entries: Vec::new(),
                style: Box::default(),
                gap: px(6.),
            },
        ))
    }

    /// Indents the row to line up with rows that start with an icon.
    pub fn inset(mut self, inset: bool) -> Self {
        self.0.inset = inset;
        self
    }

    /// Adds a row, a label, a separator or another submenu.
    pub fn entry(self, entry: impl Into<MenuEntry>) -> Self {
        self.entries([entry])
    }

    /// Adds many entries after those that are there.
    pub fn entries(mut self, more: impl IntoIterator<Item = impl Into<MenuEntry>>) -> Self {
        if let RowKind::Sub { entries, .. } = &mut self.0.kind {
            entries.extend(more.into_iter().flat_map(|entry| entry.into().0));
        }
        self
    }

    /// Styles the submenu's panel: `.panel_style(|panel| panel.w(px(176.)))`.
    pub fn panel_style(mut self, change: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        if let RowKind::Sub { style, .. } = &mut self.0.kind {
            **style = change(std::mem::take(&mut **style));
        }
        self
    }

    /// The gap between the menu's edge and the submenu. 6px by default.
    pub fn side_offset(mut self, offset: impl Into<Pixels>) -> Self {
        if let RowKind::Sub { gap, .. } = &mut self.0.kind {
            *gap = offset.into();
        }
        self
    }
}

/// A heading over some rows.
pub struct MenuLabel {
    text: SharedString,
    inset: bool,
    style: StyleRefinement,
}

impl MenuLabel {
    /// The words of the heading.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            inset: false,
            style: StyleRefinement::default(),
        }
    }

    /// Indents the text to line up with rows that start with an icon.
    pub fn inset(mut self, inset: bool) -> Self {
        self.inset = inset;
        self
    }
}

impl Styled for MenuLabel {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// A line between rows, from edge to edge of the menu.
#[derive(Default)]
pub struct MenuSeparator(StyleRefinement);

impl MenuSeparator {
    /// A line in the color of borders.
    pub fn new() -> Self {
        Self::default()
    }
}

impl Styled for MenuSeparator {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.0
    }
}

macro_rules! row_entries {
    ($($name:ident)*) => {$(
        impl From<$name> for MenuEntry {
            fn from(row: $name) -> Self {
                Self(vec![Part::Row(Box::new(row.0))])
            }
        }
    )*};
}

row_entries!(MenuItem MenuCheckboxItem MenuSub);

impl From<MenuRadioGroup> for MenuEntry {
    fn from(group: MenuRadioGroup) -> Self {
        let rows = group.items.into_iter().map(|mut row| {
            if let RowKind::Radio { value, checked } = &mut row.kind {
                *checked = *value == group.value;
                let value = value.clone();
                row.action = group.on_change.clone().map(|on_change| -> Action {
                    Rc::new(move |window, cx| on_change(&value, window, cx))
                });
            }
            Part::Row(Box::new(row))
        });
        Self(rows.collect())
    }
}

impl From<MenuLabel> for MenuEntry {
    fn from(label: MenuLabel) -> Self {
        Self(vec![Part::Label {
            text: label.text,
            inset: label.inset,
            style: Box::new(label.style),
        }])
    }
}

impl From<MenuSeparator> for MenuEntry {
    fn from(separator: MenuSeparator) -> Self {
        Self(vec![Part::Separator(Box::new(separator.0))])
    }
}

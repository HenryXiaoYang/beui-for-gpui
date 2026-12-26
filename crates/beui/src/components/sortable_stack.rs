//! Sortable List.

mod list;
mod parts;
mod rows;
mod state;

use crate::{prelude::*, scope::scoped};
use gpui::{Entity, ScrollHandle};
use list::List;
use state::State;
use std::{collections::HashMap, rc::Rc};

pub use parts::{SortableListGroup, SortableListHandle, SortableListItem, SortableListUndo};
pub use state::SortableMove;

/// What a [`SortableList`] says, for translation. `{item}`, `{position}` and `{total}` stand for
/// the name of an item, its new place and how many there are.
#[derive(Clone, Debug, PartialEq)]
pub struct SortableListLabels {
    /// Names the list for screen readers, "Sortable items" by default, unless it has an
    /// [`aria_label`](SortableList::aria_label).
    pub label: SharedString,
    /// What screen readers say after the name of a handle: how to move its row.
    pub instructions: SharedString,
    /// Announced after a move, "{item} moved to position {position} of {total}." by default.
    pub moved: SharedString,
    /// Announced after an undo, "Previous order restored." by default.
    pub restored: SharedString,
    /// Names a handle, "Reorder {item}" by default.
    pub reorder: SharedString,
    /// The text and the name of the undo button, "Undo reorder" by default.
    pub undo: SharedString,
}

impl Default for SortableListLabels {
    fn default() -> Self {
        Self {
            label: "Sortable items".into(),
            instructions: "Drag a handle to reorder. With a handle focused, use Up and Down to \
                           move, Home and End to move to the edges."
                .into(),
            moved: "{item} moved to position {position} of {total}.".into(),
            restored: "Previous order restored.".into(),
            reorder: "Reorder {item}".into(),
            undo: "Undo reorder".into(),
        }
    }
}

type Naming<T> = Rc<dyn Fn(&T) -> SharedString>;
type OnChange<T> = Rc<dyn Fn(&[T], &mut Window, &mut App)>;
type RenderItem<T> = Box<dyn Fn(&T, usize, &mut Window, &mut App) -> AnyElement>;
type Content<T> = Box<dyn Fn(&SortableItems<T>, &mut Window, &mut App) -> AnyElement>;

/// A list whose rows are dragged into another order by a handle.
///
/// The other rows make room as one passes them. A focused handle also moves its row with Up, Down,
/// Home and End, and a button takes the last move back. Style the list to change its root.
///
/// ```
/// # use beui::{prelude::*, sortable_stack::SortableList};
/// # #[derive(Clone)] struct Task { id: &'static str, title: &'static str }
/// # fn render(tasks: Vec<Task>) -> impl IntoElement {
/// SortableList::new("tasks", |task: &Task| task.id, |task| task.title)
///     .default_items(tasks)
///     .aria_label("Priorities")
///     .render_item(|task, _, _, _| text(task.title))
///     .on_items_change(|tasks, _, _| println!("{} is first", tasks[0].title))
/// # }
/// ```
///
/// Put the parts together yourself for anything else around or in the rows:
///
/// ```
/// # use beui::{prelude::*, sortable_stack::SortableList};
/// # fn render(list: SortableList<SharedString>) -> impl IntoElement {
/// list.content(|list, _, _| {
///     let rows = list.items().iter().map(|name| {
///         list.item(name.clone())
///             .child(div().flex_1().child(text(name.clone())))
///             .child(list.handle(name.clone()))
///     });
///     div().child(list.group().items(rows)).child(list.undo_button())
/// })
/// # }
/// ```
#[derive(IntoElement)]
pub struct SortableList<T: Clone + 'static> {
    id: ElementId,
    item_id: Naming<T>,
    item_label: Naming<T>,
    items: Option<Vec<T>>,
    default_items: Vec<T>,
    on_items_change: Option<OnChange<T>>,
    render_item: Option<RenderItem<T>>,
    content: Option<Content<T>>,
    label: Option<SharedString>,
    labels: SortableListLabels,
    disabled: bool,
    show_undo: bool,
    scroll: Option<ScrollHandle>,
    item_style: StyleRefinement,
    style: StyleRefinement,
}

impl<T: Clone + 'static> SortableList<T> {
    /// `item_id` tells the items apart, so each needs another one. `item_label` names an item for
    /// assistive technology.
    pub fn new<I: Into<SharedString>, L: Into<SharedString>>(
        id: impl Into<ElementId>,
        item_id: impl Fn(&T) -> I + 'static,
        item_label: impl Fn(&T) -> L + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            item_id: Rc::new(move |item| item_id(item).into()),
            item_label: Rc::new(move |item| item_label(item).into()),
            items: None,
            default_items: Vec::new(),
            on_items_change: None,
            render_item: None,
            content: None,
            label: None,
            labels: SortableListLabels::default(),
            disabled: false,
            show_undo: true,
            scroll: None,
            item_style: StyleRefinement::default(),
            style: StyleRefinement::default(),
        }
    }

    /// The items in their current order. The list then only asks for another one, with
    /// [`on_items_change`](Self::on_items_change).
    pub fn items(mut self, items: impl IntoIterator<Item = T>) -> Self {
        self.items = Some(items.into_iter().collect());
        self
    }

    /// The items that a list which keeps its own order starts with.
    pub fn default_items(mut self, items: impl IntoIterator<Item = T>) -> Self {
        self.default_items = items.into_iter().collect();
        self
    }

    /// Called with the items in their new order: during a drag each time a row passes another, and
    /// after a move with the keyboard or an undo.
    pub fn on_items_change(
        mut self,
        handler: impl Fn(&[T], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_items_change = Some(Rc::new(handler));
        self
    }

    /// Fills a row, after its handle, from an item and its place. The item's label by default.
    pub fn render_item<E: IntoElement>(
        mut self,
        render: impl Fn(&T, usize, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.render_item = Some(Box::new(move |item, index, window, cx| {
            render(item, index, window, cx).into_any_element()
        }));
        self
    }

    /// Builds everything in the list from its parts, in place of rows and an undo button.
    pub fn content<E: IntoElement>(
        mut self,
        content: impl Fn(&SortableItems<T>, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Some(Box::new(move |items, window, cx| {
            content(items, window, cx).into_any_element()
        }));
        self
    }

    /// Names the list for assistive technology.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The list's texts in another language. English by default.
    pub fn labels(mut self, labels: SortableListLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Turns off dragging, moving with the keyboard and undo.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Whether an undo button follows the rows, as it does by default.
    pub fn show_undo(mut self, show: bool) -> Self {
        self.show_undo = show;
        self
    }

    /// What the list scrolls in, which then scrolls while a row is held near its top or bottom.
    pub fn scroll_handle(mut self, handle: &ScrollHandle) -> Self {
        self.scroll = Some(handle.clone());
        self
    }

    /// Styles every row.
    pub fn item_style(mut self, style: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        self.item_style = style(self.item_style);
        self
    }
}

impl<T: Clone + 'static> Styled for SortableList<T> {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The items of a [`SortableList`], the parts to show them with, and what its controls do.
pub struct SortableItems<T> {
    items: Rc<Vec<T>>,
    list: List,
}

impl<T> Clone for SortableItems<T> {
    fn clone(&self) -> Self {
        Self {
            items: self.items.clone(),
            list: self.list.clone(),
        }
    }
}

impl<T> SortableItems<T> {
    /// The items in their current order, also in the middle of a drag.
    pub fn items(&self) -> &[T] {
        &self.items
    }

    /// Whether the list is [`disabled`](SortableList::disabled), for controls of your own.
    pub fn is_disabled(&self) -> bool {
        self.list.disabled
    }

    /// Whether there is a move to take back.
    pub fn can_undo(&self, cx: &App) -> bool {
        self.list.state.read(cx).can_undo()
    }

    /// Moves an item as its handle does with the keyboard.
    pub fn move_item(
        &self,
        id: &SharedString,
        to: SortableMove,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.list.move_item(id, to, window, cx);
    }

    /// Takes the last move back.
    pub fn undo(&self, window: &mut Window, cx: &mut App) {
        self.list.undo(window, cx);
    }

    /// Lays out the rows. Keep a header or buttons outside.
    pub fn group(&self) -> SortableListGroup {
        SortableListGroup::new(self.list.clone())
    }

    /// The row of the item with this id, for the [`group`](Self::group).
    pub fn item(&self, id: impl Into<SharedString>) -> SortableListItem {
        SortableListItem::new(id.into())
    }

    /// What the row of this item is dragged by. It goes into that row.
    pub fn handle(&self, id: impl Into<SharedString>) -> SortableListHandle {
        SortableListHandle::new(self.list.clone(), id.into())
    }

    /// A button that takes the last move back, dimmed while there is none.
    pub fn undo_button(&self) -> SortableListUndo {
        SortableListUndo::new(self.list.clone())
    }
}

impl<T: Clone + 'static> RenderOnce for SortableList<T> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        scoped(id, window, |window| self.root(window, cx))
    }
}

impl<T: Clone + 'static> SortableList<T> {
    fn root(self, window: &mut Window, cx: &mut App) -> gpui::Stateful<gpui::Div> {
        let state = window.use_keyed_state("state", cx, |_, _| State::default());
        let kept: Entity<Vec<T>> =
            window.use_keyed_state("items", cx, |_, _| self.default_items.clone());
        let controlled = self.items.is_some();
        let items = Rc::new(self.items.unwrap_or_else(|| kept.read(cx).clone()));
        let ids: Vec<_> = items.iter().map(|item| (self.item_id)(item)).collect();
        let labels = items.iter().map(|item| (self.item_label)(item));
        let known = ids.iter().cloned().zip(labels.enumerate());
        let known: Rc<HashMap<_, _>> = Rc::new(known.collect());
        state.update(cx, |state, _| state.sync(ids));

        let (current, places, on_change) = (items.clone(), known.clone(), self.on_items_change);
        let publish = move |next: &[SharedString], window: &mut Window, cx: &mut App| {
            let item = |id| Some(current[places.get(id)?.0].clone());
            let next: Vec<T> = next.iter().filter_map(item).collect();
            if !controlled {
                kept.update(cx, |kept, cx| {
                    *kept = next.clone();
                    cx.notify();
                });
            }
            if let Some(on_change) = &on_change {
                on_change(&next, window, cx);
            }
        };
        let list = List {
            state: state.clone(),
            known,
            label: self.label.unwrap_or_else(|| self.labels.label.clone()),
            labels: Rc::new(self.labels),
            disabled: self.disabled,
            item_style: self.item_style,
            scroll: self.scroll,
            publish: Rc::new(publish),
        };
        let items = SortableItems { items, list };
        let content = match &self.content {
            Some(content) => content(&items, window, cx),
            None => {
                let rows: Vec<_> = (items.items().iter().enumerate())
                    .map(|(index, item)| {
                        let id = (self.item_id)(item);
                        let content = match &self.render_item {
                            Some(render) => render(item, index, window, cx),
                            None => text((self.item_label)(item)).id("label").into_any_element(),
                        };
                        let handle = items.handle(id.clone());
                        let content = div().min_w_0().flex_1().child(content);
                        items.item(id).child(handle).child(content)
                    })
                    .collect();
                let undo = self.show_undo.then(|| items.undo_button());
                div()
                    .child(items.group().items(rows))
                    .children(undo)
                    .into_any_element()
            }
        };
        let announcement = state.read(cx).announcement.clone();
        let mut root = div().id("list").relative().w_full().max_w(px(448.));
        root.style().refine(&self.style);
        root.child(content).when(!announcement.is_empty(), |this| {
            this.child(crate::aria::announcement("announcement", announcement))
        })
    }
}

#[cfg(test)]
mod tests;

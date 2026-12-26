//! A tree of folders, projects, files and bookmarks.

mod marquee;
mod movement;
mod row;
mod state;
#[cfg(test)]
mod tests;
mod tree;

pub use row::SidebarResourceMenu;
pub use state::SidebarMoveDirection;
pub use tree::{SidebarDropPosition, SidebarResource, SidebarResourceKind, SidebarResourceMove};

use crate::prelude::*;
use gpui::{DragMoveEvent, Role, Task};
use movement::{Placed, Places};
use row::{Dragged, Row};
use state::{
    Drawn, DropTarget, OnActiveChange, OnItemsChange, OnMove, OnMoveError, OnRename, State, Tree,
};
use std::rc::Rc;
use tree::flatten;

type RenderIcon = Rc<dyn Fn(&SidebarResource, &mut Window, &mut App) -> AnyElement>;
type RenderMenu =
    Rc<dyn Fn(&SidebarResource, &SidebarResourceMenu, &mut Window, &mut App) -> AnyElement>;

/// What an [`AiSidebar`] says. `{item}` and `{target}` are the names of resources.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AiSidebarLabels {
    /// Names the tree.
    pub label: SharedString,
    pub rename: SharedString,
    pub rename_item: SharedString,
    pub actions: SharedString,
    pub move_up: SharedString,
    pub move_down: SharedString,
    pub move_into: SharedString,
    pub move_out: SharedString,
    pub move_to_top: SharedString,
    pub move_pending: SharedString,
    pub moved_before: SharedString,
    pub moved_inside: SharedString,
    pub moved_after: SharedString,
    pub moved_to_top: SharedString,
    pub move_failed: SharedString,
    pub rename_failed: SharedString,
}

impl Default for AiSidebarLabels {
    fn default() -> Self {
        Self {
            label: "Resources".into(),
            rename: "Rename".into(),
            rename_item: "Rename {item}".into(),
            actions: "Actions for {item}".into(),
            move_up: "Move up".into(),
            move_down: "Move down".into(),
            move_into: "Move into {target}".into(),
            move_out: "Move out".into(),
            move_to_top: "Move to top level".into(),
            move_pending: "Wait for the current move to finish.".into(),
            moved_before: "Moved {item} before {target}.".into(),
            moved_inside: "Moved {item} inside {target}.".into(),
            moved_after: "Moved {item} after {target}.".into(),
            moved_to_top: "Moved {item} to the top level.".into(),
            move_failed: "Move failed. {item} was restored.".into(),
            rename_failed: "Rename failed. {item} was restored.".into(),
        }
    }
}

/// Puts `values` in the places of `label` that have their names, once each.
fn fill(label: &SharedString, values: &[(&str, &str)]) -> SharedString {
    let mut parts = vec![(label.to_string(), true)];
    for (name, value) in values {
        let place = format!("{{{name}}}");
        let split = parts
            .iter()
            .position(|(part, open)| *open && part.contains(&place));
        if let Some(at) = split {
            let (part, _) = parts.remove(at);
            let (before, after) = part.split_once(&place).unwrap_or((&part, ""));
            let filled = [(before, true), (*value, false), (after, true)];
            let filled = filled.map(|(part, open)| (part.to_owned(), open));
            parts.splice(at..at, filled);
        }
    }
    let parts: String = parts.into_iter().map(|(part, _)| part).collect();
    parts.into()
}

/// The folders, projects, files and bookmarks of a workspace, for a sidebar.
///
/// Folders and projects open and close when pressed, and files and bookmarks are selected.
/// Everything can be dragged to another place, or moved and renamed by the menu of its row. A
/// double click renames files too. A name that is too long runs past while the pointer is on it.
///
/// Tab reaches one row, and the arrow keys go on from there: up and down, and in and out of
/// folders. With Alt and Shift they move the row itself. F2 renames, Shift+F10 opens the menu.
///
/// An `AnimatedSidebar` that is collapsed to its icons has no room for it, so leave it out there.
///
/// It keeps the tree and the selection itself, unless you pass [`items`](Self::items) or
/// [`active`](Self::active).
///
/// ```
/// # use beui::ai_sidebar::{AiSidebar, SidebarResource};
/// AiSidebar::new("resources")
///     .default_items([
///         SidebarResource::project("site", "Website")
///             .children([SidebarResource::file("brief", "Launch brief")]),
///         SidebarResource::bookmark("docs", "Platform docs"),
///     ])
///     .default_expanded(["site"])
///     .default_active("brief")
///     .on_active_change(|id, _, _| println!("opened {id}"));
/// ```
#[derive(IntoElement)]
pub struct AiSidebar {
    id: ElementId,
    items: Option<Vec<SidebarResource>>,
    default_items: Vec<SidebarResource>,
    active: Option<Option<SharedString>>,
    default_active: Option<SharedString>,
    default_expanded: Vec<SharedString>,
    on_items_change: Option<OnItemsChange>,
    on_move: Option<OnMove>,
    on_move_error: Option<OnMoveError>,
    on_rename: Option<OnRename>,
    on_active_change: Option<OnActiveChange>,
    icon: Option<RenderIcon>,
    menu: Option<RenderMenu>,
    aria_label: Option<SharedString>,
    labels: AiSidebarLabels,
    style: StyleRefinement,
}

impl AiSidebar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: None,
            default_items: Vec::new(),
            active: None,
            default_active: None,
            default_expanded: Vec::new(),
            on_items_change: None,
            on_move: None,
            on_move_error: None,
            on_rename: None,
            on_active_change: None,
            icon: None,
            menu: None,
            aria_label: None,
            labels: AiSidebarLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// The resources, for controlled use. A move or a new name shows at once, on top of these,
    /// until you pass others.
    pub fn items(mut self, items: impl IntoIterator<Item = SidebarResource>) -> Self {
        self.items = Some(items.into_iter().collect());
        self
    }

    /// The resources it starts with when it keeps its own state.
    pub fn default_items(mut self, items: impl IntoIterator<Item = SidebarResource>) -> Self {
        self.default_items = items.into_iter().collect();
        self
    }

    /// Called with all resources after a move or a new name, and when one of them is undone.
    pub fn on_items_change(
        mut self,
        handler: impl Fn(&[SidebarResource], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_items_change = Some(Rc::new(handler));
        self
    }

    /// Called when a resource has been moved. An error undoes it. Until it is done nothing else
    /// can be moved.
    pub fn on_move(
        mut self,
        handler: impl Fn(&SidebarResourceMove, &mut Window, &mut App) -> Task<gpui::Result<()>>
        + 'static,
    ) -> Self {
        self.on_move = Some(Rc::new(handler));
        self
    }

    /// Called with the error of [`on_move`](Self::on_move), once the move is undone.
    pub fn on_move_error(
        mut self,
        handler: impl Fn(
            &(dyn std::error::Error + 'static),
            &SidebarResourceMove,
            &mut Window,
            &mut App,
        ) + 'static,
    ) -> Self {
        self.on_move_error = Some(Rc::new(handler));
        self
    }

    /// Called with a resource, as it was, and its new name. An error undoes it.
    pub fn on_rename(
        mut self,
        handler: impl Fn(
            &SidebarResource,
            &SharedString,
            &mut Window,
            &mut App,
        ) -> Task<gpui::Result<()>>
        + 'static,
    ) -> Self {
        self.on_rename = Some(Rc::new(handler));
        self
    }

    /// The id of the selected resource, or none, for controlled use.
    pub fn active(mut self, id: Option<SharedString>) -> Self {
        self.active = Some(id);
        self
    }

    /// The id of the resource that is selected at first when it keeps its own state.
    pub fn default_active(mut self, id: impl Into<SharedString>) -> Self {
        self.default_active = Some(id.into());
        self
    }

    /// Called with the id of a file or bookmark that was selected.
    pub fn on_active_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_active_change = Some(Rc::new(handler));
        self
    }

    /// The ids of the folders and projects that are open at first.
    pub fn default_expanded(
        mut self,
        ids: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.default_expanded = ids.into_iter().map(Into::into).collect();
        self
    }

    /// Draws the icon of a row, in a box of 20px.
    pub fn icon<E: IntoElement>(
        mut self,
        icon: impl Fn(&SidebarResource, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.icon = Some(Rc::new(move |item, window, cx| {
            icon(item, window, cx).into_any_element()
        }));
        self
    }

    /// Draws what is in the menu of a row.
    pub fn menu<E: IntoElement>(
        mut self,
        menu: impl Fn(&SidebarResource, &SidebarResourceMenu, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.menu = Some(Rc::new(move |item, controls, window, cx| {
            menu(item, controls, window, cx).into_any_element()
        }));
        self
    }

    /// Names the tree for assistive technology.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn labels(mut self, labels: AiSidebarLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Brings what it remembers up to date. Call it inside the id.
    fn tree(&mut self, window: &mut Window, cx: &mut App) -> Tree {
        let active = self.active.clone().unwrap_or(self.default_active.clone());
        let state = window.use_keyed_state("state", cx, |_, cx| State {
            items: std::mem::take(&mut self.default_items),
            optimistic: None,
            active: self.default_active.take(),
            expanded: self.default_expanded.drain(..).collect(),
            focused: active,
            dragging: None,
            drop: None,
            drops: false,
            menu: None,
            renaming: None,
            pending: false,
            announcement: SharedString::default(),
            focus: cx.focus_handle(),
        });
        let controlled = self.items.take();
        let drags = cx.has_active_drag();
        let (items, rows, active) = state.update(cx, |state, _| {
            let items = match (&controlled, &state.optimistic) {
                (None, _) => state.items.clone(),
                (Some(theirs), Some((base, items))) if base == theirs => items.clone(),
                (Some(theirs), _) => {
                    state.optimistic = None;
                    theirs.clone()
                }
            };
            let rows = flatten(&items, &state.expanded);
            let shows = |id: &SharedString| rows.iter().any(|row| row.item.id == *id);
            if !state.focused.as_ref().is_some_and(shows) {
                state.focused = rows.first().map(|row| row.item.id.clone());
            }
            if !drags {
                (state.dragging, state.drop) = (None, None);
            }
            (items, rows, state.active.clone())
        });
        Tree(Rc::new(Drawn {
            state,
            items,
            controlled,
            active: self.active.clone().unwrap_or(active),
            active_controlled: self.active.is_some(),
            rows,
            labels: self.labels.clone(),
            on_items_change: self.on_items_change.take(),
            on_move: self.on_move.take(),
            on_move_error: self.on_move_error.take(),
            on_rename: self.on_rename.take(),
            on_active_change: self.on_active_change.take(),
        }))
    }
}

impl Styled for AiSidebar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for AiSidebar {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let tree = self.tree(window, cx);
            let state = tree.0.state.read(cx);
            let dragging = state.dragging.is_some();
            let to_top = state.drop.as_ref().is_some_and(|drop| drop.id.is_none());
            let announcement = state.announcement.clone();
            let places = window.use_keyed_state("places", cx, |_, _| Places::default());
            let rows: Vec<_> = (0..tree.0.rows.len())
                .map(|at| {
                    let row = Row {
                        tree: &tree,
                        at,
                        render_icon: self.icon.as_ref(),
                        render_menu: self.menu.as_ref(),
                    };
                    Placed {
                        child: row.render(window, cx),
                        places: places.clone(),
                        key: tree.0.rows[at].item.id.clone(),
                    }
                })
                .collect();
            let end = dragging.then(|| {
                let (border, background, color) = if to_top {
                    (alpha(theme.primary, 0.5), theme.muted, theme.foreground)
                } else {
                    let clear = gpui::transparent_black();
                    (theme.border, clear, theme.muted_foreground)
                };
                div()
                    .absolute()
                    .left_1()
                    .right_1()
                    .bottom_0()
                    .h_8()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_lg()
                    .border_1()
                    .border_dashed()
                    .border_color(border)
                    .bg(background)
                    .type_ratio(11.)
                    .text_color(color)
                    .child(text(self.labels.move_to_top.clone()))
            });
            let (over, dropped) = (tree.clone(), tree.clone());
            let mut root = div()
                .id(id)
                .relative()
                .flex()
                .flex_col()
                .min_w_0()
                .gap_0p5()
                .when(dragging, |this| this.pb_9())
                .role(Role::Tree)
                .aria_label(self.aria_label.unwrap_or(self.labels.label.clone()))
                .on_drag_move::<Dragged>(move |event: &DragMoveEvent<Dragged>, _, cx| {
                    // Below the rows, where there is room while something is dragged.
                    let (at, area) = (event.event.position, event.bounds);
                    let below = at.y > area.bottom() - px(36.);
                    if below && area.contains(&at) && over.owns(event.drag(cx)) {
                        let position = SidebarDropPosition::After;
                        over.set_drop(DropTarget { id: None, position }, cx);
                    }
                })
                .on_drop::<Dragged>(move |dragged, window, cx| dropped.drop(dragged, window, cx))
                .child(Places::probe(&places))
                .children(rows)
                .children(end)
                .child(
                    div()
                        .id("announcement")
                        .absolute()
                        .size_0()
                        .role(Role::Status)
                        .aria_label(announcement),
                );
            root.style().refine(&self.style);
            root
        })
    }
}

//! A tree of folders, projects, files and bookmarks.

mod marquee;
mod row;
mod state;
#[cfg(test)]
mod tests;
mod tree;

pub use row::SidebarResourceMenu;
pub use state::SidebarMoveDirection;
pub use tree::{SidebarDropPosition, SidebarResource, SidebarResourceKind, SidebarResourceMove};

use crate::{
    movement::{Places, placed},
    prelude::*,
};
use gpui::{DragMoveEvent, Entity, Role, ScrollHandle, Task};
use row::{Dragged, Row};
use state::{Drawn, OnActiveChange, OnItemsChange, OnMove, OnMoveError, OnRename, State, Tree};
use std::{ops::Range, rc::Rc};
use tree::flatten;

type RenderIcon = Rc<dyn Fn(&SidebarResource, &mut Window, &mut App) -> AnyElement>;
type RenderMenu =
    Rc<dyn Fn(&SidebarResource, &SidebarResourceMenu, &mut Window, &mut App) -> AnyElement>;

/// What an [`AiSidebar`] says. `{item}` and `{target}` are the names of resources.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AiSidebarLabels {
    /// Name of the tree for screen readers when it has no `aria_label`, "Resources" by default.
    pub label: SharedString,
    /// Entry in the menu of a row that starts renaming it, "Rename" by default.
    pub rename: SharedString,
    /// Name of the field for a new name, for screen readers, "Rename {item}" by default.
    pub rename_item: SharedString,
    /// Name and tooltip of the button with the dots in a row, "Actions for {item}" by default.
    pub actions: SharedString,
    /// Entry in the menu of a row that moves it above the one before it, "Move up" by default.
    pub move_up: SharedString,
    /// Entry in the menu of a row that moves it below the one after it, "Move down" by default.
    pub move_down: SharedString,
    /// Entry in the menu of a row just below a folder or project, "Move into {target}" by default.
    pub move_into: SharedString,
    /// Entry in the menu of a row inside a folder or project, "Move out" by default.
    pub move_out: SharedString,
    /// Text of the place to drop at below the rows, "Move to top level" by default. It shows during
    /// a drag.
    pub move_to_top: SharedString,
    /// Read out when a move is tried during the last one, "Wait for the current move to finish." by
    /// default.
    pub move_pending: SharedString,
    /// Read out after a move to above `{target}`, "Moved {item} before {target}." by default.
    pub moved_before: SharedString,
    /// Read out after a move into `{target}`, "Moved {item} inside {target}." by default.
    pub moved_inside: SharedString,
    /// Read out after a move to below `{target}`, "Moved {item} after {target}." by default.
    pub moved_after: SharedString,
    /// Read out after a drop below all rows, "Moved {item} to the top level." by default.
    pub moved_to_top: SharedString,
    /// Read out when `on_move` ends in an error, "Move failed. {item} was restored." by default.
    pub move_failed: SharedString,
    /// Read out when `on_rename` ends in an error, "Rename failed. {item} was restored." by
    /// default.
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
/// It scrolls with what it is in, which [`track_scroll`](Self::track_scroll) tells it about. In an
/// `AnimatedSidebarContent` it knows, and it hides while that sidebar is collapsed.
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
    scroll: Option<ScrollHandle>,
    style: StyleRefinement,
}

impl AiSidebar {
    /// Starts with no resources. `id` must be unique among its siblings.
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
            scroll: None,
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

    /// Called when a resource has been moved. An error takes it back to where it was, and leaves
    /// alone what else has changed since. Until it is done nothing else can be moved.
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
    pub fn active(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.active = Some(id.map(Into::into));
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

    /// Replaces the texts of the menus and what screen readers hear, which are in English.
    pub fn labels(mut self, labels: AiSidebarLabels) -> Self {
        self.labels = labels;
        self
    }

    /// The handle of the box around it that scrolls, so that it can show the row that the arrow keys
    /// go to, and scroll while something is dragged near an edge.
    pub fn track_scroll(mut self, scroll: &ScrollHandle) -> Self {
        self.scroll = Some(scroll.clone());
        self
    }

    /// Brings what it remembers up to date. Call it inside the id.
    fn tree(&mut self, window: &mut Window, cx: &mut App) -> Tree {
        let active = self.active.clone().unwrap_or(self.default_active.clone());
        let state = window.use_keyed_state("state", cx, |_, cx| State {
            items: std::mem::take(&mut self.default_items).into(),
            theirs: None,
            optimistic: None,
            active: self.default_active.take(),
            expanded: self.default_expanded.drain(..).collect(),
            focused: active,
            dragging: None,
            drop: None,
            drops: false,
            edge: None,
            menu: None,
            renaming: None,
            pending: false,
            announcement: SharedString::default(),
            focus: cx.focus_handle(),
        });
        let theirs = self.items.take().map(tree::Items::from);
        let drags = cx.has_active_drag();
        let (items, rows, active) = state.update(cx, |state, _| {
            state.theirs = theirs;
            let based = |(base, _): &(tree::Items, _)| state.theirs.as_ref() == Some(base);
            if !state.optimistic.as_ref().is_some_and(based) {
                state.optimistic = None;
            }
            let items = state.shown().clone();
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
            active: self.active.clone().unwrap_or(active),
            active_controlled: self.active.is_some(),
            rows,
            bounds: bounds_tracker("rows", window, cx),
            scroll: self.scroll.take(),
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

/// Longer trees only draw the rows in view, and this many above and below them.
const LONG: usize = 40;
const OVERSCAN: usize = 8;

/// The rows of a tree, and how they are drawn.
struct Rows {
    tree: Tree,
    icon: Option<RenderIcon>,
    menu: Option<RenderMenu>,
    places: Entity<Places>,
}

impl Rows {
    fn row(&self, at: usize, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let row = Row {
            tree: &self.tree,
            at,
            render_icon: self.icon.as_ref(),
            render_menu: self.menu.as_ref(),
        };
        let row = row.render(window, cx);
        placed(
            row,
            &self.places,
            self.tree.0.rows[at].item.id.clone(),
            true,
        )
    }

    fn element(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let count = self.tree.0.rows.len();
        let list = div()
            .relative()
            .flex()
            .flex_none()
            .flex_col()
            .gap_0p5()
            .child(self.tree.0.bounds.probe());
        // A screen reader only finds what is drawn.
        if count <= LONG || window.is_a11y_active() {
            let rows: Vec<_> = (0..count).map(|at| self.row(at, window, cx)).collect();
            let probe = Places::probe(&self.places);
            return list.child(probe).children(rows).into_any_element();
        }
        let (height, step) = row::sizes(window);
        // Which rows are in view is only known once the tree has its place.
        let rows = gpui::canvas(
            move |bounds, window, cx| {
                let seen = bounds.intersect(&window.content_mask().bounds);
                let nth = |y: Pixels| ((y - bounds.top()) / step).max(0.);
                let view = nth(seen.top()) as usize..nth(seen.bottom()).ceil() as usize;
                let rows = self.tree.drawn(view, cx).into_iter().map(|at| {
                    let place = div().absolute().left_0().w_full().top(step * at as f32);
                    place.child(self.row(at, window, cx))
                });
                let rows: Vec<_> = rows.collect();
                let mut content = div()
                    .relative()
                    .size_full()
                    .child(Places::probe(&self.places))
                    .children(rows)
                    .into_any_element();
                let size = bounds.size.map(Into::into);
                content.prepaint_as_root(bounds.origin, size, window, cx);
                content
            },
            |_, mut content, window, cx| content.paint(window, cx),
        );
        let rows = rows.w_full().h(step * (count - 1) as f32 + height);
        list.child(rows).into_any_element()
    }
}

impl Tree {
    /// The rows to draw when those in `view` can be seen: also those that are in use, or they would
    /// lose the focus.
    fn drawn(&self, view: Range<usize>, cx: &App) -> Vec<usize> {
        let state = self.0.state.read(cx);
        let renaming = state.renaming.as_ref().map(|(id, _)| id);
        let used = [state.focused.as_ref(), state.menu.as_ref(), renaming];
        let near = view.start.saturating_sub(OVERSCAN)..view.end + OVERSCAN;
        let rows = self.0.rows.iter().enumerate();
        rows.filter(|(at, row)| near.contains(at) || used.contains(&Some(&row.item.id)))
            .map(|(at, _)| at)
            .collect()
    }
}

/// Whether the sidebar around this shows only icons or nothing, and what its content scrolls with.
fn surroundings() -> (bool, Option<ScrollHandle>) {
    #[cfg(feature = "animated-sidebar")]
    if let Some(sidebar) = crate::animated_sidebar::AnimatedSidebarContext::find() {
        return (sidebar.is_collapsed(), sidebar.scroll());
    }
    (false, None)
}

impl RenderOnce for AiSidebar {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let (collapsed, scroll) = surroundings();
            self.scroll = self.scroll.or(scroll);
            let tree = self.tree(window, cx);
            tree.scroll_at_edges(window, cx);
            let places = window.use_keyed_state("places", cx, |_, _| Places::default());
            if collapsed {
                return div().id(id).hidden();
            }
            let state = tree.0.state.read(cx);
            let dragging = state.dragging.is_some();
            let to_top = state.drop.as_ref().is_some_and(|drop| drop.id.is_none());
            let announcement = state.announcement.clone();
            let rows = Rows {
                tree: tree.clone(),
                icon: self.icon,
                menu: self.menu,
                places,
            };
            let rows = rows.element(window, cx);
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
                .when(dragging, |this| this.pb_9())
                .role(Role::Tree)
                .aria_label(self.aria_label.unwrap_or(self.labels.label.clone()))
                .on_drag_move::<Dragged>(move |event: &DragMoveEvent<Dragged>, window, cx| {
                    let dragged = event.drag(cx);
                    let (id, at) = (dragged.id.clone(), event.event.position);
                    if over.owns(dragged)
                        && event.bounds.contains(&at)
                        && over.aim(&id, at, window, cx)
                    {
                        over.update(cx, |_| {});
                    }
                })
                .on_drop::<Dragged>(move |dragged, window, cx| dropped.drop(dragged, window, cx))
                .child(rows)
                .children(end)
                .child(
                    div()
                        .absolute()
                        .size(px(1.))
                        .overflow_hidden()
                        .opacity(0.)
                        .child(text(announcement).id("announcement").live()),
                );
            root.style().refine(&self.style);
            root
        })
    }
}

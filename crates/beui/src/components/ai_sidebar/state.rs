//! What a sidebar remembers, and what keys, the pointer and its menus do.

use super::{
    AiSidebarLabels,
    tree::{
        Flat, Items, SidebarDropPosition, SidebarResource, SidebarResourceMove, find, home, moved,
        put_back, renamed,
    },
};
use crate::{
    field::{Field, FieldEvent},
    interaction::BoundsTracker,
    prelude::*,
};
use gpui::{Entity, FocusHandle, Focusable as _, Keystroke, ScrollHandle, Task};
use std::{collections::HashSet, rc::Rc};

type Resolved = Task<gpui::Result<()>>;
pub(super) type OnItemsChange = Rc<dyn Fn(&[SidebarResource], &mut Window, &mut App)>;
pub(super) type OnMove = Rc<dyn Fn(&SidebarResourceMove, &mut Window, &mut App) -> Resolved>;
pub(super) type OnMoveError =
    Rc<dyn Fn(&(dyn std::error::Error + 'static), &SidebarResourceMove, &mut Window, &mut App)>;
pub(super) type OnRename =
    Rc<dyn Fn(&SidebarResource, &SharedString, &mut Window, &mut App) -> Resolved>;
pub(super) type OnActiveChange = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Where a drag would drop. Without an id it is the end of the list.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct DropTarget {
    pub id: Option<SharedString>,
    pub position: SidebarDropPosition,
}

pub(super) struct State {
    /// The tree, while it isn't controlled.
    pub items: Items,
    /// The app's tree as last rendered, if it keeps it.
    pub theirs: Option<Items>,
    /// The tree that shows instead of the app's, and which one of the app's that was.
    pub optimistic: Option<(Items, Items)>,
    pub active: Option<SharedString>,
    pub expanded: HashSet<SharedString>,
    /// The row that Tab reaches.
    pub focused: Option<SharedString>,
    pub dragging: Option<SharedString>,
    pub drop: Option<DropTarget>,
    /// Whether the pointer is where letting go means `drop`.
    pub drops: bool,
    /// Since when a drag has been at an edge of what scrolls, and when that last moved it.
    pub edge: Option<[f64; 2]>,
    pub menu: Option<SharedString>,
    pub renaming: Option<(SharedString, Entity<Field>)>,
    /// The app hasn't said yet what became of the last move.
    pub pending: bool,
    pub announcement: SharedString,
    pub focus: FocusHandle,
}

/// The tree as it was drawn last, for listeners.
#[derive(Clone)]
pub(super) struct Tree(pub Rc<Drawn>);

pub(super) struct Drawn {
    pub state: Entity<State>,
    pub items: Items,
    pub active: Option<SharedString>,
    pub active_controlled: bool,
    pub rows: Vec<Flat>,
    /// Around all rows, whether they are drawn or not.
    pub bounds: BoundsTracker,
    pub scroll: Option<ScrollHandle>,
    pub labels: AiSidebarLabels,
    pub on_items_change: Option<OnItemsChange>,
    pub on_move: Option<OnMove>,
    pub on_move_error: Option<OnMoveError>,
    pub on_rename: Option<OnRename>,
    pub on_active_change: Option<OnActiveChange>,
}

/// A way a resource can move from where it is, by its menu or with Alt, Shift and an arrow key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SidebarMoveDirection {
    /// Above the row before it.
    Up,
    /// Below the row after it.
    Down,
    /// Into the folder or project above it.
    Into,
    /// Out of its folder, just after it.
    Out,
}

impl State {
    /// The tree that shows.
    pub fn shown(&self) -> &Items {
        match (&self.theirs, &self.optimistic) {
            (None, _) => &self.items,
            (Some(theirs), Some((base, items))) if base == theirs => items,
            (Some(theirs), _) => theirs,
        }
    }
}

impl Tree {
    pub fn update(&self, cx: &mut App, change: impl FnOnce(&mut State)) {
        self.0.state.update(cx, |state, cx| {
            change(state);
            cx.notify();
        });
    }

    /// The tree now, which can be newer than what was drawn.
    fn items(&self, cx: &App) -> Items {
        self.0.state.read(cx).shown().clone()
    }

    fn set_items(&self, next: Vec<SidebarResource>, window: &mut Window, cx: &mut App) {
        let next: Items = next.into();
        let shown = next.clone();
        self.update(cx, |state| match &state.theirs {
            None => state.items = shown,
            Some(theirs) if *theirs == shown => state.optimistic = None,
            Some(theirs) => state.optimistic = Some((theirs.clone(), shown)),
        });
        if let Some(on_items_change) = &self.0.on_items_change {
            on_items_change(&next, window, cx);
        }
    }

    fn announce(&self, label: &SharedString, item: &str, target: &str, cx: &mut App) {
        let says = super::fill(label, &[("item", item), ("target", target)]);
        self.update(cx, |state| state.announcement = says);
    }

    /// Moves a resource at once, and back if the app then says that it can't be.
    pub fn perform(&self, step: SidebarResourceMove, window: &mut Window, cx: &mut App) {
        let labels = &self.0.labels;
        if self.0.state.read(cx).pending {
            return self.announce(&labels.move_pending, "", "", cx);
        }
        let before = self.items(cx);
        let Some(next) = moved(&before, &step).filter(|next| **next != *before) else {
            return;
        };
        let label = |id: &str| find(&before, id).map(|item| item.label.clone());
        let item = label(&step.item_id).unwrap_or_default();
        let target = step.target_id.as_ref().and_then(|id| label(id));
        let says = match (&target, step.position) {
            (None, _) => &labels.moved_to_top,
            (_, SidebarDropPosition::Before) => &labels.moved_before,
            (_, SidebarDropPosition::Inside) => &labels.moved_inside,
            (_, SidebarDropPosition::After) => &labels.moved_after,
        };
        self.announce(says, &item, &target.unwrap_or_default(), cx);
        let parent = home(&next, &step.item_id).and_then(|(parent, _)| parent.cloned());
        self.set_items(next, window, cx);
        let Some(on_move) = &self.0.on_move else {
            return;
        };
        self.update(cx, |state| state.pending = true);
        let answer = on_move(&step, window, cx);
        let this = self.clone();
        window
            .spawn(cx, async move |cx| {
                let answer = answer.await;
                cx.update(|window, cx| {
                    this.update(cx, |state| state.pending = false);
                    if let Err(error) = answer {
                        let now = this.items(cx);
                        let id = &step.item_id;
                        if let Some(back) = put_back(&now, &before, id, parent.as_ref()) {
                            this.set_items(back, window, cx);
                        }
                        this.announce(&this.0.labels.move_failed, &item, "", cx);
                        if let Some(on_move_error) = &this.0.on_move_error {
                            on_move_error(error.as_ref(), &step, window, cx);
                        }
                    }
                })
                .ok();
            })
            .detach();
    }

    /// What going that way from row `at` means, if it can.
    pub fn step(&self, at: usize, direction: SidebarMoveDirection) -> Option<SidebarResourceMove> {
        let rows = &self.0.rows;
        let row = rows.get(at).filter(|row| !row.item.disabled)?;
        let previous = at.checked_sub(1).and_then(|at| rows.get(at));
        let (target, position) = match direction {
            SidebarMoveDirection::Up => (previous?.item.id.clone(), SidebarDropPosition::Before),
            SidebarMoveDirection::Down => (
                rows.get(at + 1)?.item.id.clone(),
                SidebarDropPosition::After,
            ),
            // The row above the first one in a folder is the folder it is in already.
            SidebarMoveDirection::Into => {
                let id = &previous.filter(|row| row.item.can_contain())?.item.id;
                (row.parent.as_ref() != Some(id))
                    .then(|| (id.clone(), SidebarDropPosition::Inside))?
            }
            SidebarMoveDirection::Out => (row.parent.clone()?, SidebarDropPosition::After),
        };
        Some(SidebarResourceMove {
            item_id: row.item.id.clone(),
            target_id: Some(target),
            position,
        })
    }

    pub fn go(
        &self,
        at: usize,
        direction: SidebarMoveDirection,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(step) = self.step(at, direction) else {
            return;
        };
        if let (SidebarMoveDirection::Into, Some(folder)) = (direction, &step.target_id) {
            let folder = folder.clone();
            self.update(cx, |state| {
                state.expanded.insert(folder);
            });
        }
        self.perform(step, window, cx);
    }

    pub fn focus_row(&self, id: &SharedString, window: &mut Window, cx: &mut App) {
        self.update(cx, |state| state.focused = Some(id.clone()));
        let focus = self.0.state.read(cx).focus.clone();
        focus.focus(window, cx);
    }

    /// Focuses a row that may be out of view, and scrolls just far enough to show it.
    fn go_to(&self, id: &SharedString, window: &mut Window, cx: &mut App) {
        self.focus_row(id, window, cx);
        let at = self.0.rows.iter().position(|row| row.item.id == *id);
        let rows = self.0.bounds.get(cx);
        let (Some(at), Some(rows), Some(scroll)) = (at, rows, &self.0.scroll) else {
            return;
        };
        let (view, (height, step)) = (scroll.bounds(), super::row::sizes(window));
        let top = rows.top() + step * at as f32;
        let above = (view.top() - top).max(px(0.));
        let below = (top + height - view.bottom()).max(px(0.));
        let mut offset = scroll.offset();
        offset.y += if above > px(0.) { above } else { -below };
        scroll.set_offset(offset);
    }

    /// What a click on a row does, and Enter.
    pub fn activate(&self, at: usize, window: &mut Window, cx: &mut App) {
        let Some(row) = self.0.rows.get(at).filter(|row| !row.item.disabled) else {
            return;
        };
        let id = row.item.id.clone();
        if row.item.can_contain() {
            return self.toggle(id, cx);
        }
        if !self.0.active_controlled {
            let id = id.clone();
            self.update(cx, |state| state.active = Some(id));
        }
        if let Some(on_active_change) = &self.0.on_active_change {
            on_active_change(&id, window, cx);
        }
    }

    fn toggle(&self, id: SharedString, cx: &mut App) {
        self.update(cx, |state| {
            if !state.expanded.remove(&id) {
                state.expanded.insert(id);
            }
        });
    }

    pub fn set_menu(&self, id: &SharedString, open: bool, window: &mut Window, cx: &mut App) {
        self.update(cx, |state| state.menu = open.then(|| id.clone()));
        if !open {
            self.focus_row(id, window, cx);
        }
    }

    /// Lets a row be given a new name in its place.
    pub fn rename(&self, at: usize, window: &mut Window, cx: &mut App) {
        let Some(row) = self.0.rows.get(at).filter(|row| !row.item.disabled) else {
            return;
        };
        let (id, label) = (row.item.id.clone(), row.item.label.clone());
        let field = cx.new(|cx| {
            let mut field = Field::new(window, cx).with_text(label);
            field.select_all(cx);
            field
        });
        let (this, renamed) = (self.clone(), id.clone());
        window
            .subscribe(&field, cx, move |field, event, window, cx| match event {
                FieldEvent::Submit | FieldEvent::Blur => {
                    let label = field.read(cx).text().trim().to_owned();
                    let entered = matches!(event, FieldEvent::Submit);
                    let (this, id) = (this.clone(), renamed.clone());
                    // The window is being drawn when a field loses the focus.
                    window.defer(cx, move |window, cx| {
                        this.finish_rename(Some(label.into()), window, cx);
                        if entered {
                            this.focus_row(&id, window, cx);
                        }
                    });
                }
                FieldEvent::Change | FieldEvent::Focus => {}
            })
            .detach();
        let focus = field.read(cx).focus_handle(cx);
        self.update(cx, |state| state.renaming = Some((id, field)));
        focus.focus(window, cx);
    }

    /// Ends it, with a name or without one.
    pub fn finish_rename(&self, label: Option<SharedString>, window: &mut Window, cx: &mut App) {
        let renaming = self.0.state.update(cx, |state, cx| {
            cx.notify();
            state.renaming.take()
        });
        let Some((id, _)) = renaming else {
            return;
        };
        let before = self.items(cx);
        let Some(item) = find(&before, &id).cloned() else {
            return;
        };
        let Some(label) = label.filter(|label| !label.is_empty() && *label != item.label) else {
            return;
        };
        self.set_items(renamed(&before, &id, &label), window, cx);
        let Some(on_rename) = &self.0.on_rename else {
            return;
        };
        let answer = on_rename(&item, &label, window, cx);
        let this = self.clone();
        window
            .spawn(cx, async move |cx| {
                if answer.await.is_err() {
                    cx.update(|window, cx| {
                        let now = this.items(cx);
                        // It may have another name by now, or be gone.
                        if find(&now, &item.id).is_some_and(|now| now.label == label) {
                            this.set_items(renamed(&now, &item.id, &item.label), window, cx);
                        }
                        this.announce(&this.0.labels.rename_failed, &item.label, "", cx);
                    })
                    .ok();
                }
            })
            .detach();
    }

    /// Whether `stroke` meant something to row `at`.
    pub fn key(&self, at: usize, stroke: &Keystroke, window: &mut Window, cx: &mut App) -> bool {
        let rows = &self.0.rows;
        let Some(row) = rows.get(at) else {
            return false;
        };
        let modifiers = stroke.modifiers;
        if modifiers.control || modifiers.platform {
            return false;
        }
        let moves = modifiers.alt && modifiers.shift;
        let key = stroke.key.as_str();
        let to = match key {
            "down" if !moves => Some(at + 1),
            "up" if !moves => at.checked_sub(1),
            "home" => Some(0),
            "end" => Some(rows.len() - 1),
            _ => None,
        };
        if let Some(to) = to.and_then(|to| rows.get(to)) {
            self.go_to(&to.item.id, window, cx);
            return true;
        }
        let open = self.0.state.read(cx).expanded.contains(&row.item.id);
        let direction = match key {
            "up" => SidebarMoveDirection::Up,
            "down" => SidebarMoveDirection::Down,
            "right" => SidebarMoveDirection::Into,
            "left" => SidebarMoveDirection::Out,
            _ => {
                let menu = key == "menu" || key == "f10" && modifiers.shift;
                match key {
                    _ if row.item.disabled => {}
                    "enter" | "space" => self.activate(at, window, cx),
                    "f2" => self.rename(at, window, cx),
                    _ if menu => self.set_menu(&row.item.id, true, window, cx),
                    _ => return false,
                }
                return menu || matches!(key, "enter" | "space" | "f2");
            }
        };
        if moves && self.step(at, direction).is_some() {
            self.go(at, direction, window, cx);
            return true;
        }
        match direction {
            SidebarMoveDirection::Into if row.item.can_contain() && !row.item.disabled => {
                if !open {
                    self.toggle(row.item.id.clone(), cx);
                } else if let Some(first) = rows
                    .get(at + 1)
                    .filter(|next| next.parent.as_ref() == Some(&row.item.id))
                {
                    self.go_to(&first.item.id, window, cx);
                }
            }
            SidebarMoveDirection::Out => {
                if open && !row.item.disabled {
                    self.toggle(row.item.id.clone(), cx);
                } else if let Some(parent) = &row.parent {
                    self.go_to(parent, window, cx);
                }
            }
            _ => {}
        }
        true
    }
}

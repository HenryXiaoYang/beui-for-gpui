//! The order of the tabs and the drag that changes it.

use super::{
    Content, MorphingTab,
    geometry::{Slots, moved},
};
use gpui::SharedString;
use std::collections::HashMap;

pub(super) struct State {
    pub order: Vec<SharedString>,
    /// The active tab, when uncontrolled.
    pub value: Option<SharedString>,
    pub drag: Option<Drag>,
    pub drags: usize,
    /// How often a tab was dropped. Its spring starts over then, as the drag has moved the tab
    /// already.
    pub drops: HashMap<SharedString, usize>,
    /// The panels that show, which can outlive their tabs.
    pub contents: HashMap<SharedString, Content>,
    /// The last missing active tab that was reported, and its stand-in.
    pub replaced: Option<(Option<SharedString>, SharedString)>,
}

/// A press on a tab, which becomes a drag once it has moved far enough.
#[derive(Clone)]
pub(super) struct Drag {
    pub nth: usize,
    pub id: SharedString,
    pub from: usize,
    pub to: usize,
    pub left: f32,
    pub moved: bool,
    pub released: Option<f64>,
}

const DRAG_THRESHOLD: f32 = 5.;

impl State {
    /// Keeps the order, drops the tabs that are gone and appends the new ones.
    pub fn sync(&mut self, tabs: &[MorphingTab]) {
        self.order.retain(|id| tabs.iter().any(|tab| tab.id == *id));
        for tab in tabs {
            if !self.order.contains(&tab.id) {
                self.order.push(tab.id.clone());
            }
        }
        self.drops
            .retain(|id, _| tabs.iter().any(|tab| tab.id == *id));
        // A tab that goes, or comes, while another is held would shift the slots under it. One that
        // is disabled doesn't hear any more when the pointer lets go.
        let held = |tab: &MorphingTab, drag: &Drag| tab.id == drag.id && !tab.disabled;
        if let Some(drag) = &self.drag
            && (self.order.get(drag.from) != Some(&drag.id)
                || drag.released.is_none() && !tabs.iter().any(|tab| held(tab, drag)))
        {
            self.drag = None;
        }
    }

    pub fn press(&mut self, id: &SharedString, slots: Slots) {
        if self.drag.is_some() {
            return;
        }
        if let Some(from) = self.order.iter().position(|other| other == id) {
            self.drags += 1;
            self.drag = Some(Drag {
                nth: self.drags,
                id: id.clone(),
                from,
                to: from,
                left: slots.left(from),
                moved: false,
                released: None,
            });
        }
    }

    /// Whether something changed.
    pub fn drag(&mut self, id: &SharedString, delta: f32, slots: Slots) -> bool {
        let count = self.order.len();
        let Some(drag) = self
            .drag
            .as_mut()
            .filter(|drag| drag.id == *id && drag.released.is_none())
        else {
            return false;
        };
        if !drag.moved && delta.abs() < DRAG_THRESHOLD {
            return false;
        }
        drag.moved = true;
        drag.left = (slots.left(drag.from) + delta).clamp(slots.left(0), slots.left(count - 1));
        drag.to = slots.target(drag.from, drag.left, count);
        true
    }

    pub fn release(&mut self, id: &SharedString, now: f64) {
        if let Some(drag) = self.drag.as_mut().filter(|drag| drag.id == *id) {
            if drag.moved {
                drag.released.get_or_insert(now);
            } else {
                self.drag = None;
            }
        }
    }

    /// Ends the `nth` drag. Returns the new order if it is one.
    pub fn drop(&mut self, nth: usize) -> Option<Vec<SharedString>> {
        let drag = self.drag.take_if(|drag| drag.nth == nth)?;
        *self.drops.entry(drag.id).or_default() += 1;
        self.reorder(drag.from, drag.to)
    }

    /// Moves a tab by one, unless one is being dragged.
    pub fn step(&mut self, id: &SharedString, right: bool) -> Option<Vec<SharedString>> {
        let from = self.order.iter().position(|other| other == id)?;
        let to = if right {
            from + 1
        } else {
            from.checked_sub(1)?
        };
        self.drag.is_none().then(|| self.reorder(from, to))?
    }

    fn reorder(&mut self, from: usize, to: usize) -> Option<Vec<SharedString>> {
        let order = moved(&self.order, from, to);
        (order != self.order).then(|| {
            self.order.clone_from(&order);
            order
        })
    }
}

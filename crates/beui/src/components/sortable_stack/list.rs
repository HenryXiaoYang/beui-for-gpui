//! What the parts of a list share, and everything that changes its order.

use super::{
    SortableListLabels, SortableMove,
    state::{State, auto_scroll},
};
use crate::motion;
use gpui::{App, Entity, ScrollHandle, SharedString, StyleRefinement, Window, point, px};
use std::{collections::HashMap, rc::Rc};

type Publish = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;

#[derive(Clone)]
pub(super) struct List {
    pub state: Entity<State>,
    /// Where each item is and what it is called.
    pub known: Rc<HashMap<SharedString, (usize, SharedString)>>,
    pub label: SharedString,
    pub labels: Rc<SortableListLabels>,
    pub disabled: bool,
    pub item_style: StyleRefinement,
    pub scroll: Option<ScrollHandle>,
    /// Gives the caller the items in the order of these ids.
    pub publish: Publish,
}

impl List {
    fn change(&self, next: Vec<SharedString>, window: &mut Window, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            state.live = next.clone();
            state.reordering = true;
            cx.notify();
        });
        (self.publish)(&next, window, cx);
    }

    /// Notes a move for assistive technology and to be undone.
    fn moved(&self, id: &SharedString, to: usize, before: Vec<SharedString>, cx: &mut App) {
        let item = self.known.get(id).map_or("", |(_, name)| name);
        let position = (to + 1).to_string();
        let announcement = self.labels.moved.replace("{position}", &position);
        let announcement = announcement.replace("{total}", &before.len().to_string());
        self.state.update(cx, |state, cx| {
            state.previous = Some(before);
            state.announcement = announcement.replace("{item}", item).into();
            cx.notify();
        });
    }

    pub fn move_item(
        &self,
        id: &SharedString,
        step: SortableMove,
        window: &mut Window,
        cx: &mut App,
    ) {
        let state = self.state.read(cx);
        let Some((to, next)) = state.moved(id, step).filter(|_| !self.disabled) else {
            return;
        };
        self.moved(id, to, state.live.clone(), cx);
        self.change(next, window, cx);
    }

    pub fn undo(&self, window: &mut Window, cx: &mut App) {
        let state = self.state.read(cx);
        if self.disabled || !state.can_undo() {
            return;
        }
        let Some(previous) = state.previous.clone() else {
            return;
        };
        // The button is about to be disabled.
        let mut pairs = previous.iter().zip(&state.live);
        let focus = pairs.find(|(was, is)| was != is).map(|(was, _)| was);
        let focus = focus.and_then(|id| state.handles.get(id)).cloned();
        self.state.update(cx, |state, _| {
            state.previous = None;
            state.announcement = self.labels.restored.clone();
        });
        self.change(previous, window, cx);
        if let Some(focus) = focus {
            focus.focus(window, cx);
        }
    }

    /// The pointer has moved during a press. As in `motion`, the next frame acts on it.
    pub fn moved_to(&self, at: [f32; 2], velocity: f32, window: &mut Window, cx: &mut App) {
        self.state
            .update(cx, |state, _| state.pointer = Some((at, velocity)));
        self.next_frame(window, cx);
    }

    fn next_frame(&self, window: &mut Window, cx: &mut App) {
        if self
            .state
            .update(cx, |state, _| std::mem::replace(&mut state.framed, true))
        {
            return;
        }
        let list = self.clone();
        let since = motion::now(cx);
        window.on_next_frame(move |window, cx| {
            // A frame can come without time having passed.
            if motion::now(cx) > since {
                list.frame(window, cx);
            } else {
                list.state.update(cx, |state, _| state.framed = false);
                list.next_frame(window, cx);
            }
        });
    }

    /// Brings the dragged row to the pointer, and changes the order once it has passed another.
    fn frame(&self, window: &mut Window, cx: &mut App) {
        let (velocity, next) = self.state.update(cx, |state, cx| {
            cx.notify();
            state.framed = false;
            let scrolled = std::mem::take(&mut state.scrolled);
            let velocity = state.pointer.take().map_or(0., |([x, y], velocity)| {
                state.reach(x, y);
                velocity
            });
            let heading = if velocity == 0. { scrolled } else { velocity };
            (velocity, state.follow(heading))
        });
        if let Some(next) = next.filter(|_| !self.disabled) {
            self.change(next, window, cx);
        }
        self.scroll(velocity, window, cx);
    }

    pub fn release(&self, window: &mut Window, cx: &mut App) {
        if self.state.read(cx).pointer.is_some() {
            self.frame(window, cx);
        }
        let now = motion::now(cx);
        let state = self.state.clone();
        let dropped = state.update(cx, |state, cx| {
            cx.notify();
            let (id, before) = state.release(now)?;
            let to = state.live.iter().position(|other| *other == id)?;
            (before != state.live).then_some((id, to, before))
        });
        if let Some((id, to, before)) = dropped {
            self.moved(&id, to, before, cx);
        }
    }

    /// Scrolls while a row is held near an edge. `velocity` is the pointer's.
    fn scroll(&self, velocity: f32, window: &mut Window, cx: &mut App) {
        let Some(area) = &self.scroll else {
            return;
        };
        let (bounds, was) = (area.bounds(), area.offset());
        let to = self.state.update(cx, |state, _| {
            state.dragged()?;
            let pointer = state.drag.as_ref()?.pointer;
            let (start, end) = (bounds.top().into(), bounds.bottom().into());
            let by = auto_scroll(pointer, start, end, &mut state.edge, velocity);
            let to = (was.y - px(by)).clamp(-area.max_offset().y, px(0.));
            state.scrolled = (was.y - to).into();
            Some(to)
        });
        if let Some(to) = to.filter(|to| *to != was.y) {
            area.set_offset(point(was.x, to));
            window.refresh();
            self.next_frame(window, cx);
        }
    }
}

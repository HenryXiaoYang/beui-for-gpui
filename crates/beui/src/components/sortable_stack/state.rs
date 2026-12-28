//! The order of the rows, what Undo returns to, and where each row is on its way to its place.

use crate::motion::{SPRING_REBOUND, spring_at};
use gpui::{FocusHandle, SharedString};
use std::collections::{HashMap, HashSet};

/// How far the pointer moves before a press becomes a drag, in any direction.
const THRESHOLD: f32 = 3.;

#[derive(Default)]
pub(super) struct State {
    /// The order that shows, or that the caller has been asked for since.
    pub live: Vec<SharedString>,
    pub previous: Option<Vec<SharedString>>,
    pub announcement: SharedString,
    pub rows: HashMap<SharedString, Row>,
    pub handles: HashMap<SharedString, FocusHandle>,
    pub drag: Option<Drag>,
    /// The group's top edge in the window, when it was last laid out.
    pub top: f32,
    pub view: gpui::Size<gpui::Pixels>,
    /// The order has changed and the rows are not laid out in it yet.
    pub reordering: bool,
    /// Which edge of the scroll area the pointer has gone for: -1 is the start.
    pub edge: f32,
    /// Where the pointer has gone since the last frame, and its speed.
    pub pointer: Option<([f32; 2], f32)>,
    /// How far the last frame scrolled.
    pub scrolled: f32,
    /// The next frame is taken care of.
    pub framed: bool,
    /// The handle that has focus, and whether it shows a ring.
    pub focused: Option<(SharedString, bool)>,
}

/// A press on a handle. Heights are measured from the top of the group, so that they stay right
/// while something scrolls it.
pub(super) struct Drag {
    pub id: SharedString,
    /// Where it was pressed in the window.
    pub press: [f32; 2],
    start: f32,
    /// Where the pointer is now, in the window.
    pub pointer: f32,
    /// How far the row was from its place when it was pressed, less where its place has gone since.
    origin: f32,
    /// The order before, once it has moved far enough.
    pub before: Option<Vec<SharedString>>,
}

#[derive(Default)]
pub(super) struct Row {
    /// Top and height of its place in the group.
    pub slot: Option<[f32; 2]>,
    /// How far a drag has taken it from there.
    pub y: f32,
    /// When it was let go, and from how far away.
    release: Option<(f64, f32)>,
    /// How far from its new place it was when the order changed, and how far it still is.
    pub from: f32,
    pub at: f32,
    /// How often its place has changed.
    pub trips: usize,
}

/// Where [`SortableItems::move_item`](super::SortableItems::move_item) takes an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortableMove {
    /// One place towards the start. The first item stays.
    Up,
    /// One place towards the end. The last item stays.
    Down,
    /// To the start of the list.
    First,
    /// To the end of the list.
    Last,
}

impl State {
    /// Takes over the order to show, and forgets what is no longer in it.
    pub fn sync(&mut self, ids: Vec<SharedString>) {
        if self.live == ids {
            return;
        }
        let known: HashSet<_> = ids.iter().collect();
        self.rows.retain(|id, _| known.contains(id));
        self.handles.retain(|id, _| known.contains(id));
        self.drag.take_if(|drag| !known.contains(&drag.id));
        self.live = ids;
        let previous = self.previous.take();
        self.remember(previous);
    }

    /// Notes the order that Undo returns to, unless rows have come or gone since.
    pub fn remember(&mut self, previous: Option<Vec<SharedString>>) {
        let live: HashSet<_> = self.live.iter().collect();
        self.previous = previous.filter(|previous| {
            previous.len() == live.len() && previous.iter().all(|id| live.contains(id))
        });
    }

    pub fn can_undo(&self) -> bool {
        self.previous
            .as_ref()
            .is_some_and(|previous| *previous != self.live)
    }

    /// The order with `id` moved, if that changes anything.
    pub fn moved(
        &self,
        id: &SharedString,
        step: SortableMove,
    ) -> Option<(usize, Vec<SharedString>)> {
        let from = self.live.iter().position(|other| other == id)?;
        let last = self.live.len() - 1;
        let to = match step {
            SortableMove::Up => from.checked_sub(1)?,
            SortableMove::Down => from + 1,
            SortableMove::First => 0,
            SortableMove::Last => last,
        };
        if to > last || to == from {
            return None;
        }
        let mut next = self.live.clone();
        let id = next.remove(from);
        next.insert(to, id);
        Some((to, next))
    }

    pub fn press(&mut self, id: &SharedString, press: [f32; 2], now: f64) {
        let Some(row) = self.rows.get_mut(id) else {
            return;
        };
        // One on its way back stops under the pointer.
        row.settle(now);
        row.release = None;
        self.edge = 0.;
        self.drag = Some(Drag {
            id: id.clone(),
            press,
            start: press[1] - self.top,
            pointer: press[1],
            origin: row.y,
            before: None,
        });
    }

    /// Whether this makes the press a drag.
    pub fn reach(&mut self, x: f32, y: f32) -> bool {
        let live = &self.live;
        let Some(drag) = &mut self.drag else {
            return false;
        };
        drag.pointer = y;
        let far = (x - drag.press[0]).hypot(y - drag.press[1]) >= THRESHOLD;
        let begins = drag.before.is_none() && far;
        if begins {
            drag.before = Some(live.clone());
            // Picks it up from where it shows, also when it was gliding.
            if let Some(row) = self.rows.get_mut(&drag.id) {
                drag.origin += std::mem::take(&mut row.at);
                row.from = 0.;
            }
        }
        begins
    }

    /// Brings the dragged row to the pointer. Returns another order once its edge has passed the
    /// middle of the row that it moves towards.
    pub fn follow(&mut self, velocity: f32) -> Option<Vec<SharedString>> {
        let top = self.top;
        let drag = self.drag.as_ref().filter(|drag| drag.before.is_some())?;
        let row = self.rows.get_mut(&drag.id)?;
        row.y = drag.origin + drag.pointer - top - drag.start;
        if velocity == 0. || self.reordering {
            return None;
        }
        let y = row.y;
        let [top, height] = row.slot?;
        let step = if velocity > 0. {
            SortableMove::Down
        } else {
            SortableMove::Up
        };
        let (_, next) = self.moved(&drag.id, step)?;
        let at = self.live.iter().position(|id| *id == drag.id)?;
        let other = if velocity > 0. { at + 1 } else { at - 1 };
        let [other, tall] = self.rows.get(&self.live[other])?.slot?;
        let middle = other + tall / 2.;
        let passed = if velocity > 0. {
            top + height + y > middle
        } else {
            top + y < middle
        };
        passed.then_some(next)
    }

    /// Ends the press. Returns what was dragged and the order before, if it was a drag.
    pub fn release(&mut self, now: f64) -> Option<(SharedString, Vec<SharedString>)> {
        let drag = self.drag.take()?;
        if let Some(row) = self.rows.get_mut(&drag.id) {
            row.release = Some((now, row.y));
        }
        drag.before.map(|before| (drag.id, before))
    }

    pub fn dragged(&self) -> Option<&SharedString> {
        let drag = self.drag.as_ref()?;
        drag.before.is_some().then_some(&drag.id)
    }

    /// Notes where a row's place is now. Another place than before is one to glide to, from where
    /// the row shows, at rest. A dragged row stays under the pointer instead.
    pub fn place(&mut self, id: &SharedString, slot: [f32; 2], jump: bool) {
        let dragged = self.dragged() == Some(id);
        let row = self.rows.entry(id.clone()).or_default();
        let Some(old) = row.slot.replace(slot) else {
            return;
        };
        let by = old[0] - slot[0];
        if jump {
            (row.from, row.at) = (0., 0.);
        } else if by.abs() > 0.01 {
            if dragged {
                row.y += by;
                if let Some(drag) = &mut self.drag {
                    drag.origin += by;
                }
            } else {
                row.at += by;
                row.from = row.at;
                row.trips += 1;
            }
        }
    }
}

impl Row {
    /// Moves a row that was let go. Returns whether it is still on its way back.
    pub fn settle(&mut self, now: f64) -> bool {
        let Some((since, from)) = self.release else {
            return false;
        };
        let t = (now - since) as f32;
        self.y = from * rebound(t);
        // `motion` ends it within a pixel, and the rest is a jump.
        if t > 0. && self.y.abs() <= 1. {
            self.y = 0.;
            self.release = None;
        }
        self.release.is_some()
    }
}

/// What is left at `t` of the way back at the end of a drag. It sets off at rest, however fast the
/// row was thrown.
fn rebound(t: f32) -> f32 {
    spring_at(SPRING_REBOUND, 1., 0., t).0
}

/// How far a scroll area goes in one frame with the pointer at `at`, which is negative near its
/// start. `heading` is where the pointer is going: scrolling only sets in on the way to an edge.
pub(super) fn auto_scroll(at: f32, start: f32, end: f32, edge: &mut f32, heading: f32) -> f32 {
    const NEAR: f32 = 50.;
    const FASTEST: f32 = 25.;
    let (side, distance) = match (at - start, end - at) {
        (distance, _) if distance < NEAR => (-1., distance),
        (_, distance) if distance < NEAR => (1., distance),
        _ => {
            *edge = 0.;
            return 0.;
        }
    };
    if *edge != side {
        if heading * side <= 0. {
            return 0.;
        }
        *edge = side;
    }
    side * FASTEST * (1. - distance / NEAR).powi(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> State {
        let mut state = State::default();
        state.sync(["a", "b", "c"].map(Into::into).to_vec());
        layout(&mut state);
        state
    }

    /// Rows 60 high, 10 apart.
    fn layout(state: &mut State) {
        for (nth, id) in state.live.clone().iter().enumerate() {
            state.place(id, [70. * nth as f32, 60.], false);
        }
        state.reordering = false;
    }

    fn drag(state: &mut State, y: f32, velocity: f32) -> Option<String> {
        state.reach(0., y);
        let next = state.follow(velocity)?;
        state.live = next;
        state.reordering = true;
        Some(state.live.concat())
    }

    #[test]
    fn rows_trade_places_at_the_middle_of_the_next() {
        let mut state = state();
        let a: SharedString = "a".into();
        state.press(&a, [0., 10.], 0.);
        assert_eq!(drag(&mut state, 12., 1.), None);
        assert_eq!(state.dragged(), None, "not far enough to be a drag");
        assert_eq!(drag(&mut state, 50., 1.), None);
        assert_eq!(state.rows[&a].y, 40.);
        assert_eq!(drag(&mut state, 51., -1.), None, "nothing above");
        assert_eq!(drag(&mut state, 51., 1.).as_deref(), Some("bac"));
        assert_eq!(drag(&mut state, 130., 1.), None, "not laid out yet");
        layout(&mut state);
        assert_eq!(state.rows[&a].y, 50., "stays under the pointer");
        assert_eq!((state.rows["b"].at, state.rows["b"].trips), (70., 1));
        assert_eq!(drag(&mut state, 130., 1.).as_deref(), Some("bca"));
        let (id, before) = state.release(0.).expect("a drag");
        assert_eq!((id, before.concat()), (a, "abc".into()));
    }

    #[test]
    fn a_released_row_returns_and_can_be_caught() {
        let mut state = state();
        let a: SharedString = "a".into();
        state.press(&a, [0., 0.], 0.);
        drag(&mut state, 16., 1.);
        state.release(1.);
        let row = state.rows.get_mut(&a).expect("a row");
        assert!(row.settle(1.016));
        assert!((row.y - 15.6668).abs() < 1e-3, "{}", row.y);
        state.press(&a, [0., 5.], 1.1);
        let caught = state.rows[&a].y;
        assert!(caught < 13. && caught > 5.);
        state.reach(0., 25.);
        state.follow(0.);
        assert_eq!(state.rows[&a].y, caught + 20.);
        state.release(2.);
        let row = state.rows.get_mut(&a).expect("a row");
        assert!(!row.settle(3.) && row.y == 0.);
    }

    #[test]
    fn a_place_that_changes_again_is_reached_from_halfway() {
        let mut state = state();
        state.live.swap(0, 1);
        layout(&mut state);
        assert_eq!((state.rows["a"].at, state.rows["b"].at), (-70., 70.));
        state.rows.get_mut("a").expect("a row").at = -30.;
        state.live.swap(0, 1);
        layout(&mut state);
        assert_eq!((state.rows["a"].from, state.rows["a"].trips), (40., 2));
        state.place(&"a".into(), [5., 60.], true);
        assert_eq!(state.rows["a"].at, 0.);
    }

    #[test]
    fn steps_stop_at_the_ends() {
        let state = state();
        let moved = |id: &'static str, step| {
            state
                .moved(&id.into(), step)
                .map(|(to, next)| (to, next.concat()))
        };
        assert_eq!(moved("a", SortableMove::Up), None);
        assert_eq!(moved("a", SortableMove::First), None);
        assert_eq!(moved("c", SortableMove::Down), None);
        assert_eq!(moved("missing", SortableMove::Down), None);
        assert_eq!(moved("b", SortableMove::Up), Some((0, "bac".into())));
        assert_eq!(moved("a", SortableMove::Last), Some((2, "bca".into())));
        assert_eq!(moved("c", SortableMove::First), Some((0, "cab".into())));
    }

    #[test]
    fn undo_is_for_the_same_items_only() {
        let mut state = state();
        state.previous = Some(state.live.clone());
        assert!(!state.can_undo());
        state.sync(["b", "a", "c"].map(Into::into).to_vec());
        assert!(state.can_undo());
        state.sync(["b", "a"].map(Into::into).to_vec());
        assert!(!state.can_undo() && state.previous.is_none());
    }

    #[test]
    fn scrolling_sets_in_towards_an_edge_and_then_lasts() {
        let mut edge = 0.;
        assert_eq!(auto_scroll(190., 0., 200., &mut edge, -1.), 0.);
        assert_eq!(auto_scroll(175., 0., 200., &mut edge, 1.), 6.25);
        assert_eq!(auto_scroll(175., 0., 200., &mut edge, 0.), 6.25);
        assert_eq!(auto_scroll(100., 0., 200., &mut edge, 1.), 0.);
        assert_eq!(
            (edge, auto_scroll(0., 0., 200., &mut edge, -1.)),
            (0., -25.)
        );
    }
}

//! What a message in a scroller remembers while it is out of view, where GPUI forgets it.

use super::ambient::within;
use crate::prelude::*;
use gpui::{AnyEntity, Entity, GlobalElementId};
use std::{any::TypeId, cell::RefCell, collections::HashMap, rc::Rc};

type Kept = Rc<RefCell<HashMap<(GlobalElementId, TypeId), AnyEntity>>>;

#[derive(Clone, Default)]
pub(crate) struct ScrolledRow {
    /// Whether it has been there for a while. If it comes back into view it is new to GPUI, but has
    /// made its entrance before.
    pub(crate) settled: bool,
    kept: Kept,
}

thread_local! {
    static ROW: RefCell<Option<ScrolledRow>> = const { RefCell::new(None) };
}

impl ScrolledRow {
    pub(crate) fn within<R>(&self, run: impl FnOnce() -> R) -> R {
        within(&ROW, Some(self.clone()), run)
    }
}

/// Whether what is being rendered is in a message that has made its entrance.
pub(crate) fn settled() -> bool {
    ROW.with_borrow(|row| row.as_ref().is_some_and(|row| row.settled))
}

/// `Window::use_keyed_state` for what the reader has done, such as unfolding something. In a
/// message of a scroller it lasts as long as the message does.
pub(crate) fn use_lasting_state<S: 'static>(
    key: impl Into<ElementId>,
    window: &mut Window,
    cx: &mut App,
    init: impl FnOnce(&mut Window, &mut gpui::Context<S>) -> S,
) -> Entity<S> {
    let key = key.into();
    let Some(kept) = ROW.with_borrow(|row| row.as_ref().map(|row| row.kept.clone())) else {
        return window.use_keyed_state(key, cx, init);
    };
    let id = window.with_global_id(key.clone(), |id, _| (id.clone(), TypeId::of::<S>()));
    let known = kept.borrow().get(&id).cloned();
    if let Some(state) = known.and_then(|state| state.downcast().ok()) {
        return state;
    }
    let state = window.use_keyed_state(key, cx, init);
    kept.borrow_mut().insert(id, state.clone().into_any());
    state
}

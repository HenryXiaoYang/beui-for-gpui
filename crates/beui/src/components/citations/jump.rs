//! How a marker finds the list it leads to.

use crate::{prelude::*, shared::agent::Toggle};
use gpui::{Entity, Global, WeakEntity};
use std::collections::HashMap;

/// What markers know of a list, and what they tell it.
pub(super) struct Target {
    /// `None` when the list can't be folded.
    toggle: Option<Toggle>,
    /// The source a marker led to last.
    pub(super) highlighted: Option<SharedString>,
    /// Whether its row still has to be brought into view.
    pub(super) pending: bool,
}

/// Lists by their prefixes.
#[derive(Default)]
struct Lists(HashMap<SharedString, WeakEntity<Target>>);

impl Global for Lists {}

/// The state markers reach through `prefix`.
pub(super) fn target(
    prefix: Option<&SharedString>,
    toggle: Option<&Toggle>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<Target> {
    let target = window.use_keyed_state("target", cx, |_, _| Target {
        toggle: None,
        highlighted: None,
        pending: false,
    });
    target.update(cx, |target, _| target.toggle = toggle.cloned());
    if let Some(prefix) = prefix {
        let lists = &mut cx.default_global::<Lists>().0;
        let known = lists.get(prefix).is_some_and(|known| *known == target);
        if !known {
            lists.retain(|_, list| list.upgrade().is_some());
            lists.insert(prefix.clone(), target.downgrade());
        }
    }
    target
}

/// Opens the list with this prefix and lights the row of `citation_id`.
pub(super) fn reveal(
    prefix: &SharedString,
    citation_id: &SharedString,
    window: &mut Window,
    cx: &mut App,
) {
    let lists = &cx.default_global::<Lists>().0;
    let Some(target) = lists.get(prefix).and_then(WeakEntity::upgrade) else {
        return;
    };
    if let Some(toggle) = target.read(cx).toggle.clone() {
        toggle.set(true, window, cx);
    }
    target.update(cx, |target, cx| {
        target.highlighted = Some(citation_id.clone());
        target.pending = true;
        cx.notify();
    });
}

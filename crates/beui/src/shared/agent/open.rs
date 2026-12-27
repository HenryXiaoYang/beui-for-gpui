//! What agent components remember between renders: whether they are open, and a recent copy.

use super::{icon_swap, use_lasting_state};
use crate::prelude::*;
use gpui::{ClipboardItem, Entity, Task};
use std::{rc::Rc, time::Duration};

pub(crate) type OnOpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// The `open`, `default_open` and `on_open_change` props.
#[derive(Clone, Default)]
pub(crate) struct Openness {
    pub(crate) open: Option<bool>,
    pub(crate) default_open: bool,
    pub(crate) on_open_change: Option<OnOpenChange>,
}

/// Whether something is open now, and how to change that.
#[derive(Clone)]
pub(crate) struct Toggle {
    pub(crate) open: bool,
    /// How often it has opened. Content that folds under the pointer never hears it leave, so put
    /// this in the id of its pointer state.
    pub(crate) opened: usize,
    /// `None` when the caller keeps the state.
    own: Option<Entity<bool>>,
    on_open_change: Option<OnOpenChange>,
}

impl Toggle {
    fn now(&self, cx: &App) -> bool {
        // Two clicks can arrive before the next frame.
        self.own.as_ref().map_or(self.open, |own| *own.read(cx))
    }

    pub(crate) fn set(&self, open: bool, window: &mut Window, cx: &mut App) {
        if open == self.now(cx) {
            return;
        }
        if let Some(own) = &self.own {
            own.write(cx, open);
        }
        if let Some(on_open_change) = &self.on_open_change {
            on_open_change(open, window, cx);
        }
    }

    pub(crate) fn toggle(&self, window: &mut Window, cx: &mut App) {
        self.set(!self.now(cx), window, cx);
    }
}

impl Openness {
    pub(crate) fn resolve(self, window: &mut Window, cx: &mut App) -> Toggle {
        let own = use_lasting_state("open", window, cx, |_, _| self.default_open);
        let open = self.open.unwrap_or(*own.read(cx));
        Toggle {
            open,
            opened: count_opened(open, window, cx),
            own: self.open.is_none().then_some(own),
            on_open_change: self.on_open_change,
        }
    }

    /// Opens or closes by itself when `status` changes, as `decide(before, now)` says, in the same
    /// frame. `initial` is the status taken as already seen on the first render.
    pub(crate) fn follow<S: Clone + PartialEq + 'static>(
        self,
        status: &S,
        initial: S,
        decide: impl FnOnce(&S, &S) -> Option<bool>,
        window: &mut Window,
        cx: &mut App,
    ) -> Toggle {
        let mut toggle = self.resolve(window, cx);
        let seen = use_lasting_state("seen-status", window, cx, |_, _| initial);
        if seen.read(cx) == status {
            return toggle;
        }
        let before = seen.update(cx, |seen, _| std::mem::replace(seen, status.clone()));
        let Some(open) = decide(&before, status).filter(|&open| open != toggle.open) else {
            return toggle;
        };
        if let Some(own) = &toggle.own {
            own.update(cx, |own, _| *own = open);
            toggle.open = open;
            toggle.opened = count_opened(open, window, cx);
        }
        if let Some(on_open_change) = toggle.on_open_change.clone() {
            // The caller may change what it is rendering from.
            window.defer(cx, move |window, cx| on_open_change(open, window, cx));
        }
        toggle
    }
}

fn count_opened(open: bool, window: &mut Window, cx: &mut App) -> usize {
    let state = window.use_keyed_state("opened", cx, |_, _| (false, 0));
    state.update(cx, |(before, count), _| {
        *count += usize::from(open && !*before);
        *before = open;
        *count
    })
}

/// How long "Copied" shows.
const COPIED: Duration = Duration::from_millis(1600);

/// A copy action, and whether it was used a moment ago.
#[derive(Clone)]
pub(crate) struct CopyState {
    pub(crate) copied: bool,
    /// Turns it off again.
    timer: Entity<Option<Task<()>>>,
}

pub(crate) fn copy_state(window: &mut Window, cx: &mut App) -> CopyState {
    let timer = window.use_keyed_state("copied", cx, |_, _| None);
    CopyState {
        copied: timer.read(cx).is_some(),
        timer,
    }
}

pub(crate) type OnCopy = Rc<dyn Fn(&mut Window, &mut App)>;

impl CopyState {
    /// Two sheets, and for a moment a check.
    pub(crate) fn icon(&self, id: &'static str, window: &mut Window, cx: &mut App) -> gpui::Div {
        let key = if self.copied { "copied" } else { "copy" };
        icon_swap(id, key, window, cx, |key, _, _| {
            if key == "copied" {
                lucide::CHECK.size_3p5()
            } else {
                lucide::COPY.size_3p5()
            }
        })
    }

    /// Runs `on_copy`, or else puts `text` on the clipboard.
    pub(crate) fn copy(
        &self,
        text: Option<&SharedString>,
        on_copy: Option<&OnCopy>,
        window: &mut Window,
        cx: &mut App,
    ) {
        match (on_copy, text) {
            (Some(on_copy), _) => on_copy(window, cx),
            (None, Some(text)) => {
                cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
            }
            (None, None) => return,
        }
        self.timer.update(cx, |timer, cx| {
            *timer = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(COPIED).await;
                this.update(cx, |timer, cx| {
                    *timer = None;
                    cx.notify();
                })
                .ok();
            }));
            cx.notify();
        });
    }
}

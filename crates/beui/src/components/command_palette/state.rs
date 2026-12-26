//! What a palette remembers between frames.

use super::{OnSelect, list::Listing, search::Index};
use crate::{field::Field, prelude::*};
use gpui::{
    Context, Entity, FocusHandle, Focusable as _, ScrollHandle, Subscription, WeakFocusHandle,
};
use std::rc::Rc;

pub(super) struct Palette {
    pub open: bool,
    /// Whether it was open as of the last render.
    pub was_open: bool,
    pub field: Entity<Field>,
    pub panel: FocusHandle,
    /// Whether focus is the palette's to keep, and what had it before.
    holds_focus: bool,
    restore: Option<WeakFocusHandle>,
    pub index: Index,
    pub listing: Option<Rc<Listing>>,
    /// The row the keyboard or the pointer last moved to, and the query it was in the list of.
    pub cursor: Option<(SharedString, String)>,
    pub recents: Vec<SharedString>,
    pub scroll: ScrollHandle,
    /// What was last scrolled into view: the active row, its place, and the list it is in.
    pub shown: Option<(usize, f32, usize, String)>,
    /// The row that has focus itself, as last rendered.
    pub focused: Option<SharedString>,
    /// What the shortcut does, as last rendered.
    pub shortcut: SharedString,
    pub toggle: Option<OnSelect>,
    _subscriptions: [Subscription; 2],
}

impl Palette {
    pub fn new(
        open: bool,
        recents: Vec<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let field = cx.new(|cx| Field::new(window, cx));
        let (this, handle) = (cx.weak_entity(), window.window_handle());
        let subscriptions = [
            cx.observe(&field, |_, _, cx| cx.notify()),
            // Ahead of everything else, as nothing around the palette may take its shortcut.
            cx.intercept_keystrokes(move |event, window, cx| {
                let keys = event.keystroke.modifiers;
                if window.window_handle() != handle || !(keys.platform || keys.control) {
                    return;
                }
                let toggle = this
                    .read_with(cx, |this, _| {
                        let pressed = event.keystroke.key.eq_ignore_ascii_case(&this.shortcut);
                        this.toggle.clone().filter(|_| pressed)
                    })
                    .ok()
                    .flatten();
                if let Some(toggle) = toggle {
                    cx.stop_propagation();
                    toggle(window, cx);
                }
            }),
        ];
        Self {
            open,
            was_open: false,
            field,
            panel: cx.focus_handle(),
            holds_focus: false,
            restore: None,
            index: Index::default(),
            listing: None,
            cursor: None,
            recents,
            scroll: ScrollHandle::new(),
            shown: None,
            focused: None,
            shortcut: SharedString::default(),
            toggle: None,
            _subscriptions: subscriptions,
        }
    }

    /// Starts a fresh session as the palette opens, and gives focus back as it starts to close.
    pub fn follow(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !std::mem::replace(&mut self.was_open, open) && open {
            self.field.update(cx, |field, cx| field.set_text("", cx));
            self.cursor = None;
            self.shown = None;
            self.scroll = ScrollHandle::new();
        }
        if !open && self.holds_focus {
            cx.defer_in(window, |this, window, cx| this.give_focus_back(window, cx));
        }
        if !open {
            return;
        }
        // What had focus may be gone, such as a row that was filtered out. Then nothing has it, or
        // what is around the panel.
        let around = self.panel.within_focused(window, cx) && !self.panel.is_focused(window);
        if !self.holds_focus || around || window.focused(cx).is_none() {
            // Its element has to be painted before it can take focus, and a menu that opened the
            // palette gives focus back first.
            cx.defer_in(window, |_, window, cx| {
                cx.defer_in(window, |this, window, cx| this.take_focus(window, cx));
            });
        }
    }

    fn take_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.was_open {
            return;
        }
        if !std::mem::replace(&mut self.holds_focus, true) {
            self.restore = window.focused(cx).map(|focus| focus.downgrade());
        }
        self.field.focus_handle(cx).focus(window, cx);
    }

    /// Lets focus go back to where it was, unless it has gone elsewhere.
    pub fn give_focus_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let kept = window.focused(cx).is_none() || self.panel.contains_focused(window, cx);
        if !std::mem::take(&mut self.holds_focus) || !kept {
            return;
        }
        match self.restore.take().and_then(|focus| focus.upgrade()) {
            Some(focus) => focus.focus(window, cx),
            None => window.blur(cx),
        }
    }
}

/// Which of `ids` is active: the cursor's, or the first once the query has moved on or the row has
/// left.
pub(super) fn active_row(
    ids: &[SharedString],
    query: &str,
    cursor: &Option<(SharedString, String)>,
) -> Option<usize> {
    let (id, placed) = cursor.as_ref()?;
    (placed == query).then(|| ids.iter().position(|row| row == id))?
}

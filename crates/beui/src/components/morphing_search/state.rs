//! What a search remembers between frames.

use super::{Handler, OnText, motion_parts::Cursor};
use crate::{
    field::{Field, FieldEvent},
    prelude::*,
};
use gpui::{
    Context, Entity, FocusHandle, Focusable as _, ScrollHandle, Subscription, WeakEntity,
    WeakFocusHandle,
};

pub(super) struct Search {
    pub open: bool,
    /// Whether it was open as of the last render.
    pub was_open: bool,
    pub field: Entity<Field>,
    pub trigger: FocusHandle,
    pub panel: FocusHandle,
    /// Whether focus is the panel's to keep, and what had it before.
    holds_focus: bool,
    restore: Option<WeakFocusHandle>,
    pub cursor: Cursor,
    /// What was last searched, which a leaving panel goes on showing.
    pub query: String,
    pub scroll: ScrollHandle,
    /// The active row and the query as of the last scroll into view.
    pub shown: Option<(usize, String)>,
    /// Whether the active row became that by taking focus, since the last render.
    pub row_focused: bool,
    /// What the shortcut does while the search is closed, as last rendered.
    pub shortcut: SharedString,
    pub show: Option<Handler>,
    pub on_query_change: Option<OnText>,
    _subscriptions: [Subscription; 2],
}

impl Search {
    pub fn new(open: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| Field::new(window, cx));
        let (this, handle) = (cx.weak_entity(), window.window_handle());
        let subscriptions = [
            cx.subscribe_in(&field, window, |this, field, event, window, cx| {
                cx.notify();
                if let (FieldEvent::Change, Some(report)) = (event, this.on_query_change.clone()) {
                    let query = field.read(cx).text().to_string();
                    window.defer(cx, move |window, cx| report(&query, window, cx));
                }
            }),
            cx.intercept_keystrokes(move |event, window, cx| {
                let keystroke = &event.keystroke;
                // Text fields say what they are in their key context.
                let typing = event.context_stack.iter().any(|context| {
                    ["Input", "Editor"]
                        .iter()
                        .any(|name| context.contains(name))
                });
                if window.window_handle() != handle || keystroke.modifiers.modified() || typing {
                    return;
                }
                let show = this
                    .read_with(cx, |this, _| {
                        let pressed = keystroke.key.eq_ignore_ascii_case(&this.shortcut);
                        this.show.clone().filter(|_| pressed)
                    })
                    .ok()
                    .flatten();
                if let Some(show) = show {
                    cx.stop_propagation();
                    show(window, cx);
                }
            }),
        ];
        Self {
            open,
            was_open: false,
            field,
            trigger: cx.focus_handle(),
            panel: cx.focus_handle(),
            holds_focus: false,
            restore: None,
            cursor: Cursor::default(),
            query: String::new(),
            scroll: ScrollHandle::new(),
            shown: None,
            row_focused: false,
            shortcut: SharedString::default(),
            show: None,
            on_query_change: None,
            _subscriptions: subscriptions,
        }
    }

    /// Starts a fresh session as the panel opens, and gives focus back as it starts to close.
    pub fn follow(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !std::mem::replace(&mut self.was_open, open) && open {
            self.field.update(cx, |field, cx| field.set_text("", cx));
            self.cursor = Cursor::default();
            self.shown = None;
            self.scroll = ScrollHandle::new();
            if let Some(report) = self.on_query_change.clone() {
                window.defer(cx, move |window, cx| report("", window, cx));
            }
        }
        if !open {
            if self.holds_focus {
                cx.defer_in(window, |this, window, cx| this.give_focus_back(window, cx));
            }
            return;
        }
        // What had focus may be gone, such as a row that was filtered out. Then nothing has it, or
        // what is around the panel.
        let around = self.panel.within_focused(window, cx) && !self.panel.is_focused(window);
        if !self.holds_focus || around || window.focused(cx).is_none() {
            // Its element has to be painted before it can take focus, and a menu that opened the
            // panel gives focus back first.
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
        let restore = self.restore.take().and_then(|focus| focus.upgrade());
        restore
            .unwrap_or_else(|| self.trigger.clone())
            .focus(window, cx);
    }
}

/// Lets Tab reach a row, which makes it the active one.
pub(super) struct RowFocus {
    pub handle: FocusHandle,
    _subscription: Subscription,
}

impl RowFocus {
    pub fn new(
        id: SharedString,
        search: WeakEntity<Search>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let handle = cx.focus_handle();
        let subscription = cx.on_focus(&handle, window, move |_, window, cx| {
            let (id, search) = (id.clone(), search.clone());
            // GPUI is drawing now, which would lose the notification.
            window.defer(cx, move |_, cx| {
                search
                    .update(cx, |search, cx| {
                        search.cursor = Cursor::at(&id, &search.query);
                        search.row_focused = true;
                        cx.notify();
                    })
                    .ok();
            });
        });
        Self {
            handle,
            _subscription: subscription,
        }
    }
}

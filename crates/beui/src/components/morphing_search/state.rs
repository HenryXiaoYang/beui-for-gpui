//! What a search remembers between frames.

use super::{Handler, OnText, motion_parts::Cursor};
use crate::{
    field::{Field, FieldEvent},
    modal::HeldFocus,
    prelude::*,
};
use gpui::{Context, Entity, FocusHandle, Focusable as _, ScrollHandle, Subscription, WeakEntity};

pub(super) struct Search {
    pub open: bool,
    /// Whether it was open as of the last render.
    pub was_open: bool,
    pub field: Entity<Field>,
    pub trigger: FocusHandle,
    pub panel: FocusHandle,
    focus: HeldFocus,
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
            focus: HeldFocus::default(),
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
            if self.focus.is_held() {
                cx.defer_in(window, |this, window, cx| this.give_focus_back(window, cx));
            }
            return;
        }
        if self.focus.is_missing(&self.panel, window, cx) {
            // Its element has to be painted before it can take focus, and a menu that opened the
            // panel gives focus back first.
            cx.defer_in(window, |_, window, cx| {
                cx.defer_in(window, |this, window, cx| this.take_focus(window, cx));
            });
        }
    }

    fn take_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.was_open {
            let field = self.field.focus_handle(cx);
            self.focus.take(&field, window, cx);
        }
    }

    /// Lets focus go back to where it was, unless it has gone elsewhere.
    pub fn give_focus_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let trigger = Some(&self.trigger);
        self.focus.give_back(&self.panel, trigger, window, cx);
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

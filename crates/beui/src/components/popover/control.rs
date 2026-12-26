//! Opening and closing, which both popovers do alike.

use crate::{
    interaction::BoundsTracker,
    overlay::{Dismiss, Overlay},
    prelude::*,
};
use gpui::{
    ClickEvent, Div, Entity, FocusHandle, FontWeight, HoverListenerMode, KeyDownEvent, Role,
    Stateful, Task, TextAlign, accesskit::HasPopup,
};
use std::{rc::Rc, time::Duration};

/// A pointer that crosses the trigger on its way elsewhere should not open the panel.
const HOVER_OPEN_DELAY: Duration = Duration::from_millis(100);
/// Long enough to get across the gap between trigger and panel.
const HOVER_CLOSE_DELAY: Duration = Duration::from_millis(120);

type OnOpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type Content = Box<dyn FnOnce(&PopoverHandle, &mut Window, &mut App) -> AnyElement>;

/// What a popover tells its trigger and its content, and how they close it. Clone it into
/// listeners.
///
/// Focus returns to [`focus_handle`](Self::focus_handle) when the popover closes, so the trigger
/// should track it: `Button::new("edit").track_focus(&popover.focus_handle)`, or
/// [`attach`](Self::attach) for an element of your own. A button also takes
/// `.opens(HasPopup::Dialog, popover.open)` for assistive technology.
#[derive(Clone)]
pub struct PopoverHandle {
    /// Whether the popover is open, to style the trigger by.
    pub open: bool,
    /// The trigger's focus, for it to track. Without that the trigger can't be reached by keyboard,
    /// and doesn't get the focus back on closing.
    pub focus_handle: FocusHandle,
    state: Entity<State>,
    controlled: bool,
    on_open_change: Option<OnOpenChange>,
}

struct State {
    /// While it isn't controlled.
    open: bool,
    /// As last rendered.
    was_open: bool,
    /// A key on the trigger opened it, so the panel takes the focus.
    by_key: bool,
    /// The pointer is on the trigger.
    over: bool,
    /// The trigger had the focus when last rendered.
    focused: bool,
    /// Whether it is waiting to open or to close.
    waiting: Option<(bool, Task<()>)>,
    panel: FocusHandle,
}

impl PopoverHandle {
    /// Makes `element` a button that takes focus and says whether the popover is open. Give it an
    /// `aria_label`: assistive technology doesn't name it by the text in it.
    pub fn attach(&self, element: Stateful<Div>) -> Stateful<Div> {
        element
            .track_focus(&self.focus_handle)
            .role(Role::Button)
            .aria_expanded(self.open)
            .aria(|node| node.set_has_popup(HasPopup::Dialog))
    }

    /// Closes it, or asks its owner to if it is controlled. Calls `on_open_change` with `false`
    /// either way, also when it is closed already.
    pub fn close(&self, window: &mut Window, cx: &mut App) {
        self.set_open(false, window, cx);
    }

    /// Opens or closes it. A controlled popover asks its owner to.
    pub fn set_open(&self, open: bool, window: &mut Window, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            state.waiting = None;
            if !self.controlled {
                state.open = open;
            }
            cx.notify();
        });
        if let Some(on_open_change) = &self.on_open_change {
            on_open_change(open, window, cx);
        }
    }

    /// Focus on the panel, or on something in it.
    pub(super) fn panel(&self, cx: &App) -> FocusHandle {
        self.state.read(cx).panel.clone()
    }

    /// Whether the panel should take the focus now that it is there. Says so once.
    pub(super) fn takes_focus(&self, cx: &mut App) -> bool {
        self.state
            .update(cx, |state, _| std::mem::take(&mut state.by_key))
    }

    /// The pointer came to rest on the trigger or the panel, or left it.
    pub(super) fn hover(&self, over: bool, window: &mut Window, cx: &mut App) {
        let state = self.state.read(cx);
        let (open, waiting) = (state.was_open, state.waiting.as_ref());
        if over && !open && matches!(waiting, Some((true, _))) {
            return;
        }
        // Coming back to a panel that is about to close keeps it, and so on.
        let waiting = (over != open).then(|| {
            let delay = if over {
                HOVER_OPEN_DELAY
            } else {
                HOVER_CLOSE_DELAY
            };
            let handle = self.clone();
            let task = window.spawn(cx, async move |cx| {
                cx.background_executor().timer(delay).await;
                cx.update(|window, cx| handle.set_open(over, window, cx))
                    .ok();
            });
            (over, task)
        });
        self.state.update(cx, |state, _| state.waiting = waiting);
    }

    /// Lets Escape and a press outside close `layer`.
    pub(super) fn dismissible(
        &self,
        layer: Overlay,
        trigger: &BoundsTracker,
        panel: &BoundsTracker,
    ) -> Overlay {
        if !self.open {
            return layer;
        }
        let handle = self.clone();
        layer
            .panel(panel)
            .ignore(trigger)
            .on_dismiss(move |_: Dismiss, window, cx| handle.close(window, cx))
    }
}

/// What both popovers are made with.
pub(super) struct Root {
    pub(super) id: ElementId,
    pub(super) open: Option<bool>,
    pub(super) default_open: bool,
    pub(super) on_open_change: Option<OnOpenChange>,
    pub(super) disabled: bool,
    pub(super) label: Option<SharedString>,
    pub(super) hover: bool,
    pub(super) trigger: Option<Content>,
    pub(super) content: Option<Content>,
}

/// The methods both popovers have.
macro_rules! forward {
    ($name:ident) => {
        impl $name {
            /// The element that opens it by click, Enter or Space. It can be anything, but should
            /// take focus: see [`PopoverHandle`].
            pub fn trigger<E: IntoElement>(
                mut self,
                trigger: impl FnOnce(&PopoverHandle, &mut Window, &mut App) -> E + 'static,
            ) -> Self {
                self.root.trigger = Some(Box::new(move |handle, window, cx| {
                    trigger(handle, window, cx).into_any_element()
                }));
                self
            }

            /// What is in the panel. Only called while the panel shows, so state that should
            /// outlast it has to be kept outside.
            pub fn content<E: IntoElement>(
                mut self,
                content: impl FnOnce(&PopoverHandle, &mut Window, &mut App) -> E + 'static,
            ) -> Self {
                self.root.content = Some(Box::new(move |handle, window, cx| {
                    content(handle, window, cx).into_any_element()
                }));
                self
            }

            /// Whether it is open, for controlled use.
            pub fn open(mut self, open: bool) -> Self {
                self.root.open = Some(open);
                self
            }

            /// Whether it starts open when it isn't controlled.
            pub fn default_open(mut self, open: bool) -> Self {
                self.root.default_open = open;
                self
            }

            /// Called with the new state when it opens or closes, or asks to when controlled.
            pub fn on_open_change(
                mut self,
                handler: impl Fn(bool, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.root.on_open_change = Some(std::rc::Rc::new(handler));
                self
            }

            /// Names the panel for assistive technology.
            pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
                self.root.label = Some(label.into());
                self
            }

            /// Stops the trigger from opening it.
            pub fn disabled(mut self, disabled: bool) -> Self {
                self.root.disabled = disabled;
                self
            }
        }
    };
}
pub(super) use forward;

impl Root {
    pub(super) fn new(id: ElementId) -> Self {
        Self {
            id,
            open: None,
            default_open: false,
            on_open_change: None,
            disabled: false,
            label: None,
            hover: false,
            trigger: None,
            content: None,
        }
    }

    /// Call it on every render, inside the id.
    pub(super) fn handle(&mut self, window: &mut Window, cx: &mut App) -> PopoverHandle {
        let focus = window.use_keyed_state("trigger-focus", cx, |_, cx| {
            cx.focus_handle().tab_stop(true)
        });
        let state = window.use_keyed_state("state", cx, |_, cx| State {
            open: self.default_open,
            was_open: false,
            by_key: false,
            over: false,
            focused: false,
            waiting: None,
            panel: cx.focus_handle(),
        });
        let handle = PopoverHandle {
            open: self.open.unwrap_or(state.read(cx).open),
            focus_handle: focus.read(cx).clone(),
            state,
            controlled: self.open.is_some(),
            on_open_change: self.on_open_change.take(),
        };
        self.follow_focus(&handle, window, cx);
        handle
    }

    fn follow_focus(&self, handle: &PopoverHandle, window: &mut Window, cx: &mut App) {
        let open = handle.open;
        let trigger = handle.focus_handle.clone();
        let panel = handle.panel(cx);
        // Focus can't stay in a panel that is gone. A press elsewhere has moved it already.
        let closed = handle.state.read(cx).was_open && !open;
        let restore = closed && panel.contains_focused(window, cx);
        let focused = restore || trigger.contains_focused(window, cx);
        if restore {
            window.defer(cx, move |window, cx| trigger.focus(window, cx));
        }
        let moved = handle.state.update(cx, |state, _| {
            state.was_open = open;
            // Its owner didn't let it open.
            state.by_key &= open;
            std::mem::replace(&mut state.focused, focused) != focused
        });
        // Focus that was given back isn't someone coming to the trigger, which would open it again.
        if self.hover && !self.disabled && moved && !restore {
            let handle = handle.clone();
            window.defer(cx, move |window, cx| match focused {
                true if !handle.state.read(cx).was_open => handle.set_open(true, window, cx),
                _ => handle.hover(focused, window, cx),
            });
        }
    }

    /// The trigger, and `layer` beside it rather than in it, or the panel's keys and clicks would
    /// reach the trigger too.
    pub(super) fn render(
        self,
        handle: PopoverHandle,
        anchor: &BoundsTracker,
        layer: Option<Overlay>,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let trigger = self.trigger.map(|trigger| trigger(&handle, window, cx));
        let trigger = div()
            .id("trigger")
            .relative()
            .flex()
            .children(trigger)
            .child(anchor.probe());
        let trigger = match (self.disabled, self.hover) {
            (true, _) => trigger,
            (false, true) => hovers(trigger, handle),
            (false, false) => clicks(trigger, handle),
        };
        div().id(self.id).flex().child(trigger).children(layer)
    }
}

fn hovers(trigger: Stateful<Div>, handle: PopoverHandle) -> Stateful<Div> {
    let left = handle.clone();
    trigger
        .on_mouse_move(move |event, window, cx| {
            let was_over = handle
                .state
                .update(cx, |state, _| std::mem::replace(&mut state.over, true));
            // One that comes with a button down isn't resting here.
            if !was_over && event.pressed_button.is_none() {
                handle.hover(true, window, cx);
            }
        })
        .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
        .on_hover(move |over, window, cx| {
            if !over {
                left.state.update(cx, |state, _| state.over = false);
                left.hover(false, window, cx);
            }
        })
}

fn clicks(trigger: Stateful<Div>, handle: PopoverHandle) -> Stateful<Div> {
    let keys = handle.clone();
    trigger
        .on_click(move |event: &ClickEvent, window, cx| {
            // Enter and Space come as keys.
            if !matches!(event, ClickEvent::Keyboard(_)) {
                handle.set_open(!handle.open, window, cx);
            }
        })
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            let stroke = &event.keystroke;
            if matches!(stroke.key.as_str(), "enter" | "space") && !stroke.modifiers.modified() {
                cx.stop_propagation();
                if event.is_held {
                    return;
                }
                let open = !keys.open;
                keys.state.update(cx, |state, _| state.by_key = open);
                keys.set_open(open, window, cx);
            }
        })
}

/// The box around the content. It hangs in the tree by its trigger, whose text style it must not
/// take.
pub(super) fn panel(cx: &App) -> Div {
    div()
        .font_family(crate::font::SANS)
        .font_weight(FontWeight::NORMAL)
        .text_align(TextAlign::Left)
        .whitespace_normal()
        .type_base()
        .text_color(cx.theme().foreground)
}

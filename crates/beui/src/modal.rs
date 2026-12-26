//! What a panel needs to be modal and to leave, beyond what `overlay` does.

// Only some components use it.
#![cfg_attr(not(feature = "all"), allow(dead_code))]

use crate::prelude::*;
use gpui::{
    Bounds, ContentMask, Element, FocusHandle, GlobalElementId, InspectorElementId, KeyDownEvent,
    LayoutId,
};
use std::panic::Location;

struct FocusTrap {
    panel: FocusHandle,
    open: bool,
    /// What had focus before the panel took it.
    restore: Option<FocusHandle>,
}

/// Moves focus into the panel that tracks the returned handle as it opens, and back to where it
/// was as soon as it starts to close.
pub(crate) fn trap_focus(open: bool, window: &mut Window, cx: &mut App) -> FocusHandle {
    let state = window.use_keyed_state("focus", cx, |_, cx| FocusTrap {
        panel: cx.focus_handle(),
        open: false,
        restore: None,
    });
    state.update(cx, |state, cx| {
        let panel = state.panel.clone();
        // Also when the element that had it is gone: then nothing has it, or what is around the
        // panel, and keys would go to the page.
        let around = panel.within_focused(window, cx) && !panel.is_focused(window);
        let lost = state.open && (around || window.focused(cx).is_none());
        if open && (lost || !state.open) {
            if !lost {
                state.restore = window.focused(cx);
            }
            // Its elements have to be painted before they can take focus.
            window.on_next_frame(move |window, cx| {
                panel.focus(window, cx);
                step_focus(&panel, false, window, cx);
            });
        } else if !open
            && state.open
            && let Some(restore) = state.restore.take()
            && (window.focused(cx).is_none() || panel.contains_focused(window, cx))
        {
            window.defer(cx, move |window, cx| restore.focus(window, cx));
        }
        state.open = open;
        state.panel.clone()
    })
}

pub(crate) fn cycle_focus(
    event: &KeyDownEvent,
    panel: &FocusHandle,
    window: &mut Window,
    cx: &mut App,
) {
    if event.keystroke.key == "tab" {
        cx.stop_propagation();
        step_focus(panel, event.keystroke.modifiers.shift, window, cx);
    }
}

/// Focuses the next or previous tab stop in `panel`, going round, or the panel if it has none.
fn step_focus(panel: &FocusHandle, back: bool, window: &mut Window, cx: &mut App) {
    let mut lap = None;
    loop {
        if back {
            window.focus_prev(cx);
        } else {
            window.focus_next(cx);
        }
        let now = window.focused(cx);
        if now.as_ref() != Some(panel) && panel.contains_focused(window, cx) {
            return;
        }
        // Nothing in the whole window, or back at the first stop outside the panel.
        if now.is_none() || now == lap {
            return panel.focus(window, cx);
        }
        lap = lap.or(now);
    }
}

/// Draws `child` without letting the pointer at it, as `pointer-events: none` does for everything
/// inside: presses go to what is behind.
pub(crate) fn inert(child: impl IntoElement, inert: bool) -> Inert {
    Inert {
        child: child.into_any_element(),
        inert,
    }
}

pub(crate) struct Inert {
    child: AnyElement,
    inert: bool,
}

impl Element for Inert {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        // Only the part of an element inside the mask takes the pointer.
        let nothing = self.inert.then(|| ContentMask {
            bounds: Bounds::default(),
        });
        window.with_content_mask(nothing, |window| self.child.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

//! What a panel needs to be modal and to leave, beyond what `overlay` does.

// Only some components use it.
#![cfg_attr(not(feature = "all"), allow(dead_code))]

use crate::{interaction::move_focus, prelude::*};
use gpui::{
    Bounds, ContentMask, Element, Entity, FocusHandle, GlobalElementId, InspectorElementId,
    KeyContext, KeyDownEvent, LayoutId, Subscription, WeakFocusHandle,
};
use std::{panic::Location, rc::Rc};

pub(crate) type OnOpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;
/// The trigger or the content of something modal.
pub(crate) type Part = Box<dyn FnOnce(&ModalHandle, &mut Window, &mut App) -> AnyElement>;

pub(crate) fn part<E: IntoElement>(
    build: impl FnOnce(&ModalHandle, &mut Window, &mut App) -> E + 'static,
) -> Part {
    Box::new(|modal, window, cx| build(modal, window, cx).into_any_element())
}

/// Opens and closes a modal, for its trigger and its content.
#[derive(Clone)]
pub struct ModalHandle {
    open: bool,
    /// Where the modal keeps whether it is open, unless the app does.
    state: Option<Entity<bool>>,
    on_open_change: Option<OnOpenChange>,
}

impl ModalHandle {
    /// Call it on every render, inside the modal's id.
    pub(crate) fn new(
        open: Option<bool>,
        default_open: bool,
        on_open_change: Option<OnOpenChange>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let state = window.use_keyed_state("open", cx, |_, _| default_open);
        Self {
            open: open.unwrap_or(*state.read(cx)),
            state: open.is_none().then_some(state),
            on_open_change,
        }
    }

    /// Whether anything hears [`close`](Self::close).
    pub(crate) fn closes(&self) -> bool {
        self.state.is_some() || self.on_open_change.is_some()
    }

    /// Whether it is open in this frame.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Opens or closes it. A controlled modal asks the app to.
    pub fn set_open(&self, open: bool, window: &mut Window, cx: &mut App) {
        if let Some(state) = &self.state {
            state.update(cx, |state, cx| {
                *state = open;
                cx.notify();
            });
        }
        if let Some(on_open_change) = &self.on_open_change {
            on_open_change(open, window, cx);
        }
    }

    /// Closes it if it is open, and opens it otherwise.
    pub fn toggle(&self, window: &mut Window, cx: &mut App) {
        self.set_open(!self.open, window, cx);
    }

    /// Closes it, as [`set_open`](Self::set_open) with `false`.
    pub fn close(&self, window: &mut Window, cx: &mut App) {
        self.set_open(false, window, cx);
    }
}

struct FocusTrap {
    panel: FocusHandle,
    open: bool,
    /// What had focus before the panel took it.
    restore: Option<FocusHandle>,
    /// What had focus in the panel when it was last drawn.
    inside: Option<WeakFocusHandle>,
    _released: Subscription,
}

/// Moves focus into the panel that tracks the returned handle as it opens, and back to where it
/// was as soon as it starts to close, or is removed.
pub(crate) fn trap_focus(open: bool, window: &mut Window, cx: &mut App) -> FocusHandle {
    trap_focus_on(None, open, window, cx)
}

/// As [`trap_focus`], for a panel in which `first` takes the focus rather than the first thing that
/// Tab reaches.
pub(crate) fn trap_focus_on(
    first: Option<&FocusHandle>,
    open: bool,
    window: &mut Window,
    cx: &mut App,
) -> FocusHandle {
    let handle = window.window_handle();
    let state = window.use_keyed_state("focus", cx, |_, cx| FocusTrap {
        panel: cx.focus_handle(),
        open: false,
        restore: None,
        inside: None,
        _released: cx.on_release(move |trap: &mut FocusTrap, cx| {
            let (panel, inside) = (trap.panel.clone(), trap.inside.take());
            let Some(restore) = trap.restore.take() else {
                return;
            };
            cx.defer(move |cx| {
                handle
                    .update(cx, |_, window, cx| {
                        // Leave focus alone if something else has taken it since.
                        let now = window.focused(cx);
                        if now.is_none_or(|now| now == panel || Some(now.downgrade()) == inside) {
                            restore.focus(window, cx);
                        }
                    })
                    .ok();
            });
        }),
    });
    state.update(cx, |state, cx| {
        let panel = state.panel.clone();
        // Also when the element that had it is gone: then nothing has it, or what is around the
        // panel, and keys would go to the page.
        let around = panel.within_focused(window, cx) && !panel.is_focused(window);
        let lost = state.open && (around || window.focused(cx).is_none());
        if open && (lost || !state.open) {
            let (this, first) = (cx.weak_entity(), first.cloned());
            // Its elements have to be painted before they can take focus.
            window.on_next_frame(move |window, cx| {
                // Not before now: a menu that opened this has only just given its focus back.
                if !lost {
                    let restore = window.focused(cx);
                    this.update(cx, |state, _| state.restore = restore).ok();
                }
                match first {
                    Some(first) => first.focus(window, cx),
                    None => {
                        panel.focus(window, cx);
                        step_focus(&panel, false, window, cx);
                    }
                }
            });
        } else if !open
            && state.open
            && let Some(restore) = state.restore.take()
            && (window.focused(cx).is_none() || panel.contains_focused(window, cx))
        {
            window.defer(cx, move |window, cx| restore.focus(window, cx));
        }
        state.open = open;
        let inside = window
            .focused(cx)
            .filter(|now| state.panel.contains(now, window));
        state.inside = inside.map(|now| now.downgrade());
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
pub(crate) fn step_focus(panel: &FocusHandle, back: bool, window: &mut Window, cx: &mut App) {
    let mut lap = None;
    loop {
        move_focus(back, window, cx);
        let now = window.focused(cx);
        if now.as_ref() != Some(panel) && panel.contains_focused(window, cx) {
            return;
        }
        // Nothing in the whole window, or back at the first stop that doesn't count.
        if now.is_none() || now == lap {
            return panel.focus(window, cx);
        }
        lap = lap.or(now);
    }
}

/// Focus that something open keeps for as long as it is open, and what had it before.
#[derive(Default)]
pub(crate) struct HeldFocus {
    held: bool,
    before: Option<WeakFocusHandle>,
}

impl HeldFocus {
    pub fn is_held(&self) -> bool {
        self.held
    }

    /// Whether `panel` has to take focus, for the first time or again: what had it may be gone, such
    /// as a row that was filtered out. Then nothing has it, or what is around the panel.
    pub fn is_missing(&self, panel: &FocusHandle, window: &mut Window, cx: &mut App) -> bool {
        let around = panel.within_focused(window, cx) && !panel.is_focused(window);
        !self.held || around || window.focused(cx).is_none()
    }

    pub fn take(&mut self, to: &FocusHandle, window: &mut Window, cx: &mut App) {
        if !std::mem::replace(&mut self.held, true) {
            self.before = window.focused(cx).map(|focus| focus.downgrade());
        }
        to.focus(window, cx);
    }

    /// Lets focus go back to where it was, or else to `otherwise`, unless it has gone elsewhere.
    pub fn give_back(
        &mut self,
        panel: &FocusHandle,
        otherwise: Option<&FocusHandle>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let kept = window.focused(cx).is_none() || panel.contains_focused(window, cx);
        if !std::mem::take(&mut self.held) || !kept {
            return;
        }
        let before = self.before.take().and_then(|focus| focus.upgrade());
        match before.as_ref().or(otherwise) {
            Some(focus) => focus.focus(window, cx),
            None => window.blur(cx),
        }
    }
}

/// The key context of what is inert. GPUI has no way to take what is inside an element out of the
/// Tab order, but it tells the contexts around what has the focus.
pub(crate) const INERT: &str = "BeuiInert";

/// Draws `child` without letting the pointer at it, as `pointer-events: none` does for everything
/// inside: presses go to what is behind. Tab passes it by, too.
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
        if self.inert {
            let mut context = KeyContext::default();
            context.add(INERT);
            window.set_key_context(context);
        }
        self.child.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interaction::browser_focus;
    use gpui::{Context, Entity, Render, TestAppContext, VisualTestContext};

    /// Four buttons, the middle two in a panel.
    struct Page {
        buttons: [FocusHandle; 4],
        inert: Vec<usize>,
        gone: Vec<usize>,
        /// Whether the panel is open. `None` to leave it out.
        panel: Option<bool>,
        first: Option<usize>,
    }

    impl Render for Page {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let button = |at: usize| {
                let button = div().id(at).size_4().track_focus(&self.buttons[at]);
                (!self.gone.contains(&at)).then(|| inert(button, self.inert.contains(&at)))
            };
            let panel = self.panel.map(|open| {
                let first = self.first.map(|at| &self.buttons[at]);
                let trap = |window: &mut Window| trap_focus_on(first, open, window, cx);
                let focus = window.with_id("panel", trap);
                div()
                    .track_focus(&focus)
                    .children(button(1))
                    .children(button(2))
            });
            let page = div()
                .size_full()
                .children(button(0))
                .children(panel)
                .children(button(3));
            browser_focus(page, window, cx)
        }
    }

    fn page(cx: &mut TestAppContext) -> (Entity<Page>, &mut VisualTestContext) {
        cx.update(crate::init);
        cx.add_window_view(|_, cx| Page {
            buttons: std::array::from_fn(|_| cx.focus_handle().tab_stop(true)),
            inert: Vec::new(),
            gone: Vec::new(),
            panel: Some(false),
            first: None,
        })
    }

    fn change(page: &Entity<Page>, cx: &mut VisualTestContext, change: impl FnOnce(&mut Page)) {
        page.update(cx, |page, cx| {
            change(page);
            cx.notify();
        });
        for _ in 0..3 {
            cx.run_until_parked();
            cx.update(|window, cx| window.simulate_next_frame(cx));
        }
        cx.run_until_parked();
    }

    /// Which button has the focus.
    fn focused(page: &Entity<Page>, cx: &mut VisualTestContext) -> Option<usize> {
        cx.update(|window, cx| {
            let buttons = &page.read(cx).buttons;
            buttons.iter().position(|button| button.is_focused(window))
        })
    }

    fn press(page: &Entity<Page>, keys: &str, cx: &mut VisualTestContext) -> Option<usize> {
        cx.simulate_keystrokes(keys);
        focused(page, cx)
    }

    #[gpui::test]
    fn tab_passes_by_what_is_inert(cx: &mut TestAppContext) {
        let (page, cx) = page(cx);
        let order: Vec<_> = (0..5).map(|_| press(&page, "tab", cx)).collect();
        assert_eq!(order, [Some(0), Some(1), Some(2), Some(3), Some(0)]);
        change(&page, cx, |page| page.inert = vec![1, 2]);
        assert_eq!(press(&page, "tab", cx), Some(3));
        assert_eq!(press(&page, "shift-tab", cx), Some(0));
        change(&page, cx, |page| page.inert = vec![1, 2, 3]);
        assert_eq!(press(&page, "tab", cx), Some(0));
        // Focus that is left behind in there gets out.
        change(&page, cx, |page| page.inert = vec![0, 1]);
        assert_eq!(press(&page, "tab", cx), Some(2));
        change(&page, cx, |page| page.inert = vec![0, 1, 2, 3]);
        assert_eq!(press(&page, "tab", cx), Some(2), "there is nowhere to go");
    }

    /// The handles are the app's, so they outlive their buttons.
    #[gpui::test]
    fn tab_goes_on_when_what_had_the_focus_is_gone(cx: &mut TestAppContext) {
        let (page, cx) = page(cx);
        assert_eq!(press(&page, "tab", cx), Some(0));
        change(&page, cx, |page| page.gone = vec![0]);
        assert_eq!(press(&page, "tab", cx), Some(1));
    }

    #[gpui::test]
    fn focus_goes_into_a_panel_and_comes_back(cx: &mut TestAppContext) {
        let (page, cx) = page(cx);
        assert_eq!(press(&page, "shift-tab", cx), Some(3));
        for first in [None, Some(2)] {
            for gone in [Some(false), None] {
                change(&page, cx, |page| {
                    (page.panel, page.first) = (Some(true), first);
                });
                assert_eq!(focused(&page, cx), first.or(Some(1)));
                change(&page, cx, |page| page.panel = gone);
                assert_eq!(focused(&page, cx), Some(3), "{gone:?}");
            }
        }
    }

    #[gpui::test]
    fn a_removed_panel_leaves_focus_that_has_moved_on(cx: &mut TestAppContext) {
        let (page, cx) = page(cx);
        press(&page, "shift-tab", cx);
        change(&page, cx, |page| page.panel = Some(true));
        let first = page.read_with(cx, |page, _| page.buttons[0].clone());
        cx.update(|window, cx| first.focus(window, cx));
        change(&page, cx, |page| page.panel = None);
        assert_eq!(focused(&page, cx), Some(0));
    }
}

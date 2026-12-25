//! Content above the rest of the window: popovers, menus, dialogs and sheets.

use crate::{interaction::BoundsTracker, style::TailwindExt as _};
use gpui::{
    AnyElement, App, Bounds, ElementId, FocusHandle, Global, Pixels, Subscription, WeakEntity,
    Window, WindowId, anchored, deferred, div, point, prelude::*, px,
};
use std::rc::Rc;

/// What asked an overlay to close.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dismiss {
    Escape,
    /// A press outside its panel.
    Outside,
}

type OnDismiss = Rc<dyn Fn(Dismiss, &mut Window, &mut App)>;

/// A layer over the whole window, painted after everything else. Position its children absolutely
/// in window coordinates, which [`BoundsTracker::get`] gives.
///
/// Layers stack in the order they opened. Escape and outside presses reach only the topmost one,
/// so a menu inside a dialog closes before the dialog does.
pub fn overlay(id: impl Into<ElementId>, child: impl IntoElement) -> Overlay {
    Overlay {
        id: id.into(),
        child: child.into_any_element(),
        panel: None,
        ignore: Vec::new(),
        modal: false,
        focus: None,
        on_dismiss: None,
    }
}

#[derive(IntoElement)]
pub struct Overlay {
    id: ElementId,
    child: AnyElement,
    panel: Option<BoundsTracker>,
    ignore: Vec<BoundsTracker>,
    modal: bool,
    focus: Option<FocusHandle>,
    on_dismiss: Option<OnDismiss>,
}

impl Overlay {
    /// The panel, whose outside dismisses the overlay when pressed.
    pub fn panel(mut self, panel: &BoundsTracker) -> Self {
        self.panel = Some(panel.clone());
        self
    }

    /// A press here is not outside. For the trigger, which toggles the overlay itself.
    pub fn ignore(mut self, element: &BoundsTracker) -> Self {
        self.ignore.push(element.clone());
        self
    }

    /// Blocks the pointer from what is below, and keeps Tab inside.
    pub fn modal(mut self) -> Self {
        self.modal = true;
        self
    }

    /// Focuses this as the overlay opens, and gives focus back as it closes.
    pub fn focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    pub fn on_dismiss(
        mut self,
        handler: impl Fn(Dismiss, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }
}

/// An open overlay. It lives in element state, so it goes away when the overlay isn't rendered.
struct Layer {
    window: WindowId,
    panel: Option<BoundsTracker>,
    on_dismiss: Option<OnDismiss>,
    restore: Option<FocusHandle>,
    _released: Subscription,
}

#[derive(Default)]
struct Layers {
    open: Vec<WeakEntity<Layer>>,
}

impl Global for Layers {}

/// The open layers of a window, topmost last.
fn open_layers(window: WindowId, cx: &mut App) -> Vec<gpui::Entity<Layer>> {
    let layers = cx.default_global::<Layers>();
    layers.open.retain(|layer| layer.upgrade().is_some());
    let open: Vec<_> = layers
        .open
        .iter()
        .filter_map(|layer| layer.upgrade())
        .collect();
    open.into_iter()
        .filter(|layer| layer.read(cx).window == window)
        .collect()
}

pub(crate) fn init(cx: &mut App) {
    cx.intercept_keystrokes(|event, window, cx| {
        if event.keystroke.key != "escape" || event.keystroke.modifiers.modified() {
            return;
        }
        let top = open_layers(window.window_handle().window_id(), cx)
            .into_iter()
            .rev()
            .find_map(|layer| layer.read(cx).on_dismiss.clone());
        if let Some(dismiss) = top {
            cx.stop_propagation();
            dismiss(Dismiss::Escape, window, cx);
        }
    })
    .detach();
}

impl RenderOnce for Overlay {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let window_id = window.window_handle().window_id();
        let previous = window.focused(cx);
        let focus = self.focus.clone();
        let layer = window.use_keyed_state(self.id.clone(), cx, |window, cx| {
            let restore = focus.is_some().then_some(previous).flatten();
            if let Some(focus) = focus.clone() {
                // Its element has to be painted before it can take focus.
                window.on_next_frame(move |window, cx| focus.focus(window, cx));
            }
            let handle = window.window_handle();
            let this = cx.weak_entity();
            cx.default_global::<Layers>().open.push(this);
            Layer {
                window: window_id,
                panel: None,
                on_dismiss: None,
                restore,
                _released: cx.on_release(move |layer, cx| {
                    let (Some(restore), Some(focus)) = (layer.restore.take(), focus) else {
                        return;
                    };
                    cx.defer(move |cx| {
                        handle
                            .update(cx, |_, window, cx| {
                                // Leave focus alone if something else has taken it since.
                                let lost = window.focused(cx).is_none_or(|now| now == focus);
                                if lost || focus.contains_focused(window, cx) {
                                    restore.focus(window, cx);
                                }
                            })
                            .ok();
                    });
                }),
            }
        });
        layer.update(cx, |layer, _| {
            layer.panel = self.panel.clone();
            layer.on_dismiss = self.on_dismiss.clone();
        });

        let viewport = window.viewport_size();
        let (panel, ignore, on_dismiss) = (self.panel, self.ignore, self.on_dismiss);
        let modal_focus = self.focus.filter(|_| self.modal);
        let mut root = div()
            .id(self.id)
            .relative()
            .w(viewport.width)
            .h(viewport.height)
            .when(self.modal, |this| this.occlude())
            .child(self.child);
        if let (Some(panel), Some(on_dismiss)) = (panel, on_dismiss) {
            let this = layer.downgrade();
            // A listener on the window, since a layer that isn't modal has no area of its own.
            root = root.child(
                gpui::canvas(
                    |_, _, _| {},
                    move |_, _, window, _| {
                        window.on_mouse_event(
                            move |event: &gpui::MouseDownEvent, phase, window, cx| {
                                if phase != gpui::DispatchPhase::Capture {
                                    return;
                                }
                                let inside = |tracker: &BoundsTracker, cx: &App| {
                                    tracker
                                        .get(cx)
                                        .is_some_and(|bounds| bounds.contains(&event.position))
                                };
                                let above = open_layers(window_id, cx)
                                    .into_iter()
                                    .rev()
                                    .take_while(|layer| {
                                        Some(layer.entity_id())
                                            != this.upgrade().map(|l| l.entity_id())
                                    })
                                    .any(|layer| layer.read(cx).on_dismiss.is_some());
                                if above
                                    || inside(&panel, cx)
                                    || ignore.iter().any(|tracker| inside(tracker, cx))
                                {
                                    return;
                                }
                                on_dismiss(Dismiss::Outside, window, cx);
                            },
                        );
                    },
                )
                .cover(),
            );
        }
        if let Some(focus) = modal_focus {
            root = root
                .track_focus(&focus)
                .on_key_down(move |event, window, cx| {
                    if event.keystroke.key != "tab" {
                        return;
                    }
                    cx.stop_propagation();
                    // Walk on until focus is back inside, which is at most one lap.
                    for _ in 0..1000 {
                        if event.keystroke.modifiers.shift {
                            window.focus_prev(cx);
                        } else {
                            window.focus_next(cx);
                        }
                        if focus.contains_focused(window, cx) {
                            break;
                        }
                    }
                });
        }
        deferred(anchored().position(point(px(0.), px(0.))).child(root)).with_priority(1)
    }
}

/// The side of an anchor a panel goes on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Side {
    Top,
    Right,
    #[default]
    Bottom,
    Left,
}

/// How a panel lines up with its anchor along that side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    #[default]
    Start,
    Center,
    End,
}

/// Where the top left corner of a panel goes, `gap` away from `anchor`. The panel switches to the
/// opposite side when only that one has room, and then stays `margin` inside the window.
pub fn place(
    anchor: Bounds<Pixels>,
    panel: gpui::Size<Pixels>,
    side: Side,
    align: Align,
    gap: Pixels,
    margin: Pixels,
    window: &Window,
) -> (gpui::Point<Pixels>, Side) {
    let view = window.viewport_size();
    let room = |side: Side| match side {
        Side::Top => anchor.top() - gap - margin - panel.height,
        Side::Bottom => view.height - anchor.bottom() - gap - margin - panel.height,
        Side::Left => anchor.left() - gap - margin - panel.width,
        Side::Right => view.width - anchor.right() - gap - margin - panel.width,
    };
    let opposite = match side {
        Side::Top => Side::Bottom,
        Side::Bottom => Side::Top,
        Side::Left => Side::Right,
        Side::Right => Side::Left,
    };
    let side = if room(side) < px(0.) && room(opposite) >= px(0.) {
        opposite
    } else {
        side
    };
    let along = |start: Pixels, length: Pixels, panel: Pixels| match align {
        Align::Start => start,
        Align::Center => start + (length - panel) / 2.,
        Align::End => start + length - panel,
    };
    let (x, y) = match side {
        Side::Top | Side::Bottom => (
            along(anchor.left(), anchor.size.width, panel.width),
            if side == Side::Top {
                anchor.top() - gap - panel.height
            } else {
                anchor.bottom() + gap
            },
        ),
        Side::Left | Side::Right => (
            if side == Side::Left {
                anchor.left() - gap - panel.width
            } else {
                anchor.right() + gap
            },
            along(anchor.top(), anchor.size.height, panel.height),
        ),
    };
    let keep = |at: Pixels, panel: Pixels, view: Pixels| at.min(view - margin - panel).max(margin);
    (
        point(
            keep(x, panel.width, view.width),
            keep(y, panel.height, view.height),
        ),
        side,
    )
}

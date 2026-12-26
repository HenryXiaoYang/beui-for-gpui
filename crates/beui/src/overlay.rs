//! Content above the rest of the window: popovers, menus, dialogs and sheets.

use crate::{interaction::BoundsTracker, modal::step_focus, style::TailwindExt as _};
use gpui::{
    Along as _, AnyElement, App, Axis, Bounds, Element, ElementId, FocusHandle, Global,
    GlobalElementId, InspectorElementId, LayoutId, Pixels, Point, Size, Subscription, WeakEntity,
    Window, WindowId, deferred, div, point, prelude::*, px,
};
use std::rc::Rc;

/// What asked an overlay to close.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dismiss {
    /// The Escape key, while this overlay was the topmost one.
    Escape,
    /// A press outside its panel.
    Outside,
}

type OnDismiss = Rc<dyn Fn(Dismiss, &mut Window, &mut App)>;

/// A layer over the whole window, painted after everything else. Position its children absolutely
/// in window coordinates, which [`BoundsTracker::get`] gives.
///
/// Layers stack in the order they opened. Escape reaches only the topmost one. An outside press
/// dismisses every layer it is outside of, where the panels of layers above count as inside.
pub fn overlay(id: impl Into<ElementId>, child: impl IntoElement) -> Overlay {
    Overlay {
        id: id.into(),
        child: child.into_any_element(),
        panel: None,
        ignore: Vec::new(),
        modal: false,
        notice: false,
        focus: None,
        on_dismiss: None,
    }
}

/// A layer over the window, from [`overlay`]. It is open as long as you render it.
#[derive(IntoElement)]
pub struct Overlay {
    id: ElementId,
    child: AnyElement,
    panel: Option<BoundsTracker>,
    ignore: Vec<BoundsTracker>,
    modal: bool,
    notice: bool,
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

    /// Stays above every other overlay, and a press on its panel dismisses none of them. For
    /// notices such as toasts, which can appear while a dialog is open.
    pub fn notice(mut self) -> Self {
        self.notice = true;
        self
    }

    /// Focuses this as the overlay opens, and gives focus back as it closes.
    pub fn focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// Called when the user asks to close it. Nothing closes by itself: stop rendering the overlay
    /// here. Outside presses are only noticed with a [`panel`](Self::panel).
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
    notice: bool,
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
        let focus = self.focus.clone();
        let layer = window.use_keyed_state(self.id.clone(), cx, |window, cx| {
            let handle = window.window_handle();
            let this = cx.weak_entity();
            if let Some(focus) = focus.clone() {
                let layer = this.clone();
                // Its element has to be painted before it can take focus. By then a menu that opened
                // it has given the focus back to where it came from.
                window.on_next_frame(move |window, cx| {
                    let previous = window.focused(cx);
                    layer
                        .update(cx, |layer: &mut Layer, _| layer.restore = previous)
                        .ok();
                    focus.focus(window, cx);
                });
            }
            cx.default_global::<Layers>().open.push(this);
            Layer {
                window: window_id,
                panel: None,
                notice: self.notice,
                on_dismiss: None,
                restore: None,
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
            let this = layer.entity_id();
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
                                // A press in a layer that opened from this one is inside too.
                                let layers = open_layers(window_id, cx);
                                let at = layers.iter().position(|layer| layer.entity_id() == this);
                                let above = layers.iter().enumerate().any(|(i, layer)| {
                                    let layer = layer.read(cx);
                                    (layer.notice || at.is_some_and(|at| i > at))
                                        && layer
                                            .panel
                                            .as_ref()
                                            .is_some_and(|panel| inside(panel, cx))
                                });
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
                    step_focus(&focus, event.keystroke.modifiers.shift, window, cx);
                });
        }
        // What opens from a notice, such as the tooltip of its button, is above it.
        let priority = if self.notice { 2 } else { 1 }.max(AROUND.get());
        let root = AtWindowOrigin(root.into_any_element(), priority);
        deferred(div().absolute().child(root)).with_priority(priority)
    }
}

/// Moves its child to the window's top left corner. `anchored()` moves by whole pixels, which
/// leaves a layer half a pixel off if its component is at a fractional position.
struct AtWindowOrigin(AnyElement, usize);

thread_local! {
    /// The priority of the overlay that is being laid out.
    static AROUND: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

impl Element for AtWindowOrigin {
    /// GPUI forgets what a deferred element inherits before it paints it: its text would come out in
    /// the default font and color.
    type RequestLayoutState = gpui::TextStyle;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, gpui::TextStyle) {
        let around = AROUND.replace(self.1);
        let layout = self.0.request_layout(window, cx);
        AROUND.set(around);
        (layout, window.text_style())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut gpui::TextStyle,
        window: &mut Window,
        cx: &mut App,
    ) {
        let offset = point(-bounds.origin.x, -bounds.origin.y);
        let around = AROUND.replace(self.1);
        window.with_element_offset(offset, |window| self.0.prepaint(window, cx));
        AROUND.set(around);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        inherited: &mut gpui::TextStyle,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let style = inherited.clone();
        let inherited = gpui::TextStyleRefinement {
            color: Some(style.color),
            font_family: Some(style.font_family),
            font_features: Some(style.font_features),
            font_fallbacks: style.font_fallbacks,
            font_size: Some(style.font_size),
            line_height: Some(style.line_height),
            font_weight: Some(style.font_weight),
            font_style: Some(style.font_style),
            white_space: Some(style.white_space),
            text_align: Some(style.text_align),
            ..Default::default()
        };
        window.with_text_style(Some(inherited), |window| self.0.paint(window, cx));
    }
}

/// The side of an anchor a panel goes on.
#[allow(missing_docs)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Side {
    Top,
    Right,
    #[default]
    Bottom,
    Left,
}

/// How a panel lines up with its anchor along that side: at its left or top end, in the middle, or at
/// its right or bottom end.
#[allow(missing_docs)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    #[default]
    Start,
    Center,
    End,
}

/// Where the top left corner of a panel goes, `gap` away from `anchor` in a window of size `view`,
/// and the side it ends up on. It moves to the other side or the other alignment if that is what
/// fits, and stays `margin` inside the window.
pub fn place(
    anchor: Bounds<Pixels>,
    panel: Size<Pixels>,
    view: Size<Pixels>,
    side: Side,
    align: Align,
    gap: Pixels,
    margin: Pixels,
) -> (Point<Pixels>, Side, Align) {
    let placed = position(anchor, panel, view, (side, align), gap, margin, false);
    (placed.origin, placed.side, placed.align)
}

/// An arrow's box, which is centred on the anchor.
pub(crate) const ARROW_SIZE: f32 = 12.;
/// The nearest the arrow's box comes to the ends of its edge.
const ARROW_PADDING: f32 = 10.;
pub(crate) const BORDER: f32 = 1.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Placed {
    pub origin: Point<Pixels>,
    pub side: Side,
    pub align: Align,
    /// How far along its edge the arrow points.
    pub arrow: f32,
}

/// The axis along the edge that faces the anchor.
pub(crate) fn edge(side: Side) -> Axis {
    match side {
        Side::Top | Side::Bottom => Axis::Horizontal,
        Side::Left | Side::Right => Axis::Vertical,
    }
}

fn opposite(side: Side) -> Side {
    match side {
        Side::Top => Side::Bottom,
        Side::Bottom => Side::Top,
        Side::Left => Side::Right,
        Side::Right => Side::Left,
    }
}

/// Floating UI's `offset`, `flip`, `shift` and, with an arrow, `arrow`, which is what beUI places
/// its popups with.
pub(crate) fn position(
    anchor: Bounds<Pixels>,
    panel: Size<Pixels>,
    view: Size<Pixels>,
    (side, align): (Side, Align),
    gap: Pixels,
    margin: Pixels,
    arrow: bool,
) -> Placed {
    let corner = |side: Side, align: Align| {
        let axis = edge(side);
        let (start, slack) = (
            anchor.origin.along(axis),
            anchor.size.along(axis) - panel.along(axis),
        );
        let along = match align {
            Align::Start => start,
            Align::Center => start + slack / 2.,
            Align::End => start + slack,
        };
        let away = match side {
            Side::Top => anchor.top() - gap - panel.height,
            Side::Bottom => anchor.bottom() + gap,
            Side::Left => anchor.left() - gap - panel.width,
            Side::Right => anchor.right() + gap,
        };
        match axis {
            Axis::Horizontal => point(along, away),
            Axis::Vertical => point(away, along),
        }
    };
    // How far it goes past the margin on the side it is on, and at both ends of the edge.
    let overflows = |(side, align): (Side, Align)| {
        let at = corner(side, align);
        let past = |side| match side {
            Side::Top => margin - at.y,
            Side::Bottom => at.y + panel.height + margin - view.height,
            Side::Left => margin - at.x,
            Side::Right => at.x + panel.width + margin - view.width,
        };
        let axis = edge(side);
        let first = match axis {
            Axis::Horizontal if align == Align::Start => Side::Right,
            Axis::Horizontal => Side::Left,
            Axis::Vertical if align == Align::Start => Side::Bottom,
            Axis::Vertical => Side::Top,
        };
        let first = if anchor.size.along(axis) > panel.along(axis) {
            opposite(first)
        } else {
            first
        };
        [past(side), past(first), past(opposite(first))].map(f32::from)
    };

    let other = opposite(side);
    let candidates = match align {
        Align::Center => vec![(side, align), (other, align)],
        Align::Start | Align::End => {
            let swapped = if align == Align::Start {
                Align::End
            } else {
                Align::Start
            };
            vec![
                (side, align),
                (side, swapped),
                (other, align),
                (other, swapped),
            ]
        }
    };
    let candidates: Vec<_> = candidates.into_iter().map(|c| (c, overflows(c))).collect();
    let past_ends = |o: &[f32; 3]| o.iter().map(|o| o.max(0.)).sum::<f32>();
    let (side, align) = candidates
        .iter()
        .find(|(_, o)| o.iter().all(|o| *o <= 0.))
        .or_else(|| {
            candidates
                .iter()
                .filter(|(_, o)| o[0] <= 0.)
                .min_by(|(_, a), (_, b)| a[1].total_cmp(&b[1]))
        })
        .or_else(|| {
            candidates
                .iter()
                .min_by(|(_, a), (_, b)| past_ends(a).total_cmp(&past_ends(b)))
        })
        .map_or((side, align), |(placement, _)| *placement);

    let axis = edge(side);
    let length = panel.along(axis);
    let keep = |at: Pixels| at.min(view.along(axis) - margin - length).max(margin);
    let mut origin = corner(side, align).apply_along(axis, keep);
    let mut tip = 0.;
    if arrow {
        let inner = f32::from(length) - 2. * BORDER;
        let slack = (inner - ARROW_SIZE) / 2.;
        let padding = ARROW_PADDING.min(slack - 1.);
        let anchored = anchor.center().along(axis) - origin.along(axis) - length / 2.;
        let centered = slack + f32::from(anchored);
        let (min, max) = (padding, inner - ARROW_SIZE - padding);
        let offset = centered.min(max).max(min);
        let reach = f32::from(anchor.size.along(axis)) / 2. - padding - ARROW_SIZE / 2.;
        if align != Align::Center && centered != offset && reach < 0. {
            // The anchor is so small that the arrow would miss it: move the panel instead.
            origin = origin.apply_along(axis, |at| keep(at + px(centered - offset)));
        }
        tip = offset + ARROW_SIZE / 2.;
    }
    Placed {
        origin,
        side,
        align,
        arrow: tip,
    }
}

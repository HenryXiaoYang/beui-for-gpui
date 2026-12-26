//! Panels that float over the window next to an anchor, and the way a dropdown's do.

use super::{Body, Level, Menu, Part, Placement, Request, VIEWPORT_PADDING, place};
use crate::{
    Effect, Transform,
    interaction::{BoundsTracker, move_focus},
    overlay::{Align, Overlay, Side, overlay},
    prelude::*,
};
use gpui::{
    AvailableSpace, Bounds, Element, Entity, FocusHandle, GlobalElementId, InspectorElementId,
    LayoutId, Point, Position, Size, Style,
};
use std::rc::Rc;

/// Where [`floating`] puts its child, in window coordinates.
pub(crate) struct Placed {
    pub at: Point<Pixels>,
    pub transform: Transform,
    /// The `transform-origin`, from the child's corner.
    pub origin: Point<Pixels>,
    /// The child gets this much height at most, if it has `max_h_full()`.
    pub max_height: Pixels,
}

type Place = Box<dyn FnOnce(Size<Pixels>, &mut Window, &mut App) -> Option<Placed>>;

/// Lays `child` out, asks `place` where something of that size goes, and draws it there, all in
/// the same frame. `None` leaves it out. For the content of an [`overlay`].
pub(crate) fn floating(
    child: Effect,
    place: impl FnOnce(Size<Pixels>, &mut Window, &mut App) -> Option<Placed> + 'static,
) -> Floating {
    Floating {
        child: Some(child),
        place: Some(Box::new(place)),
    }
}

pub(crate) struct Floating {
    child: Option<Effect>,
    place: Option<Place>,
}

impl Element for Floating {
    type RequestLayoutState = ();
    type PrepaintState = Option<Bounds<Pixels>>;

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
    ) -> (LayoutId, ()) {
        let style = Style {
            position: Position::Absolute,
            ..Style::default()
        };
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Bounds<Pixels>> {
        let (mut child, place) = (self.child.take()?, self.place.take()?);
        let (layout, ()) = child.request_layout(None, None, window, cx);
        let view = window.viewport_size();
        let mut available =
            Size::<AvailableSpace>::new(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
        window.compute_layout(layout, available, cx);
        let mut size = window.layout_bounds(layout).size;
        if size.width > view.width {
            available.width = AvailableSpace::Definite(view.width);
            window.compute_layout(layout, available, cx);
            size = window.layout_bounds(layout).size;
        }
        let placed = place(size, window, cx)?;
        if size.height > placed.max_height {
            available.height = AvailableSpace::Definite(placed.max_height);
            window.compute_layout(layout, available, cx);
            size = window.layout_bounds(layout).size;
        }
        let bounds = Bounds::new(placed.at, size);
        let mut child = child.transform(placed.transform).origin(
            placed.origin.x / size.width.max(px(1.)),
            placed.origin.y / size.height.max(px(1.)),
        );
        window.with_absolute_element_offset(placed.at, |window| {
            child.prepaint(None, None, bounds, &mut (), window, cx);
        });
        self.child = Some(child);
        Some(bounds)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        bounds: &mut Option<Bounds<Pixels>>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let (Some(child), Some(bounds)) = (&mut self.child, *bounds) {
            child.paint(None, None, bounds, &mut (), &mut (), window, cx);
        }
    }
}

/// One stay of something in the window, from when it opens until it has left.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Mount {
    pub shown: bool,
    /// Different for every stay, to give each its own state.
    pub stay: usize,
    /// How often it opened, counting when it does so while leaving.
    pub opened: usize,
    open: bool,
}

/// Tells one stay from the next, like `AnimatePresence` around a single child. Call it on every
/// render, and set `shown` to `false` once it has left.
pub(crate) fn mounted(open: bool, window: &mut Window, cx: &mut App) -> (Entity<Mount>, Mount) {
    let state = window.use_keyed_state("mount", cx, |_, _| Mount::default());
    let now = state.update(cx, |mount, _| {
        if open && !mount.open {
            mount.opened += 1;
            mount.stay += usize::from(!mount.shown);
            mount.shown = true;
        }
        mount.open = open;
        *mount
    });
    (state, now)
}

/// Moves focus to the first thing in `panel` that Tab reaches, or to the panel itself. Both have to
/// be on screen already.
pub(crate) fn focus_first(panel: &FocusHandle, window: &mut Window, cx: &mut App) {
    panel.focus(window, cx);
    move_focus(false, window, cx);
    // Tab goes through the panel right after the panel itself.
    if !panel.contains_focused(window, cx) {
        panel.focus(window, cx);
    }
}

/// Moves focus that is in the first, or nowhere, to the second. A press elsewhere has moved it
/// already, and it stays where it landed.
pub(crate) fn give_back([panel, to]: [FocusHandle; 2], window: &mut Window, cx: &mut App) {
    if window.focused(cx).is_none() || panel.contains_focused(window, cx) {
        to.focus(window, cx);
    }
}

const EXIT: Transition = Transition::tween(0.12, Ease::OUT);
/// The panel grows out of its trigger from this scale and distance, and leaves less far.
const HIDDEN: [f32; 2] = [0.94, 6.];
const SHOWN: [f32; 2] = [1., 0.];
const GONE: [f32; 2] = [0.97, 3.];

type Anchor = Rc<dyn Fn(&App) -> Option<Bounds<Pixels>>>;

/// A dropdown's panel, or a submenu's.
pub(crate) struct Popup {
    pub menu: Rc<Menu>,
    pub entries: Vec<Part>,
    pub open: bool,
    /// Skips the open or close animation: the keyboard asked for it.
    pub instant: bool,
    pub request: Request,
    pub focus: FocusHandle,
    /// The menu this is a submenu of.
    pub parent: Option<Entity<Level>>,
    /// Follows the panel.
    pub bounds: BoundsTracker,
    /// Where the anchor is.
    pub anchor: Anchor,
    pub side: Side,
    pub align: Align,
    pub gap: Pixels,
    pub style: StyleRefinement,
}

impl Popup {
    /// The panel while it is open or leaving. Call it on every render, inside an id of its own.
    pub(crate) fn render(self, window: &mut Window, cx: &mut App) -> Option<Overlay> {
        let Self {
            menu,
            entries,
            open,
            instant,
            request,
            focus,
            parent,
            bounds,
            anchor,
            side,
            align,
            gap,
            style,
        } = self;
        let (state, mount) = mounted(open, window, cx);
        if !mount.shown {
            return None;
        }
        window.with_id(("stay", mount.stay), |window| {
            let reduce = motion::reduced_motion(cx);
            let (fade, grow) = match (instant, open, reduce) {
                (true, ..) => (Transition::NONE, Transition::NONE),
                (_, true, true) => (Transition::tween(0.15, Ease::OUT), Transition::NONE),
                (_, true, false) => (EXIT, Transition::tween(0.2, Ease::OUT)),
                (_, false, _) => (EXIT, EXIT),
            };
            let (alpha, shape) = if open { (1., SHOWN) } else { (0., GONE) };
            let opacity = animated_from("opacity", 0., alpha, fade, window, cx);
            let shape = animated_from("shape", HIDDEN, shape, grow, window, cx);
            let [scale, travel] = if reduce { SHOWN } else { shape };
            if !open && opacity == 0. {
                state.update(cx, |mount, _| mount.shown = false);
                return None;
            }

            let level = Level::state(focus, window, cx);
            let body = Body {
                menu,
                level: level.clone(),
                entries,
                present: open,
                request: (mount.opened, request),
                parent,
                bounds: bounds.clone(),
                style,
            };
            let body = effect(body.render(window, cx)).opacity(opacity);
            let overlay = overlay(
                "overlay",
                floating(body, move |size, window, cx| {
                    let held = level.read(cx).placement;
                    // A panel on its way out stays where it was.
                    let placement: Placement = match (open, held, anchor(cx)) {
                        (false, Some(held), _) => held,
                        (_, _, Some(anchor)) => {
                            let view = window.viewport_size();
                            place(anchor, size, side, align, gap, VIEWPORT_PADDING, view)
                        }
                        _ => return None,
                    };
                    level.update(cx, |level, _| level.placement = Some(placement));
                    let (x, y) = match placement.side {
                        Side::Top => (0., travel),
                        Side::Bottom => (0., -travel),
                        Side::Left => (travel, 0.),
                        Side::Right => (-travel, 0.),
                    };
                    Some(Placed {
                        at: placement.at,
                        transform: Transform::new().translate(x, y).scale(scale),
                        origin: placement.origin,
                        max_height: placement.max_height,
                    })
                }),
            );
            // A press in a submenu is inside the menu that it belongs to.
            Some(overlay.panel(&bounds))
        })
    }
}

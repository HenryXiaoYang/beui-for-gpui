//! The elements that watch a trigger and place its surface.

use super::{geometry::MARGIN, state::State};
use crate::{
    overlay::{Align, Placed, Side, position},
    prelude::*,
};
use gpui::{
    AvailableSpace, Bounds, DispatchPhase, Element, Entity, GlobalElementId, Hitbox,
    HitboxBehavior, InspectorElementId, LayoutId, MouseDownEvent, MouseExitEvent, MouseMoveEvent,
    Point, Style,
};
use std::{cell::Cell, panic::Location, rc::Rc};

/// Lays out and paints as the child alone, and watches the pointer over it.
pub(super) struct Trigger {
    pub(super) id: ElementId,
    pub(super) state: Entity<State>,
    pub(super) child: Option<AnyElement>,
    pub(super) anchor: Option<Bounds<Pixels>>,
    pub(super) layer: Option<AnyElement>,
}

impl Element for Trigger {
    type RequestLayoutState = ();
    type PrepaintState = Hitbox;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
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
        let layout = match &mut self.child {
            Some(child) => child.request_layout(window, cx),
            None => window.request_layout(absolute(), [], cx),
        };
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Hitbox {
        // Not a place for focus itself, but it hears of focus on anything inside.
        let focus = self.state.read(cx).focus.clone();
        window.set_focus_handle(&focus, cx);
        if let Some(child) = &mut self.child {
            child.prepaint(window, cx);
        }
        let bounds = self.anchor.unwrap_or(bounds);
        // On top of the child's own, which may block those below.
        let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        let shown = bounds.is_empty() || window.content_mask().bounds.intersects(&bounds);
        let moved = self.state.update(cx, |state, _| {
            let before = state.trigger.replace((bounds, !shown));
            // A pointer that stands still is by something else after the trigger has scrolled.
            state.open
                && state.cursor.is_some()
                && before.is_some_and(|(before, _)| before.origin != bounds.origin)
        });
        if moved {
            let state = self.state.clone();
            window.defer(cx, move |window, cx| {
                state.update(cx, |state, cx| state.finish(false, window, cx));
            });
        }
        if let Some(layer) = &mut self.layer {
            let view = window.viewport_size().map(AvailableSpace::Definite);
            layer.prepaint_as_root(Point::default(), view, window, cx);
        }
        hitbox
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        hitbox: &mut Hitbox,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(child) = &mut self.child {
            child.paint(window, cx);
        }
        let over = {
            let hitbox = hitbox.clone();
            move |state: &State, window: &Window| {
                let surface = state.surface.as_ref();
                (
                    hitbox.is_hovered(window),
                    surface.is_some_and(|surface| surface.is_hovered(window)),
                )
            }
        };

        // Scrolling and layout can bring the trigger under a pointer that doesn't move. Hit tests
        // say nothing while the keyboard is in use.
        let state = self.state.read(cx);
        let now = over(state, window);
        if !window.last_input_was_keyboard()
            && !state.outside_window
            && now != (state.over_trigger, state.over_surface)
        {
            let state = self.state.clone();
            window.defer(cx, move |window, cx| {
                let at = window.mouse_position();
                state.update(cx, |state, cx| {
                    state.pointer_moved(at, now.0, now.1, state.held, window, cx)
                });
            });
        }

        let (state, over_now) = (self.state.clone(), over.clone());
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture {
                return;
            }
            state.update(cx, |state, cx| {
                state.outside_window = false;
                let (trigger, surface) = over_now(state, window);
                let pressed = event.pressed_button.is_some();
                state.pointer_moved(event.position, trigger, surface, pressed, window, cx);
            });
        });
        let state = self.state.clone();
        window.on_mouse_event(move |_: &MouseExitEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture {
                state.update(cx, |state, cx| state.pointer_left_window(window, cx));
            }
        });
        let state = self.state.clone();
        window.on_mouse_event(move |_: &MouseDownEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture {
                state.update(cx, |state, cx| {
                    let (trigger, surface) = over(state, window);
                    state.pointer_pressed(trigger, surface, window, cx);
                });
            }
        });
    }
}

fn absolute() -> Style {
    Style {
        position: gpui::Position::Absolute,
        ..Style::default()
    }
}

/// Puts the surface by the trigger, whose box this frame is known by the time this is placed.
pub(super) struct Floating {
    pub(super) state: Entity<State>,
    pub(super) surface: AnyElement,
    pub(super) placement: (Side, Align),
    pub(super) side_offset: Option<Pixels>,
    pub(super) anchor_point: Option<(f32, f32)>,
    pub(super) open: bool,
    pub(super) follow_cursor: bool,
    pub(super) tip: Option<Rc<Cell<Option<Tip>>>>,
}

impl Floating {
    fn place(&self, panel: gpui::Size<Pixels>, window: &Window, cx: &App) -> Option<Placed> {
        let state = self.state.read(cx);
        let (trigger, scrolled_away) = state.trigger?;
        if !self.open {
            // It fades out where it was.
            return state.placed;
        }
        let cursor = state.cursor.filter(|_| self.follow_cursor);
        let point = cursor.or_else(|| {
            let (x, y) = self.anchor_point?;
            Some(trigger.origin + point(trigger.size.width * x, trigger.size.height * y))
        });
        // A label over whatever scrolled into its trigger's place describes nothing there.
        if scrolled_away && point.is_none() {
            return None;
        }
        // Holds its side by a cursor, so crossing the middle doesn't bounce it to and fro.
        let placement = match state.placed {
            Some(placed) if cursor.is_some() => (placed.side, placed.align),
            _ => self.placement,
        };
        let gap = if cursor.is_some() { 12. } else { 8. };
        let mut placed = position(
            point.map_or(trigger, |at| Bounds::new(at, gpui::Size::default())),
            panel,
            window.viewport_size(),
            placement,
            self.side_offset.unwrap_or(px(gap)),
            MARGIN,
            self.tip.is_some(),
        );
        let scale = window.scale_factor();
        placed.origin = placed.origin.map(|at| (at * scale).round() / scale);
        Some(placed)
    }
}

impl Element for Floating {
    type RequestLayoutState = ();
    /// Whether it shows.
    type PrepaintState = bool;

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
        (window.request_layout(absolute(), [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        let content = size(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
        let panel = self.surface.layout_as_root(content, window, cx);
        let placed = self.place(panel, window, cx);
        let hitbox = placed
            .filter(|_| self.open && !self.follow_cursor)
            .map(|placed| {
                let bounds = Bounds::new(placed.origin, panel);
                window.insert_hitbox(bounds, HitboxBehavior::BlockMouseExceptScroll)
            });
        self.state.update(cx, |state, _| {
            state.surface = hitbox;
            state.placed = placed.or(state.placed);
        });
        let Some(placed) = placed else {
            return false;
        };
        if let Some(tip) = &self.tip {
            tip.set(Some(Tip {
                side: placed.side,
                at: placed.arrow,
            }));
        }
        self.surface.prepaint_at(placed.origin, window, cx);
        true
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        shows: &mut bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        if *shows {
            self.surface.paint(window, cx);
        }
    }
}

/// Where the arrow is, once the surface has been placed.
#[derive(Clone, Copy)]
pub(super) struct Tip {
    pub(super) side: Side,
    pub(super) at: f32,
}

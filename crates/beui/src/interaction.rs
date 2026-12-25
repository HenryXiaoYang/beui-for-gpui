//! Pointer state that components animate from.

use gpui::{
    App, Div, ElementId, Entity, InteractiveElement as _, MouseButton, Pixels, Point, Stateful,
    StatefulInteractiveElement as _, Window,
};

/// Whether the pointer is over an element and holding it down.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pointer {
    pub hovered: bool,
    /// Down since it was pressed on this element, wherever it is now: `motion`'s `whileTap`.
    pub pressed: bool,
}

/// Follows the pointer for the element given to [`PointerTracker::track`].
pub fn pointer(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> PointerTracker {
    let state = window.use_keyed_state(id, cx, |_, _| Pointer::default());
    PointerTracker {
        now: *state.read(cx),
        state,
    }
}

pub struct PointerTracker {
    now: Pointer,
    state: Entity<Pointer>,
}

impl std::ops::Deref for PointerTracker {
    type Target = Pointer;

    fn deref(&self) -> &Pointer {
        &self.now
    }
}

impl PointerTracker {
    pub fn track(&self, element: Stateful<Div>) -> Stateful<Div> {
        let set = |change: fn(&mut Pointer, bool)| {
            let state = self.state.clone();
            move |value: bool, cx: &mut App| {
                state.update(cx, |pointer, cx| {
                    let before = *pointer;
                    change(pointer, value);
                    if *pointer != before {
                        cx.notify();
                    }
                });
            }
        };
        let hover = set(|pointer, value| pointer.hovered = value);
        let press = set(|pointer, value| pointer.pressed = value);
        let (release, release_out) = (press.clone(), press.clone());
        element
            // As in a browser, a key press doesn't end a hover.
            .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
            .on_hover(move |hovered, _, cx| hover(*hovered, cx))
            .on_mouse_down(MouseButton::Left, move |_, _, cx| press(true, cx))
            .on_mouse_up(MouseButton::Left, move |_, _, cx| release(false, cx))
            .on_mouse_up_out(MouseButton::Left, move |_, _, cx| release_out(false, cx))
    }
}

/// Where an element was last painted, for positioning things relative to it. Put
/// [`BoundsTracker::probe`] in the element, which must be positioned (`relative()`).
pub fn bounds_tracker(
    id: impl Into<ElementId>,
    window: &mut Window,
    cx: &mut App,
) -> BoundsTracker {
    let state = window.use_keyed_state(id, cx, |_, _| None);
    BoundsTracker(state)
}

#[derive(Clone)]
pub struct BoundsTracker(Entity<Option<gpui::Bounds<Pixels>>>);

impl BoundsTracker {
    /// In window coordinates. `None` until the element's first frame, after which the view
    /// renders again.
    pub fn get(&self, cx: &App) -> Option<gpui::Bounds<Pixels>> {
        *self.0.read(cx)
    }

    /// `point` relative to the element's top left corner.
    pub fn local(&self, point: Point<Pixels>, cx: &App) -> Option<Point<Pixels>> {
        self.get(cx).map(|bounds| point - bounds.origin)
    }

    /// An invisible child that reports the bounds of its positioned parent.
    pub fn probe(&self) -> impl gpui::IntoElement + use<> {
        use crate::style::TailwindExt as _;
        let state = self.0.clone();
        gpui::canvas(
            move |bounds, window, cx| {
                state.update(cx, |last, _| {
                    if *last != Some(bounds) {
                        *last = Some(bounds);
                        window.request_animation_frame();
                    }
                });
            },
            |_, _, _, _| {},
        )
        .cover()
    }
}

/// A step of a drag that started on an element, whose pointer may now be anywhere.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DragEvent {
    pub phase: DragPhase,
    /// Where the pointer is, in window coordinates.
    pub position: Point<Pixels>,
    /// How far it is from where it was pressed.
    pub offset: Point<Pixels>,
    /// Pixels per second over the last tenth of a second.
    pub velocity: Point<Pixels>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragPhase {
    /// The press itself, before any movement.
    Start,
    Move,
    /// The button came up, wherever that was.
    End,
}

struct DragState {
    start: Point<Pixels>,
    /// Recent positions and their times, for the velocity.
    trail: Vec<(f64, Point<Pixels>)>,
}

impl DragState {
    fn event(&self, phase: DragPhase, position: Point<Pixels>, now: f64) -> DragEvent {
        let velocity = match self.trail.iter().find(|(at, _)| now - at <= 0.1) {
            Some((at, from)) if now - at > 0.001 => {
                (position - *from).map(|d| d / (now - at) as f32)
            }
            _ => Point::default(),
        };
        DragEvent {
            phase,
            position,
            offset: position - self.start,
            velocity,
        }
    }
}

/// Calls `on_drag` for a press on `element` and everything the pointer does until it is released,
/// like `setPointerCapture`. For sliders, sheets, reordering and swipes.
pub fn draggable(
    id: impl Into<ElementId>,
    element: Stateful<Div>,
    window: &mut Window,
    cx: &mut App,
    on_drag: impl Fn(&DragEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    use crate::style::TailwindExt as _;
    use gpui::{MouseMoveEvent, MouseUpEvent, ParentElement as _};
    let on_drag = std::rc::Rc::new(on_drag);
    let state = window.use_keyed_state(id, cx, |_, _| None::<DragState>);
    let (pressed, call) = (state.clone(), on_drag.clone());
    element
        .on_mouse_down(MouseButton::Left, move |event, window, cx| {
            let now = crate::motion::now(cx);
            let drag = DragState {
                start: event.position,
                trail: vec![(now, event.position)],
            };
            let event = drag.event(DragPhase::Start, event.position, now);
            pressed.update(cx, |state, _| *state = Some(drag));
            call(&event, window, cx);
        })
        .child(
            // Listens on the window, because the pointer leaves the element while dragging.
            gpui::canvas(
                |_, _, _| {},
                move |_, _, window, _| {
                    let (moving, call) = (state.clone(), on_drag.clone());
                    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                        if phase != gpui::DispatchPhase::Capture {
                            return;
                        }
                        let now = crate::motion::now(cx);
                        let event = moving.update(cx, |state, _| {
                            let drag = state.as_mut()?;
                            drag.trail.retain(|(at, _)| now - at <= 0.1);
                            drag.trail.push((now, event.position));
                            Some(drag.event(DragPhase::Move, event.position, now))
                        });
                        if let Some(event) = event {
                            call(&event, window, cx);
                        }
                    });
                    window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                        if phase != gpui::DispatchPhase::Capture
                            || event.button != MouseButton::Left
                        {
                            return;
                        }
                        let now = crate::motion::now(cx);
                        if let Some(drag) = state.update(cx, |state, _| state.take()) {
                            on_drag(&drag.event(DragPhase::End, event.position, now), window, cx);
                        }
                    });
                },
            )
            .cover(),
        )
}

/// Whether to show a focus ring on what `focus` tracks: CSS `:focus-visible`. It has to have been
/// focused with the keyboard; pressing it afterwards doesn't hide the ring.
// shortcut: Chrome also shows it when code moves the focus away from something that shows one,
// after a click; track what the last press focused if a component needs that.
pub fn focus_visible(
    id: impl Into<ElementId>,
    focus: &gpui::FocusHandle,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    // Focused, and by keyboard.
    let state = window.use_keyed_state(id, cx, |_, _| (false, false));
    let focused = focus.is_focused(window);
    let by_keyboard = window.last_input_was_keyboard();
    state.update(cx, |state, _| {
        if state.0 != focused {
            *state = (focused, focused && by_keyboard);
        }
        state.1
    })
}

/// Makes focus behave as in a browser, for the root of a window: Tab and Shift+Tab move it, and a
/// press on something that can't take it drops it. Leave this out if the app handles those itself,
/// as gpui-kit does.
pub fn browser_focus(root: Div, window: &mut Window, cx: &mut App) -> Div {
    // Keys only reach elements on the way to the focused one, so when nothing has focus the root
    // holds it.
    let resting = window
        .use_keyed_state("browser-focus", cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    if window.focused(cx).is_none() {
        window.focus(&resting, cx);
    }
    root.track_focus(&resting).on_key_down(|event, window, cx| {
        let modifiers = event.keystroke.modifiers;
        if event.keystroke.key == "tab" && !modifiers.control && !modifiers.platform {
            if modifiers.shift {
                window.focus_prev(cx);
            } else {
                window.focus_next(cx);
            }
            cx.stop_propagation();
        }
    })
}

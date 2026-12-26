//! Pointer state that components animate from.

use gpui::{
    App, Div, ElementId, Entity, InteractiveElement as _, MouseButton, Pixels, Point, Stateful,
    StatefulInteractiveElement as _, Window,
};

/// Whether the pointer is over an element and holding it down.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pointer {
    pub hovered: bool,
    /// Down since it was pressed on this element, wherever it is now, or Enter is held on it:
    /// `motion`'s `whileTap`.
    pub pressed: bool,
}

#[derive(Default)]
struct Tracked {
    pointer: Pointer,
    /// What had focus when Enter went down.
    key: Option<gpui::FocusHandle>,
}

/// Follows the pointer for the element given to [`PointerTracker::track`]. Track a disabled element
/// too and ignore the result, or it is out of date when the element is enabled again.
pub fn pointer(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> PointerTracker {
    let state = window.use_keyed_state(id, cx, |_, _| Tracked::default());
    let focused = window.focused(cx);
    let now = state.update(cx, |tracked, _| {
        // The key comes up elsewhere if focus has moved meanwhile.
        if tracked.key.is_some() && tracked.key != focused {
            tracked.key = None;
            tracked.pointer.pressed = false;
        }
        tracked.pointer
    });
    PointerTracker { now, state }
}

pub struct PointerTracker {
    now: Pointer,
    state: Entity<Tracked>,
}

impl std::ops::Deref for PointerTracker {
    type Target = Pointer;

    fn deref(&self) -> &Pointer {
        &self.now
    }
}

impl PointerTracker {
    pub fn track(&self, element: Stateful<Div>) -> Stateful<Div> {
        let change = |change: fn(&mut Pointer, bool)| {
            let state = self.state.clone();
            move |value: bool, cx: &mut App| {
                state.update(cx, |tracked, cx| {
                    let before = tracked.pointer;
                    change(&mut tracked.pointer, value);
                    if tracked.pointer != before {
                        cx.notify();
                    }
                });
            }
        };
        let hover = change(|pointer, hovered| {
            // GPUI reports the end of a hover as soon as something is pressed. Where the pointer
            // is then shows on release.
            pointer.hovered = hovered || pointer.pressed && pointer.hovered;
        });
        let press = change(|pointer, _| pointer.pressed = true);
        let release = change(|pointer, inside| {
            if pointer.pressed {
                *pointer = Pointer {
                    hovered: inside,
                    pressed: false,
                };
            }
        });
        let release_out = release.clone();
        let (key_down, key_up) = (self.state.clone(), self.state.clone());
        element
            // As in a browser, a key press doesn't end a hover.
            .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
            .on_hover(move |hovered, _, cx| hover(*hovered, cx))
            .on_mouse_down(MouseButton::Left, move |_, _, cx| press(true, cx))
            .on_mouse_up(MouseButton::Left, move |_, _, cx| release(true, cx))
            .on_mouse_up_out(MouseButton::Left, move |_, _, cx| release_out(false, cx))
            .on_key_down(move |event, window, cx| {
                if event.keystroke.key == "enter" && !event.is_held {
                    let focused = window.focused(cx);
                    key_down.update(cx, |tracked, cx| {
                        tracked.key = focused;
                        tracked.pointer.pressed = true;
                        cx.notify();
                    });
                }
            })
            .on_key_up(move |event, _, cx| {
                if event.keystroke.key == "enter" {
                    key_up.update(cx, |tracked, cx| {
                        if tracked.key.take().is_some() {
                            tracked.pointer.pressed = false;
                            cx.notify();
                        }
                    });
                }
            })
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

    /// An invisible child that reports the bounds of its positioned parent, without its border.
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

/// Whether at least `amount` of an element, from 0 to 1, has been visible at some time: `useInView`
/// with `once`. Put [`InView::probe`] in the element, which must be positioned (`relative()`).
pub fn in_view(id: impl Into<ElementId>, amount: f32, window: &mut Window, cx: &mut App) -> InView {
    InView {
        seen: window.use_keyed_state(id, cx, |_, _| false),
        amount,
    }
}

pub struct InView {
    seen: Entity<bool>,
    amount: f32,
}

impl InView {
    pub fn seen(&self, cx: &App) -> bool {
        *self.seen.read(cx)
    }

    /// An invisible child that watches its positioned parent.
    pub fn probe(&self) -> impl gpui::IntoElement + use<> {
        use crate::style::TailwindExt as _;
        let (seen, amount) = (self.seen.clone(), self.amount);
        gpui::canvas(
            move |bounds, window, cx| {
                let area =
                    |size: gpui::Size<Pixels>| f32::from(size.width) * f32::from(size.height);
                let shown = area(bounds.intersect(&window.content_mask().bounds).size);
                if !*seen.read(cx) && shown > 0. && shown >= amount * area(bounds.size) {
                    seen.update(cx, |seen, _| *seen = true);
                    window.request_animation_frame();
                }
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

/// How far back the speed of a drag is measured, in seconds.
const SPAN: f64 = 0.1;
/// The time between two frames, in seconds.
const FRAME: f64 = 0.016;

struct DragState {
    start: Point<Pixels>,
    /// Recent positions and their times, for the velocity.
    trail: Vec<(f64, Point<Pixels>)>,
}

impl DragState {
    fn moved(&mut self, now: f64, position: Point<Pixels>) {
        // `motion` notes it in the next frame.
        self.trail.push((now + FRAME, position));
        // The last one that is older than that is kept to measure from.
        while self.trail.len() > 2 && now + FRAME - self.trail[1].0 > SPAN {
            self.trail.remove(0);
        }
    }

    /// As `motion` measures it, which notes the position in every frame, moved or not, and compares
    /// the last with the first one that is more than a tenth of a second older.
    fn velocity(&self, now: f64) -> Point<Pixels> {
        let Some((moved, to)) = self.trail.last().copied() else {
            return Point::default();
        };
        let last = if now - moved > FRAME * 0.5 {
            now
        } else {
            moved
        };
        let older = self.trail.iter().rfind(|(at, _)| last - at > SPAN);
        let (since, from) = match older {
            Some((at, from)) => (at.max(last - SPAN - FRAME * 0.75), *from),
            None => self.trail[0],
        };
        let seconds = (last - since) as f32;
        if seconds < 1e-4 {
            return Point::default();
        }
        (to - from).map(|distance| distance / seconds)
    }

    fn event(&self, phase: DragPhase, position: Point<Pixels>, now: f64) -> DragEvent {
        let velocity = self.velocity(now);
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
                            // The button came up where the window couldn't see it.
                            if event.pressed_button != Some(MouseButton::Left) {
                                let end = drag.event(DragPhase::End, event.position, now);
                                *state = None;
                                return Some(end);
                            }
                            drag.moved(now, event.position);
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
/// focused with the keyboard, or a key pressed on it since; pressing it with the pointer afterwards
/// doesn't hide the ring.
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
            *state = (focused, false);
        }
        state.1 |= focused && by_keyboard;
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

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, px};

    fn speed(trail: &[(f64, f32)], now: f64) -> f32 {
        let mut drag = DragState {
            start: Point::default(),
            trail: vec![(trail[0].0, point(px(trail[0].1), px(0.)))],
        };
        for (at, x) in &trail[1..] {
            drag.moved(*at, point(px(*x), px(0.)));
        }
        drag.velocity(now).x.into()
    }

    #[test]
    fn a_release_has_the_speed_of_the_last_tenth_of_a_second() {
        assert_eq!(speed(&[(0., 0.)], 0.), 0.);
        assert!((speed(&[(0., 0.), (0.034, 10.)], 0.05) - 200.).abs() < 0.1);
        // A steady drag, let go a frame after its last movement.
        let steady: Vec<_> = (0..20)
            .map(|i| (f64::from(i) * 0.016, i as f32 * 4.))
            .collect();
        assert!((speed(&steady, 0.32) - 250.).abs() < 0.1);
        // Rest before letting go.
        assert_eq!(speed(&steady, 0.6), 0.);
        assert!((1. ..250.).contains(&speed(&steady, 0.36)));
        // Rest before setting off doesn't slow it down.
        assert!(speed(&[(0., 0.), (1., 10.), (1.05, 20.)], 1.05) > 150.);
    }
}

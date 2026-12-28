//! Pointer state that components animate from.

use gpui::{
    App, Axis, Bounds, Div, ElementId, Entity, FocusHandle, Global, InteractiveElement as _,
    KeyDownEvent, Keystroke, MouseButton, Pixels, Point, Stateful, StatefulInteractiveElement as _,
    WeakFocusHandle, Window, WindowId, px,
};
use std::{collections::HashMap, rc::Rc};

/// Whether the pointer is over an element and holding it down.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pointer {
    /// The pointer is over the element. Stays `true` while the element is held and the pointer
    /// leaves it.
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
    let (now, by_key) = state.update(cx, |tracked, _| {
        // The key comes up elsewhere if focus has moved meanwhile.
        if tracked.key.is_some() && tracked.key != focused {
            tracked.key = None;
            tracked.pointer.pressed = false;
        }
        (tracked.pointer, tracked.key.is_some())
    });
    PointerTracker { now, by_key, state }
}

/// The [`Pointer`] of one element, from [`pointer()`]. Read `.hovered` and `.pressed` right from it.
pub struct PointerTracker {
    now: Pointer,
    by_key: bool,
    state: Entity<Tracked>,
}

impl std::ops::Deref for PointerTracker {
    type Target = Pointer;

    fn deref(&self) -> &Pointer {
        &self.now
    }
}

impl PointerTracker {
    /// Whether it is held by the Enter key. `whileTap` ignores that key where it is not on the
    /// element that takes focus, such as a label around an `<input>`.
    pub fn pressed_by_key(&self) -> bool {
        self.by_key && self.now.pressed
    }

    /// Adds the listeners that keep it up to date. Pass the element whose pointer it is.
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

/// Knows where an element is, from [`bounds_tracker`].
#[derive(Clone)]
pub struct BoundsTracker(Entity<Option<Bounds<Pixels>>>);

impl BoundsTracker {
    /// In window coordinates. `None` until the element's first frame, after which the view
    /// renders again.
    pub fn get(&self, cx: &App) -> Option<Bounds<Pixels>> {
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

/// Whether at least `amount` of `bounds`, from 0 to 1, can be seen. Ask while prepainting.
pub(crate) fn shows(bounds: Bounds<Pixels>, amount: f32, margin: f32, window: &Window) -> bool {
    let area = |size: gpui::Size<Pixels>| f32::from(size.width) * f32::from(size.height);
    let view = window.content_mask().bounds.dilate(px(margin));
    let shown = area(bounds.intersect(&view).size);
    shown > 0. && shown >= amount * area(bounds.size)
}

/// Whether at least `amount` of an element, from 0 to 1, has been visible at some time: `useInView`
/// with `once`. Put [`InView::probe`] in the element, which must be positioned (`relative()`).
pub fn in_view(id: impl Into<ElementId>, amount: f32, window: &mut Window, cx: &mut App) -> InView {
    InView {
        seen: window.use_keyed_state(id, cx, |_, _| false),
        amount,
        once: true,
        margin: 0.,
    }
}

/// Knows whether an element has been scrolled into view, from [`in_view`].
pub struct InView {
    seen: Entity<bool>,
    amount: f32,
    once: bool,
    margin: f32,
}

impl InView {
    /// Whether it still counts as seen after it has left, as it does by default.
    pub fn once(mut self, once: bool) -> Self {
        self.once = once;
        self
    }

    /// Takes what can be seen for this many pixels larger on every side.
    pub fn margin(mut self, pixels: f32) -> Self {
        self.margin = pixels;
        self
    }

    /// Whether enough of it is visible, or was before. `false` in its first frame.
    pub fn seen(&self, cx: &App) -> bool {
        *self.seen.read(cx)
    }

    /// An invisible child that watches its positioned parent.
    pub fn probe(&self) -> impl gpui::IntoElement + use<> {
        use crate::style::TailwindExt as _;
        let (seen, amount) = (self.seen.clone(), self.amount);
        let (once, margin) = (self.once, self.margin);
        gpui::canvas(
            move |bounds, window, cx| {
                let before = *seen.read(cx);
                let now = shows(bounds, amount, margin, window) || (once && before);
                if now != before {
                    seen.update(cx, |seen, _| *seen = now);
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
    /// Whether the drag starts, goes on or ends here.
    pub phase: DragPhase,
    /// Where the pointer is, in window coordinates.
    pub position: Point<Pixels>,
    /// How far it is from where it was pressed.
    pub offset: Point<Pixels>,
    /// Pixels per second over the last tenth of a second.
    pub velocity: Point<Pixels>,
}

/// Where in a drag a [`DragEvent`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragPhase {
    /// The press itself, before any movement.
    Start,
    /// The pointer has moved.
    Move,
    /// The button came up, wherever that was.
    End,
}

/// How far the pointer has to go before `motion` takes it for a drag, in pixels.
const THRESHOLD: f32 = 3.;
/// How far back the speed of a drag is measured, in seconds.
const SPAN: f64 = 0.1;
/// The time between two frames, in seconds.
const FRAME: f64 = 0.016;

struct DragState {
    start: Point<Pixels>,
    /// Recent positions and their times, for the velocity. The press isn't one of them, so that
    /// resting before setting off doesn't slow a flick down.
    trail: Vec<(f64, Point<Pixels>)>,
}

impl DragState {
    fn moved(&mut self, now: f64, position: Point<Pixels>) {
        if self.trail.is_empty() && (position - self.start).magnitude() < f64::from(THRESHOLD) {
            return;
        }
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
                trail: Vec::new(),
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

thread_local! {
    /// Whether the last key was a plain one. Unknown since the pointer was used.
    static PLAIN_KEY: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// Whether an address leads to a page or a mail. One that comes from a model or another person can
/// be of any kind, and others start an app or open a file.
pub fn is_web_link(url: &str) -> bool {
    let scheme = url.trim_start().split_once(':').map(|(scheme, _)| scheme);
    scheme.is_some_and(|scheme| {
        ["http", "https", "mailto"]
            .iter()
            .any(|known| scheme.eq_ignore_ascii_case(known))
    })
}

/// Opens an address if it [`is_web_link`].
pub fn open_web_link(url: &str, cx: &App) {
    if is_web_link(url) {
        cx.open_url(url);
    }
}

/// Whether a browser would show where the focus is: after a key, but not after a shortcut.
fn shows_focus(window: &Window) -> bool {
    if !window.last_input_was_keyboard() {
        PLAIN_KEY.set(None);
    }
    PLAIN_KEY.get() == Some(true)
}

pub(crate) fn init(cx: &mut App) {
    cx.intercept_keystrokes(|event, window, _| {
        let keys = event.keystroke.modifiers;
        let plain = !keys.control && !keys.platform;
        // GPUI has drawn already for this key.
        if PLAIN_KEY.replace(Some(plain)) != Some(plain) {
            window.refresh();
        }
    })
    .detach();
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
    let by_keyboard = shows_focus(window);
    state.update(cx, |state, _| {
        if state.0 != focused {
            *state = (focused, false);
        }
        state.1 |= focused && by_keyboard;
        state.1
    })
}

/// Focus in a group whose items share one tab stop: radio buttons, tabs, toolbars. Tab reaches one
/// item, and the arrow keys go on from there.
#[derive(Clone)]
pub struct Roving(Rc<[(FocusHandle, bool)]>);

impl Roving {
    /// Takes the focus handle of each item and whether it is enabled. Tab reaches the item
    /// `current`, or the first enabled one if that isn't enabled.
    pub fn new(
        items: impl IntoIterator<Item = (FocusHandle, bool)>,
        current: Option<usize>,
    ) -> Self {
        let mut items: Vec<_> = items.into_iter().collect();
        let enabled: Vec<_> = items.iter().map(|(_, enabled)| *enabled).collect();
        let stop = tab_stop(&enabled, current);
        for (at, (focus, _)) in items.iter_mut().enumerate() {
            *focus = focus.clone().tab_index(0).tab_stop(stop == Some(at));
        }
        Self(items.into())
    }

    /// For `track_focus` of the item `at`. Track disabled items too, so that Tab goes on from one
    /// that is disabled while it has focus.
    pub fn handle(&self, at: usize) -> &FocusHandle {
        &self.0[at].0
    }

    /// For `on_key_down` of the item `at`. An arrow key moves focus to the next enabled item,
    /// going round at the ends. Returns that item, which a radio group then picks. Only the arrows
    /// along `axis` count, or all four without one.
    pub fn arrow(
        &self,
        at: usize,
        axis: Option<Axis>,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<usize> {
        let modifiers = event.keystroke.modifiers;
        if modifiers.control || modifiers.alt || modifiers.platform {
            return None;
        }
        let (along, forward) = match event.keystroke.key.as_str() {
            "right" => (Axis::Horizontal, true),
            "left" => (Axis::Horizontal, false),
            "down" => (Axis::Vertical, true),
            "up" => (Axis::Vertical, false),
            _ => return None,
        };
        if axis.is_some_and(|axis| axis != along) {
            return None;
        }
        let enabled: Vec<_> = self.0.iter().map(|(_, enabled)| *enabled).collect();
        let next = neighbor(&enabled, at, forward)?;
        window.focus(self.handle(next), cx);
        cx.stop_propagation();
        Some(next)
    }
}

fn tab_stop(enabled: &[bool], current: Option<usize>) -> Option<usize> {
    current
        .filter(|&at| enabled.get(at) == Some(&true))
        .or_else(|| enabled.iter().position(|enabled| *enabled))
}

fn neighbor(enabled: &[bool], at: usize, forward: bool) -> Option<usize> {
    let count = enabled.len();
    (1..count)
        .map(|step| (at + if forward { step } else { count - step }) % count)
        .find(|&next| enabled[next])
}

/// Moves focus as Tab does in a browser, or Shift+Tab when `back`: past what is covered or on its way
/// out, where [`Window::focus_next`] stops. It stays where it is if there is nothing else.
pub fn move_focus(back: bool, window: &mut Window, cx: &mut App) {
    let start = window.focused(cx);
    let mut lap = None;
    loop {
        if back {
            window.focus_prev(cx);
        } else {
            window.focus_next(cx);
        }
        let now = window.focused(cx);
        let inert = window
            .context_stack()
            .iter()
            .any(|at| at.contains(crate::modal::INERT));
        if !inert || now.is_none() {
            return;
        }
        if now == lap {
            return match start {
                Some(start) => start.focus(window, cx),
                None => window.blur(cx),
            };
        }
        lap = lap.or(now);
    }
}

/// Whether nothing in the window has the focus. An app may keep the handle of an element that is
/// gone, which GPUI goes on taking for the focus.
pub(crate) fn no_focus(window: &Window, cx: &App) -> bool {
    let now = window.focused(cx);
    now.is_none_or(|now| !now.is_rendered(window))
}

/// What had the focus in each window when it was last drawn with it.
#[derive(Default)]
struct Focused(HashMap<WindowId, WeakFocusHandle>);

impl Global for Focused {}

/// Notes what has the focus, for [`lost_focus`]. Called as the window is drawn.
pub(crate) fn note_focus(window: &Window, cx: &mut App) {
    if let Some(now) = window.focused(cx).filter(|now| now.is_rendered(window)) {
        let focused = &mut cx.default_global::<Focused>().0;
        focused.insert(window.window_handle().window_id(), now.downgrade());
    }
}

/// As [`no_focus`], but not while the app has given the focus to an element that is only drawn later.
pub(crate) fn lost_focus(window: &Window, cx: &App) -> bool {
    let last = cx.try_global::<Focused>();
    let last = last.and_then(|last| last.0.get(&window.window_handle().window_id()));
    let now = window.focused(cx);
    now.is_none_or(|now| !now.is_rendered(window) && last.is_some_and(|last| *last == now))
}

fn is_tab(keystroke: &Keystroke) -> bool {
    let modifiers = keystroke.modifiers;
    keystroke.key == "tab" && !modifiers.control && !modifiers.platform
}

/// Makes focus behave as in a browser, for the root of a window: Tab and Shift+Tab move it, and a
/// press on something that can't take it drops it. Leave this out if the app handles those itself,
/// as gpui-kit does, and have Tab call [`move_focus`] there.
pub fn browser_focus(root: Div, window: &mut Window, cx: &mut App) -> Div {
    // Keys only reach elements on the way to the focused one, so when nothing has focus the root
    // holds it.
    let state = window.use_keyed_state("browser-focus", cx, |window, cx| {
        let this = window.window_handle();
        // The key would find no element to go to.
        let lost = cx.intercept_keystrokes(move |event, window, cx| {
            let keystroke = &event.keystroke;
            if is_tab(keystroke) && window.window_handle() == this && no_focus(window, cx) {
                move_focus(keystroke.modifiers.shift, window, cx);
                cx.stop_propagation();
            }
        });
        (cx.focus_handle(), lost)
    });
    let resting = state.read(cx).0.clone();
    note_focus(window, cx);
    if window.focused(cx).is_none() {
        window.focus(&resting, cx);
    }
    root.track_focus(&resting).on_key_down(|event, window, cx| {
        if is_tab(&event.keystroke) {
            move_focus(event.keystroke.modifiers.shift, window, cx);
            cx.stop_propagation();
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, px};

    #[test]
    fn a_group_has_one_tab_stop() {
        assert_eq!(tab_stop(&[true, true, false], Some(1)), Some(1));
        assert_eq!(tab_stop(&[false, true, true], None), Some(1));
        assert_eq!(tab_stop(&[true, true, false], Some(2)), Some(0));
        assert_eq!(tab_stop(&[true], Some(5)), Some(0));
        assert_eq!(tab_stop(&[false, false], Some(0)), None);
        assert_eq!(tab_stop(&[], None), None);
    }

    #[test]
    fn arrows_skip_disabled_items_and_go_round() {
        let enabled = [true, false, true, false];
        assert_eq!(neighbor(&enabled, 0, true), Some(2));
        assert_eq!(neighbor(&enabled, 2, true), Some(0));
        assert_eq!(neighbor(&enabled, 0, false), Some(2));
        assert_eq!(neighbor(&[true, false], 0, true), None);
        assert_eq!(neighbor(&[true], 0, false), None);
    }

    /// Moves by each of `steps` in turn, a frame each, after resting for `before` seconds, and lets
    /// go `after` seconds after the last frame.
    fn speed(before: f64, steps: &[f32], after: f64) -> f32 {
        let mut drag = DragState {
            start: Point::default(),
            trail: Vec::new(),
        };
        let (mut now, mut x) = (before, 0.);
        for step in steps {
            x += step;
            drag.moved(now, point(px(x), px(0.)));
            now += FRAME;
        }
        drag.velocity(now + after).x.into()
    }

    #[test]
    fn a_release_has_the_speed_it_has_in_motion() {
        // Measured in Chrome, on a page where nothing had moved for a while.
        for (before, steps, after, expected) in [
            (0., &[4.; 20][..], 0., 250.),
            (0., &[4.; 20], 0.048, 142.86),
            (0., &[4.; 20], 0.096, 35.71),
            (0., &[4.; 20], 0.16, 0.),
            (0., &[10.; 2], 0., 625.),
            (0., &[10.; 5], 0., 625.),
            (0., &[10.; 8], 0., 625.),
            (0.048, &[10.; 5], 0., 625.),
            (0.32, &[10.; 5], 0., 625.),
            (0., &[2.; 8], 0., 125.),
            (0., &[1., 1., 1., 10., 10.], 0., 625.),
        ] {
            let speed = speed(before, steps, after);
            assert!((speed - expected).abs() < 0.1, "{steps:?}: {speed}");
        }
        assert_eq!(speed(0., &[], 0.), 0.);
        // One step alone has no speed yet.
        assert_eq!(speed(0., &[10.], 0.), 0.);
    }

    #[gpui::test]
    fn a_shortcut_shows_no_focus_ring(cx: &mut gpui::TestAppContext) {
        struct Page(gpui::FocusHandle, std::rc::Rc<std::cell::Cell<bool>>);
        impl gpui::Render for Page {
            fn render(
                &mut self,
                window: &mut Window,
                cx: &mut gpui::Context<Self>,
            ) -> impl gpui::IntoElement {
                self.1.set(focus_visible("ring", &self.0, window, cx));
                {
                    use gpui::{InteractiveElement as _, Styled as _};
                    gpui::div().size_full().track_focus(&self.0)
                }
            }
        }
        cx.update(crate::init);
        let ringed = std::rc::Rc::new(std::cell::Cell::new(false));
        let (_, cx) = cx.add_window_view(|_, cx| Page(cx.focus_handle(), ringed.clone()));
        cx.simulate_click(
            gpui::point(gpui::px(9.), gpui::px(9.)),
            gpui::Modifiers::default(),
        );
        cx.simulate_keystrokes("ctrl-b");
        assert!(!ringed.get());
        cx.simulate_keystrokes("a");
        assert!(ringed.get());
    }
}

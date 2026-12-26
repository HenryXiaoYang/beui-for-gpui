//! What every slider shares: its value, and the pointer and keyboard that move it.

use crate::{
    interaction::{BoundsTracker, DragEvent, DragPhase, draggable},
    prelude::*,
};
use gpui::{AccessibleAction, CursorStyle, Div, Entity, FocusHandle, Role, Stateful, accesskit};
use std::rc::Rc;

pub(super) type OnChange = Rc<dyn Fn(f64, &mut Window, &mut App)>;
pub(super) type Format = Rc<dyn Fn(f64) -> SharedString>;
type Commit = Rc<dyn Fn(f64, &mut Window, &mut App)>;

/// A fast drag crosses many steps per frame. One tick per this many seconds keeps the sound a
/// texture rather than a buzz.
const TICK_GAP: f64 = 0.035;

/// The settings that all sliders have.
#[derive(Clone)]
pub(super) struct Options {
    pub value: Option<f64>,
    pub default_value: f64,
    pub on_change: Option<OnChange>,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub disabled: bool,
    pub aria_label: Option<SharedString>,
    pub format_value_text: Option<Format>,
    pub sound: bool,
    pub focus: Option<FocusHandle>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            value: None,
            default_value: 0.,
            on_change: None,
            min: 0.,
            max: 100.,
            step: 1.,
            disabled: false,
            aria_label: None,
            format_value_text: None,
            sound: false,
            focus: None,
        }
    }
}

/// The builder methods that all sliders have, for a type with `options` and `style` fields.
macro_rules! slider_options {
    ($name:ident) => {
        impl $name {
            /// The value, for controlled use: it then only moves when you pass another one.
            pub fn value(mut self, value: f64) -> Self {
                self.options.value = Some(value);
                self
            }

            /// The value it starts from when it keeps its own. 0 by default.
            pub fn default_value(mut self, value: f64) -> Self {
                self.options.default_value = value;
                self
            }

            /// Called with the snapped value on every step of a drag and on every key press.
            pub fn on_change(
                mut self,
                handler: impl Fn(f64, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.options.on_change = Some(std::rc::Rc::new(handler));
                self
            }

            /// The lowest value. 0 by default.
            pub fn min(mut self, min: f64) -> Self {
                self.options.min = min;
                self
            }

            /// The highest value, which can be reached even when the steps don't land on it. 100
            /// by default.
            pub fn max(mut self, max: f64) -> Self {
                self.options.max = max;
                self
            }

            /// The distance between the values it can take. 1 by default.
            pub fn step(mut self, step: f64) -> Self {
                self.options.step = step;
                self
            }

            /// Dims the slider and stops it from taking input.
            pub fn disabled(mut self, disabled: bool) -> Self {
                self.options.disabled = disabled;
                self
            }

            /// Names the slider for assistive technology.
            pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
                self.options.aria_label = Some(label.into());
                self
            }

            /// What assistive technology says instead of the bare number, such as "72.5 kg".
            pub fn format_value_text<S: Into<SharedString>>(
                mut self,
                format: impl Fn(f64) -> S + 'static,
            ) -> Self {
                self.options.format_value_text =
                    Some(std::rc::Rc::new(move |value| format(value).into()));
                self
            }

            /// Plays a tiny tick per step, higher towards the maximum.
            pub fn sound(mut self, sound: bool) -> Self {
                self.options.sound = sound;
                self
            }

            /// Uses your focus handle, to focus the slider from code.
            pub fn track_focus(mut self, focus: &gpui::FocusHandle) -> Self {
                self.options.focus = Some(focus.clone());
                self
            }
        }

        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.style
            }
        }
    };
}
pub(super) use slider_options;

/// Rounds off what binary fractions add: JavaScript's `Number(value.toFixed(6))`.
pub(super) fn clean(value: f64) -> f64 {
    // Beyond this the sixth decimal is already below the number's own precision.
    if value.abs() < 1e9 {
        // Adding zero turns -0, which would be written with its sign, into 0.
        (value * 1e6).round() / 1e6 + 0.
    } else {
        value
    }
}

/// How many whole steps fit between `min` and `max`.
pub(super) fn whole_steps(min: f64, max: f64, step: f64) -> f64 {
    clean((max - min) / step).floor()
}

/// The nearest value the slider can take. The maximum counts as one when the step doesn't divide
/// the range, so a pointer near the end doesn't jump back to the last whole step.
pub(super) fn snap(next: f64, min: f64, max: f64, step: f64) -> f64 {
    let in_range = max > min;
    if !in_range {
        return min;
    }
    let last = clean(min + whole_steps(min, max, step) * step);
    let on_grid = ((next - min) / step + 0.5).floor() * step + min;
    let on_grid = on_grid.max(min).min(last);
    let to_max = last < max && (next - max).abs() <= (next - on_grid).abs();
    clean(if to_max { max } else { on_grid })
}

struct State {
    value: f64,
    dragging: bool,
    focused: bool,
    ring: bool,
    /// The value the last tick answered, and when.
    tick: (f64, f64),
}

/// The state of a slider and its settings, made safe to calculate with.
pub(super) struct Slider {
    pub current: f64,
    /// From 0 to 100.
    pub percent: f32,
    pub dragging: bool,
    pub focused: bool,
    /// Focused with the keyboard, or used with it since.
    pub ring: bool,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub disabled: bool,
    pub focus: FocusHandle,
    pub commit: Commit,
    aria_label: Option<SharedString>,
    value_text: Option<SharedString>,
    state: Entity<State>,
}

pub(super) fn slider(options: Options, window: &mut Window, cx: &mut App) -> Slider {
    let min = options.min;
    let max = if options.max > min { options.max } else { min };
    let step = if options.step > 0. { options.step } else { 1. };
    let disabled = options.disabled;
    let state = window.use_keyed_state("slider", cx, |_, _| State {
        value: options.default_value,
        dragging: false,
        focused: false,
        ring: false,
        tick: (0., f64::NEG_INFINITY),
    });
    let focus = options.focus.unwrap_or_else(|| {
        let own = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
        own.read(cx).clone()
    });
    let focused = focus.is_focused(window) && !disabled;
    let by_keyboard = window.last_input_was_keyboard();
    let (current, dragging, ring) = state.update(cx, |state, _| {
        let current = options.value.unwrap_or(state.value).max(min).min(max);
        state.dragging &= !disabled;
        if !state.dragging {
            state.tick.0 = current;
        }
        if state.focused != focused {
            state.focused = focused;
            state.ring = focused && by_keyboard;
        }
        (current, state.dragging, state.ring)
    });
    let percent = if max > min {
        ((current - min) / (max - min) * 100.) as f32
    } else {
        0.
    };

    let (own, on_change) = (state.clone(), options.on_change);
    let (controlled, sound) = (options.value.is_some(), options.sound);
    let commit: Commit = Rc::new(move |next, window, cx| {
        let value = snap(next, min, max, step);
        let now = motion::now(cx);
        let ticks = own.update(cx, |state, cx| {
            if !controlled && state.value != value {
                state.value = value;
                cx.notify();
            }
            let ticks = value != state.tick.0 && now - state.tick.1 >= TICK_GAP;
            if ticks {
                state.tick = (value, now);
            }
            ticks
        });
        if ticks && sound {
            let along = if max > min {
                (value - min) / (max - min)
            } else {
                0.
            };
            crate::sounds::TICK.play_with(1., 0.85 + 0.35 * along as f32, cx);
        }
        if let Some(on_change) = &on_change {
            on_change(value, window, cx);
        }
    });
    Slider {
        current,
        percent,
        dragging,
        focused,
        ring,
        min,
        max,
        step,
        disabled,
        focus,
        commit,
        aria_label: options.aria_label,
        value_text: options.format_value_text.map(|format| format(current)),
        state,
    }
}

impl Slider {
    /// Marks the start and end of a drag, and hides the ring that a key press brought.
    pub fn follow_press(&self) -> impl Fn(DragPhase, &mut App) + 'static {
        let state = self.state.clone();
        move |phase, cx| {
            state.update(cx, |state, cx| match phase {
                DragPhase::Start => {
                    state.dragging = true;
                    state.ring = false;
                    cx.notify();
                }
                DragPhase::Move => {}
                DragPhase::End => {
                    state.dragging = false;
                    cx.notify();
                }
            })
        }
    }

    /// Makes `surface` the slider: pressing or dragging anywhere on it moves the value there.
    /// `track` says where the ends are, and `scale` how much larger it is drawn.
    pub fn track(
        &self,
        surface: Stateful<Div>,
        track: BoundsTracker,
        scale: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let (press, commit, state) = (self.follow_press(), self.commit.clone(), self.state.clone());
        let (min, max) = (self.min, self.max);
        let surface = self.controls(surface, |_| None);
        self.drag(
            surface,
            self.dragging,
            window,
            cx,
            move |event, window, cx| {
                press(event.phase, cx);
                if !state.read(cx).dragging {
                    return;
                }
                let Some(bounds) = track.get(cx).filter(|bounds| bounds.size.width > px(0.)) else {
                    return;
                };
                let from_middle = (event.position.x - bounds.center().x) / bounds.size.width;
                let along = 0.5 + from_middle / scale;
                commit(
                    min + f64::from(along.clamp(0., 1.)) * (max - min),
                    window,
                    cx,
                );
            },
        )
    }

    /// Calls `on_drag` for what the pointer does, with the cursor of something that is `held`.
    pub fn drag(
        &self,
        surface: Stateful<Div>,
        held: bool,
        window: &mut Window,
        cx: &mut App,
        on_drag: impl Fn(&DragEvent, &mut Window, &mut App) + 'static,
    ) -> Stateful<Div> {
        if self.disabled {
            return surface;
        }
        draggable("drag", surface, window, cx, on_drag)
            .cursor(CursorStyle::OpenHand)
            .when(held, |this| {
                // The pointer can leave the slider while it drags.
                this.child(crate::vector::drawing(|_, window, _| {
                    window.set_window_cursor_style(CursorStyle::ClosedHand)
                }))
            })
    }

    /// The focus, keys, role and values of a slider. `keys` can give a key's value another
    /// meaning than the usual one.
    pub fn controls(
        &self,
        surface: Stateful<Div>,
        keys: impl Fn(&str) -> Option<f64> + 'static,
    ) -> Stateful<Div> {
        let surface = surface
            .role(Role::Slider)
            .aria_orientation(gpui::Orientation::Horizontal)
            .aria_numeric_value(self.current)
            .aria_min_numeric_value(self.min)
            .aria_max_numeric_value(self.max)
            .aria_numeric_value_step(self.step)
            .when_some(self.aria_label.clone(), |this, label| {
                this.aria_label(label)
            })
            .when_some(self.value_text.clone(), |this, text| this.aria_value(text))
            .aria_disabled(self.disabled)
            .track_focus(&self.focus.clone().tab_stop(!self.disabled));
        if self.disabled {
            return surface;
        }
        let (current, min, max, step) = (self.current, self.min, self.max, self.step);
        let value_of = Rc::new(move |key: &str| {
            keys(key).or(match key {
                "right" | "up" => Some(current + step),
                "left" | "down" => Some(current - step),
                "pageup" => Some(current + step * 10.),
                "pagedown" => Some(current - step * 10.),
                "home" => Some(min),
                "end" => Some(max),
                _ => None,
            })
        });
        let act = |key: &'static str| {
            let (commit, value_of) = (self.commit.clone(), value_of.clone());
            move |_: Option<&accesskit::ActionData>, window: &mut Window, cx: &mut App| {
                if let Some(next) = value_of(key) {
                    commit(next, window, cx);
                }
            }
        };
        let (increment, decrement) = (act("up"), act("down"));
        let (set, commit) = (self.commit.clone(), self.commit.clone());
        let state = self.state.clone();
        surface
            .on_key_down(move |event, window, cx| {
                let modifiers = event.keystroke.modifiers;
                if !(modifiers.alt || modifiers.control || modifiers.platform) {
                    state.update(cx, |state, cx| {
                        if !state.ring {
                            state.ring = true;
                            cx.notify();
                        }
                    });
                }
                if let Some(next) = value_of(&event.keystroke.key) {
                    cx.stop_propagation();
                    commit(next, window, cx);
                }
            })
            .on_a11y_action(AccessibleAction::Increment, increment)
            .on_a11y_action(AccessibleAction::Decrement, decrement)
            .on_a11y_action(AccessibleAction::SetValue, move |data, window, cx| {
                if let Some(accesskit::ActionData::NumericValue(value)) = data {
                    set(*value, window, cx);
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_snap_to_the_steps_and_both_ends() {
        assert_eq!(snap(52.4, 0., 100., 5.), 50.);
        assert_eq!(snap(-9., 0., 100., 5.), 0.);
        assert_eq!(snap(0.29999, 0., 1., 0.1), 0.3);
        // 0 to 10 by 4: 8 is the last whole step, and 10 can still be reached.
        assert_eq!(snap(8.9, 0., 10., 4.), 8.);
        assert_eq!(snap(9.1, 0., 10., 4.), 10.);
        assert_eq!(snap(50., 0., 10., 4.), 10.);
        assert_eq!(snap(7., 5., 5., 1.), 5.);
    }

    #[test]
    fn steps_are_counted_despite_binary_fractions() {
        assert_eq!(whole_steps(0., 0.3, 0.1), 3.);
        assert_eq!(whole_steps(0., 10., 4.), 2.);
    }
}

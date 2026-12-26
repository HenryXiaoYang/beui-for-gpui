//! The keyboard of a native `<input type="range">`, which beUI lays over its plots.

use crate::prelude::*;
use gpui::{AccessibleAction, Div, FocusHandle, Role, Stateful, accesskit};
use std::rc::Rc;

/// An invisible slider over `count` items, for the keyboard and assistive technology.
pub(crate) struct RangeInput {
    pub label: SharedString,
    pub value: usize,
    pub count: usize,
    pub text: SharedString,
    pub focus: FocusHandle,
    pub disabled: bool,
}

impl RangeInput {
    /// Gives `element` the role, focus and keys of the slider. `on_change` hears only of values
    /// that differ from the current one, like a browser's `change`.
    pub fn attach(
        self,
        element: Stateful<Div>,
        on_change: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Stateful<Div> {
        let (value, max) = (self.value, self.count.saturating_sub(1));
        let element = element
            .role(Role::Slider)
            .aria_label(self.label)
            .aria_value(self.text)
            .aria_numeric_value(value as f64)
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(max as f64)
            .aria_numeric_value_step(1.);
        if self.disabled {
            return element;
        }
        let change = Rc::new(
            move |next: Option<usize>, window: &mut Window, cx: &mut App| {
                if let Some(next) = next.filter(|next| *next != value) {
                    on_change(next, window, cx);
                }
            },
        );
        let act = |key: &'static str| {
            let change = change.clone();
            move |_: Option<&accesskit::ActionData>, window: &mut Window, cx: &mut App| {
                change(range_key(key, value, max), window, cx)
            }
        };
        let (increment, decrement, set) = (act("up"), act("down"), change.clone());
        element
            .track_focus(&self.focus.tab_stop(true))
            .on_key_down(move |event, window, cx| {
                let modifiers = event.keystroke.modifiers;
                if modifiers.alt || modifiers.control || modifiers.platform {
                    return;
                }
                if let Some(next) = range_key(&event.keystroke.key, value, max) {
                    cx.stop_propagation();
                    change(Some(next), window, cx);
                }
            })
            .on_a11y_action(AccessibleAction::Increment, increment)
            .on_a11y_action(AccessibleAction::Decrement, decrement)
            .on_a11y_action(AccessibleAction::SetValue, move |data, window, cx| {
                if let Some(accesskit::ActionData::NumericValue(value)) = data {
                    // The cast stops at the ends.
                    set(Some((value.round() as usize).min(max)), window, cx);
                }
            })
    }
}

/// Where `key` takes a range from 0 to `max` in steps of one, as Chromium does it. `None` for keys
/// that a range leaves alone.
pub(crate) fn range_key(key: &str, value: usize, max: usize) -> Option<usize> {
    let page = (max as f32 / 10.).max(1.);
    Some(match key {
        "right" | "up" => (value + 1).min(max),
        "left" | "down" => value.saturating_sub(1),
        "pageup" => ((value as f32 + page).round() as usize).min(max),
        "pagedown" => (value as f32 - page).round().max(0.) as usize,
        "home" => 0,
        "end" => max,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_move_like_a_native_range() {
        assert_eq!(range_key("right", 49, 49), Some(49));
        assert_eq!(range_key("left", 0, 49), Some(0));
        assert_eq!(range_key("pageup", 10, 49), Some(15));
        assert_eq!(range_key("pagedown", 2, 49), Some(0));
        assert_eq!(range_key("home", 7, 49), Some(0));
        assert_eq!(range_key("end", 7, 49), Some(49));
        assert_eq!(range_key("a", 7, 49), None);
    }
}

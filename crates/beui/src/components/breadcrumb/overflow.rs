//! The button that stands for the steps left out, and the panel with them.

use super::{BreadcrumbItem, FADE, HIDDEN, OnClick};
use crate::{
    Transform,
    interaction::focus_visible,
    overlay::{Align, Side},
    popover::MorphPopover,
    prelude::*,
};
use gpui::{
    Bounds, CursorStyle, Entity, FocusHandle, HoverListenerMode, KeyDownEvent, Pixels, Role, Size,
    Task,
};
use std::{rc::Rc, time::Duration};

/// Long enough to get across the gap between the button and the panel.
const CLOSE_DELAY: Duration = Duration::from_millis(160);
const WIDTH: Pixels = px(224.);
/// The least room below the button that the panel is content with.
const ROOM: Pixels = px(280.);
/// The panel's padding and border.
const INSET: Pixels = px(18.);

struct Hidden {
    open: bool,
    /// The panel takes the focus as it opens.
    by_key: bool,
    closing: Option<Task<()>>,
    /// Whether the pointer is over the button, and over the panel.
    over: [bool; 2],
    button: FocusHandle,
    panel: FocusHandle,
    /// What had the focus in the last frame.
    focused: Option<FocusHandle>,
}

/// Where the panel opens and how wide it is, from the button's place in the window.
fn placement(button: Bounds<Pixels>, view: Size<Pixels>) -> (Align, Side, Pixels) {
    let edge = px(8.);
    let (right, left) = (view.width - button.left() - edge, button.right() - edge);
    let align = if right < WIDTH && left > right {
        Align::End
    } else {
        Align::Start
    };
    let below = view.height - button.bottom();
    let side = if below < ROOM && button.top() > below {
        Side::Top
    } else {
        Side::Bottom
    };
    let room = if align == Align::Start { right } else { left };
    (align, side, room.min(WIDTH).max(px(32.)))
}

fn set_open(state: &Entity<Hidden>, open: bool, cx: &mut App) {
    state.update(cx, |state, cx| {
        state.closing = None;
        // A panel that is gone doesn't say that the pointer left it.
        state.over[PANEL] &= open;
        if state.open != open {
            state.open = open;
            cx.notify();
        }
    });
}

const BUTTON: usize = 0;
const PANEL: usize = 1;

/// The pointer came to the button or the panel, or left it. Going from one to the other, it may be
/// said to come before it is said to leave.
fn hover(state: &Entity<Hidden>, part: usize, over: bool, window: &mut Window, cx: &mut App) {
    let anywhere = state.update(cx, |state, _| {
        state.over[part] = over;
        state.over.contains(&true)
    });
    if !over && anywhere {
        return;
    }
    if over {
        state.update(cx, |state, _| state.by_key &= state.open);
        return set_open(state, true, cx);
    }
    let this = state.downgrade();
    let task = window.spawn(cx, async move |cx| {
        cx.background_executor().timer(CLOSE_DELAY).await;
        cx.update(|window, cx| {
            let Some(state) = this.upgrade() else { return };
            let Hidden { button, panel, .. } = state.read(cx);
            // Someone is using it with the keyboard.
            if !button.is_focused(window) && !panel.contains_focused(window, cx) {
                set_open(&state, false, cx);
            }
        })
        .ok();
    });
    state.update(cx, |state, _| state.closing = Some(task));
}

/// Closes when the focus goes elsewhere.
fn follow_focus(state: &Entity<Hidden>, window: &mut Window, cx: &mut App) {
    let now = window.focused(cx);
    let Hidden { button, panel, .. } = state.read(cx);
    let inside = button.is_focused(window) || panel.contains_focused(window, cx);
    let moved = state.update(cx, |state, _| {
        let moved = state.focused != now;
        state.focused = now.clone();
        moved && state.open
    });
    if moved && now.is_some() && !inside {
        let state = state.clone();
        window.defer(cx, move |_, cx| set_open(&state, false, cx));
    }
}

pub(super) fn button(
    items: Rc<[BreadcrumbItem]>,
    label: SharedString,
    present: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let state = window.use_keyed_state("hidden", cx, |_, cx| Hidden {
        open: false,
        by_key: false,
        closing: None,
        over: [false; 2],
        button: cx.focus_handle(),
        panel: cx.focus_handle(),
        focused: None,
    });
    follow_focus(&state, window, cx);
    let open = state.read(cx).open && present;
    let bounds = bounds_tracker("bounds", window, cx);
    let (align, side, width) = match bounds.get(cx) {
        Some(bounds) => placement(bounds, window.viewport_size()),
        None => (Align::Start, Side::Bottom, WIDTH),
    };
    // Shared with the first link in the panel.
    let first = window
        .use_keyed_state("first", cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    let (toggle, focus) = (state.clone(), state.clone());
    let (over_button, over_panel) = (state.clone(), state.clone());
    let to_first = first.clone();
    let popover = MorphPopover::new("popover")
        .align(align)
        .side(side)
        .side_offset(px(6.))
        .aria_label(label.clone())
        .p_2()
        .open(open)
        .on_open_change(move |open, _, cx| set_open(&toggle, open, cx))
        .on_open_auto_focus(move |window, cx| {
            if focus.update(cx, |state, _| std::mem::take(&mut state.by_key)) {
                to_first.focus(window, cx);
            }
        })
        .trigger(move |popover, window, cx| {
            state.update(cx, |state, _| state.button = popover.focus_handle.clone());
            trigger(state, label, &popover.focus_handle, window, cx)
                .aria_expanded(popover.open)
                .child(bounds.probe())
        })
        .content(move |popover, window, cx| {
            let open = popover.open;
            paths(items, first, width, open, over_panel, window, cx)
        });
    div()
        .id("hover")
        .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
        .on_hover(move |over, window, cx| hover(&over_button, BUTTON, *over, window, cx))
        .child(popover)
        .into_any_element()
}

fn trigger(
    state: Entity<Hidden>,
    label: SharedString,
    focus: &FocusHandle,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Stateful<gpui::Div> {
    let theme = *cx.theme();
    let pointer = pointer("pointer", window, cx);
    let (background, color) = if pointer.hovered {
        (alpha(theme.muted, 0.6), theme.foreground)
    } else {
        (gpui::transparent_black(), theme.muted_foreground)
    };
    let background = animated("background", background, Transition::CSS, window, cx);
    let color = animated("color", color, Transition::CSS, window, cx);
    let ringed = focus_visible("ring", focus, window, cx);
    let button = div()
        .id("button")
        .relative()
        .flex()
        .size_8()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(background)
        .text_color(color)
        .cursor(CursorStyle::PointingHand)
        .role(Role::Button)
        .aria_label(label)
        .track_focus(&focus.clone().tab_index(0).tab_stop(true))
        .on_key_down(move |event: &KeyDownEvent, _, cx| {
            let opens = match event.keystroke.key.as_str() {
                "down" => true,
                "enter" | "space" => false,
                _ => return,
            };
            // The popover opens by itself with Enter and Space.
            state.update(cx, |state, _| state.by_key = !state.open);
            if opens {
                cx.stop_propagation();
                set_open(&state, true, cx);
            }
        })
        .when(ringed, |this| {
            this.child(box_shadow(px(16.), [ring(2., theme.ring)]))
        })
        .child(lucide::ELLIPSIS.size_4());
    pointer.track(button)
}

/// The steps left out, one below the other.
fn paths(
    items: Rc<[BreadcrumbItem]>,
    first: FocusHandle,
    width: Pixels,
    open: bool,
    state: Entity<Hidden>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let target = if open { 1. } else { 0. };
    let t = animated_from("appear", 0., target, FADE, window, cx);
    let y = if motion::reduced_motion(cx) {
        0.
    } else {
        HIDDEN * (1. - t)
    };
    let close: OnClick = {
        let state = state.clone();
        Rc::new(move |_, cx| set_open(&state, false, cx))
    };
    let steps: Vec<_> = items
        .iter()
        .enumerate()
        .map(|(nth, item)| {
            window.with_id(item.key.clone(), |window| {
                let mut item = item.clone();
                if nth == 0 {
                    item.focus.get_or_insert(first.clone());
                }
                div()
                    .id(item.key.clone())
                    .role(Role::ListItem)
                    .w_full()
                    .flex_none()
                    .child(item.element(open, true, Some(close.clone()), window, cx))
            })
        })
        .collect();
    let steps = div().flex().flex_col().gap_0p5().children(steps);
    let steps = effect(steps)
        .transform(Transform::new().translate(0., y))
        .opacity(t);
    div()
        .id("paths")
        .role(Role::List)
        .w(width - INSET)
        .max_h_64()
        .overflow_y_scroll()
        .track_focus(&state.read(cx).panel.clone())
        .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
        .on_hover(move |over, window, cx| hover(&state, PANEL, *over, window, cx))
        .child(steps)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_opens_to_the_roomier_side() {
        let at = |x: f32, y: f32| {
            let button = Bounds::new(point(px(x), px(y)), size(px(32.), px(32.)));
            placement(button, size(px(400.), px(600.)))
        };
        assert_eq!(at(20., 20.), (Align::Start, Side::Bottom, px(224.)));
        assert_eq!(at(180., 20.), (Align::Start, Side::Bottom, px(212.)));
        assert_eq!(at(300., 500.), (Align::End, Side::Top, px(224.)));
        assert_eq!(at(20., 300.), (Align::Start, Side::Top, px(224.)));
    }
}

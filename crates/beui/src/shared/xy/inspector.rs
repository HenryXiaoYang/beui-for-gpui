//! beUI's `inspector.tsx`: what the pointer and the keyboard do on a plot.

use super::{Axis, RangeInput};
use crate::{
    interaction::{DragPhase, draggable, focus_visible},
    prelude::*,
};
use gpui::{
    Bounds, Context, CursorStyle, Entity, FocusHandle, HoverListenerMode, Point, Subscription,
};
use std::rc::Rc;

/// What the pointer picks.
#[derive(Clone)]
pub(crate) enum Snap {
    /// The nearest of samples that go from edge to edge, as on a line.
    Point,
    /// The slot it is in, as among bars.
    Band,
    /// What this says is at a fraction of the plot. For the keyboard the first one is at the
    /// bottom then, as on a native slider.
    At(Rc<dyn Fn(f32) -> usize>),
}

/// One stop for Tab over a whole plot, which reads out the category that is inspected.
pub(crate) struct Inspector {
    pub count: usize,
    pub active: Option<usize>,
    pub label: SharedString,
    /// What the inspected category says, or the last one when there is none.
    pub value_text: SharedString,
    /// What the keyboard starts from while nothing is inspected.
    pub rest: usize,
    pub snap: Snap,
    /// Which way the categories go: [`Axis::Y`] is from top to bottom.
    pub axis: Axis,
    /// Whether the tooltip stays after a click, once the pointer has left.
    pub click_holds: bool,
    /// How far from the plot its focus ring is.
    pub ring_offset: f32,
}

/// The last category, for [`Inspector::rest`].
pub(crate) const LAST: usize = usize::MAX;

type Inspect = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type SetOpen = Rc<dyn Fn(bool, &mut App)>;

/// What an inspector asks for.
#[derive(Clone)]
pub(crate) struct Reactions {
    pub inspect: Inspect,
    pub set_open: SetOpen,
}

struct State {
    focus: FocusHandle,
    /// The pointer pressed since a key was: it must not hold the tooltip open once it has left.
    /// Focus that came from the keyboard does, until blur or Escape.
    pressed: bool,
    dragging: bool,
    /// What the pointer picked last. The tooltip only opens when that changes, so that it stays
    /// closed after Escape.
    last: Option<usize>,
    index: usize,
    reactions: Reactions,
    _subscriptions: [Subscription; 2],
}

impl State {
    fn new(reactions: Reactions, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        // GPUI tells of focus while it is still drawing, when a change wouldn't be drawn.
        let subscriptions = [
            cx.on_focus(&focus, window, |_, window, cx| {
                cx.defer_in(window, |this, window, cx| {
                    if !this.pressed {
                        this.reactions.clone().step(this.index, window, cx);
                    }
                });
            }),
            cx.on_blur(&focus, window, |_, window, cx| {
                cx.defer_in(window, |this, _, cx| {
                    this.pressed = false;
                    (this.reactions.clone().set_open)(false, cx);
                });
            }),
        ];
        Self {
            focus,
            pressed: false,
            dragging: false,
            last: None,
            index: 0,
            reactions,
            _subscriptions: subscriptions,
        }
    }
}

impl Reactions {
    fn step(&self, index: usize, window: &mut Window, cx: &mut App) {
        (self.inspect)(index, window, cx);
        (self.set_open)(true, cx);
    }
}

/// Which of `count` categories is at `along`, a fraction of the plot.
fn pick(along: f32, count: usize, snap: &Snap) -> usize {
    let last = count.saturating_sub(1);
    let along = along.clamp(0., 1.);
    match snap {
        Snap::Point => (along * last as f32).round() as usize,
        Snap::Band => ((along * count as f32) as usize).min(last),
        Snap::At(pick) => pick(along).min(last),
    }
}

impl Inspector {
    /// Covers the plot, whose `bounds` it goes by.
    pub fn over(
        self,
        bounds: Bounds<Pixels>,
        reactions: Reactions,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let Self {
            count,
            active,
            snap,
            axis,
            click_holds,
            ..
        } = self;
        let vertical = axis == Axis::Y;
        let downwards = vertical && !matches!(snap, Snap::At(_));
        if count == 0 {
            return gpui::Empty.into_any_element();
        }
        let index = active.unwrap_or(self.rest).min(count - 1);
        let state = window.use_keyed_state("inspector-state", cx, {
            let reactions = reactions.clone();
            |window, cx| State::new(reactions, window, cx)
        });
        let focus = state.update(cx, |state, _| {
            state.index = index;
            state.reactions = reactions.clone();
            state.focus.clone()
        });
        let ringed = focus_visible("inspector-ring", &focus, window, cx);
        let ring = cx.theme().ring;
        let inspect = {
            let (state, reactions) = (state.clone(), reactions.clone());
            move |at: Point<Pixels>, window: &mut Window, cx: &mut App| {
                let offset = at - bounds.origin;
                let (offset, length) = if vertical {
                    (offset.y, bounds.size.height)
                } else {
                    (offset.x, bounds.size.width)
                };
                if length <= px(0.) {
                    return;
                }
                let next = pick(offset / length, count, &snap);
                (reactions.inspect)(next, window, cx);
                let changed = state.update(cx, |state, _| state.last.replace(next) != Some(next));
                if changed {
                    (reactions.set_open)(true, cx);
                }
            }
        };
        let leave = {
            let (state, reactions) = (state.clone(), reactions.clone());
            move |window: &mut Window, cx: &mut App| {
                let held = state.update(cx, |state, _| {
                    state.last = None;
                    state.focus.is_focused(window) && !state.pressed
                });
                if !held {
                    (reactions.set_open)(false, cx);
                }
            }
        };
        let range = RangeInput {
            label: self.label,
            value: index,
            count,
            text: self.value_text,
            focus,
            disabled: false,
        };
        let (moving, leaving, keys) = (inspect.clone(), leave.clone(), reactions.clone());
        let (moved, hovered, keyed) = (state.clone(), state.clone(), state.clone());
        let element = div()
            .id("inspector")
            .cover()
            .cursor(CursorStyle::Crosshair)
            .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
            .on_mouse_move(move |event, window, cx| {
                if !moved.read(cx).dragging {
                    moving(event.position, window, cx);
                }
            })
            .on_hover(move |over, window, cx| {
                // A press has the pointer to itself until it is released.
                if !over && !hovered.read(cx).dragging {
                    leaving(window, cx);
                }
            })
            .on_key_down(move |event, window, cx| {
                let modifiers = event.keystroke.modifiers;
                if modifiers.alt || modifiers.control || modifiers.platform {
                    return;
                }
                keyed.update(cx, |state, _| state.pressed = false);
                match event.keystroke.key.as_str() {
                    "escape" => (keys.set_open)(false, cx),
                    // Categories read from top to bottom, so Down moves down the list.
                    "up" if downwards => {
                        cx.stop_propagation();
                        keys.step(index.saturating_sub(1), window, cx);
                    }
                    "down" if downwards => {
                        cx.stop_propagation();
                        keys.step((index + 1).min(count - 1), window, cx);
                    }
                    key if super::range_key(key, index, count - 1).is_some() => {
                        (keys.set_open)(true, cx)
                    }
                    _ => {}
                }
            });
        let element = range.attach(element, move |next, window, cx| {
            reactions.step(next, window, cx)
        });
        let element = draggable("press", element, window, cx, move |event, window, cx| {
            let ended = event.phase == DragPhase::End;
            state.update(cx, |state, _| {
                state.dragging = !ended;
                if ended && click_holds {
                    state.pressed = false;
                }
                if event.phase == DragPhase::Start {
                    state.pressed = true;
                    state.last = None;
                }
            });
            if !ended {
                inspect(event.position, window, cx);
            } else if !bounds.contains(&event.position) {
                leave(window, cx);
            }
        });
        let offset = self.ring_offset;
        div()
            .cover()
            .when(ringed, |this| {
                // Four pixels are the plot's own corners.
                let outline = div().absolute().inset(px(-offset - 2.));
                this.child(
                    outline
                        .rounded(px(offset + 6.))
                        .border_2()
                        .border_color(ring),
                )
            })
            .child(element)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_what_is_drawn_there() {
        let at = |along| (pick(along, 5, &Snap::Point), pick(along, 5, &Snap::Band));
        assert_eq!(at(0.), (0, 0));
        assert_eq!(at(0.12), (0, 0));
        assert_eq!(at(0.13), (1, 0));
        assert_eq!(at(0.41), (2, 2));
        assert_eq!(at(1.), (4, 4));
        assert_eq!(at(-3.), (0, 0));
        assert_eq!(pick(0.7, 1, &Snap::Point), 0);
        assert_eq!(pick(f32::NAN, 5, &Snap::Band), 0);
    }
}

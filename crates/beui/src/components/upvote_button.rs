//! Upvote button.

use crate::{
    Transform,
    interaction::focus_visible,
    number::{DigitSwap, DigitSwapDirection},
    prelude::*,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{CursorStyle, FocusHandle};

type OnVotedChange = Box<dyn Fn(bool, &mut Window, &mut App)>;

/// How the arrow and the count of an [`UpvoteButton`] are placed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UpvoteButtonOrientation {
    /// The arrow above the count.
    #[default]
    Vertical,
    /// Side by side.
    Horizontal,
}

/// A vote that rises through the button: colour fills it from the bottom, the arrow shoots out the
/// top, a +1 floats away and the count rolls up. Taking the vote back runs it all downward.
///
/// It keeps its own state unless [`voted`](Self::voted) is given.
///
/// ```
/// # use beui::{prelude::*, upvote_button::UpvoteButton};
/// UpvoteButton::new("upvote", 482)
///     .on_voted_change(|voted, _, _| println!("voted: {voted}"));
/// ```
#[derive(IntoElement)]
pub struct UpvoteButton {
    id: ElementId,
    count: u64,
    voted: Option<bool>,
    default_voted: bool,
    orientation: UpvoteButtonOrientation,
    sound: bool,
    disabled: bool,
    aria_label: SharedString,
    focus: Option<FocusHandle>,
    on_voted_change: Option<OnVotedChange>,
    style: StyleRefinement,
}

impl UpvoteButton {
    /// `count` is the votes from everyone else. The viewer's own is added to it.
    pub fn new(id: impl Into<ElementId>, count: u64) -> Self {
        Self {
            id: id.into(),
            count,
            voted: None,
            default_voted: false,
            orientation: UpvoteButtonOrientation::default(),
            sound: false,
            disabled: false,
            aria_label: "Upvote".into(),
            focus: None,
            on_voted_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Whether the viewer has voted, when the caller keeps that.
    pub fn voted(mut self, voted: bool) -> Self {
        self.voted = Some(voted);
        self
    }

    /// Whether the viewer starts voted, when it keeps its own state.
    pub fn default_voted(mut self, voted: bool) -> Self {
        self.default_voted = voted;
        self
    }

    /// Called with the new state when the viewer votes or takes it back.
    pub fn on_voted_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_voted_change = Some(Box::new(handler));
        self
    }

    /// How the arrow and the count are placed, [`UpvoteButtonOrientation::Vertical`] by default.
    pub fn orientation(mut self, orientation: UpvoteButtonOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Plays a rising snap on a vote and a falling one when it is taken back.
    pub fn sound(mut self, sound: bool) -> Self {
        self.sound = sound;
        self
    }

    /// Fades the button, and takes no votes and no focus from Tab.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Its name for assistive technology, "Upvote" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = label.into();
        self
    }

    /// Uses your focus handle, to focus the button from code.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }
}

impl Styled for UpvoteButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

const EXIT: Transition = Transition::tween(0.16, Ease::OUT);
const RISE: Transition = Transition::tween(0.34, Ease::OUT);
const DRAIN: Transition = Transition::tween(0.24, Ease::OUT);
const FLOAT_SECONDS: f32 = 0.6;
const FLOAT: Transition = Transition::tween(FLOAT_SECONDS, Ease::OUT);

#[derive(Clone, Copy, Default)]
struct State {
    /// Its own state, when the caller doesn't keep it.
    own: bool,
    /// How often it was pressed, which swaps the arrow.
    toggles: usize,
    /// How often a press voted, which sends up a +1.
    votes: usize,
}

impl RenderOnce for UpvoteButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let state = window.use_keyed_state("state", cx, |_, _| State {
                own: self.default_voted,
                ..State::default()
            });
            let State {
                own,
                toggles,
                votes,
            } = *state.read(cx);
            let voted = self.voted.unwrap_or(own);
            let focus = self.focus.unwrap_or_else(|| {
                window
                    .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
                    .read(cx)
                    .clone()
            });
            let pointer = pointer("pointer", window, cx);
            let (color, border) = if voted {
                (theme.primary_foreground, theme.primary)
            } else {
                (theme.foreground, theme.border)
            };
            let background = if pointer.hovered && !voted && !self.disabled {
                alpha(theme.muted, 0.6)
            } else {
                gpui::transparent_black()
            };
            let fade = Transition::css(0.2, Ease::TAILWIND);
            let color = animated("color", color, fade, window, cx);
            let border = animated("border", border, fade, window, cx);
            let background = animated("background", background, fade, window, cx);
            let pressed = pointer.pressed && !self.disabled && !reduce;
            let scale = if pressed { 0.94 } else { 1. };
            let scale = animated("scale", scale, motion::SPRING_PRESS, window, cx);
            let flow = match voted {
                _ if reduce => Transition::NONE,
                true => RISE,
                false => DRAIN,
            };
            let level = if voted { 1. } else { 0. };
            let level = animated("level", level, flow, window, cx);
            let plus = plus_one(voted && !reduce, votes, theme.primary, window, cx);
            let arrow = arrow(voted, toggles, reduce, window, cx);
            let ringed = focus_visible("ringed", &focus, window, cx) && !self.disabled;

            let vertical = self.orientation == UpvoteButtonOrientation::Vertical;
            let radius = px(if vertical { 16. } else { 18. });
            let mut button = div()
                .id(id)
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .border_1()
                .border_color(border)
                .rounded(radius)
                .type_sm()
                .medium()
                .text_color(color)
                .bg(background)
                .map(|this| {
                    if vertical {
                        this.min_w_12().flex_col().gap_0p5().px_2p5().py_2()
                    } else {
                        this.h_9().gap_1p5().pr_3p5().pl_2p5()
                    }
                })
                .role(gpui::Role::Button)
                .aria_label(self.aria_label)
                .aria_toggled(voted.into())
                .when(self.disabled, |this| this.aria(|node| node.set_disabled()))
                .when(ringed, |this| {
                    let rings = [ring(2., theme.background), ring(4., alpha(theme.ring, 0.5))];
                    this.child(box_shadow(radius, rings).border(1.))
                })
                .children(fill(level, radius - px(1.), theme.primary))
                .child(arrow)
                .child(
                    DigitSwap::new("count", (self.count + u64::from(voted)).to_string()).direction(
                        if voted {
                            DigitSwapDirection::Up
                        } else {
                            DigitSwapDirection::Down
                        },
                    ),
                )
                .track_focus(&focus.tab_stop(!self.disabled));
            button = pointer.track(button);
            if !self.disabled {
                let (sound, controlled) = (self.sound, self.voted.is_some());
                let on_voted_change = self.on_voted_change;
                button = button
                    .cursor(CursorStyle::PointingHand)
                    .on_click(move |_, window, cx| {
                        // A press can come before the last one has been drawn.
                        let next = !(if controlled {
                            voted
                        } else {
                            state.read(cx).own
                        });
                        if sound {
                            let sound = if next {
                                crate::sounds::TOGGLE_ON
                            } else {
                                crate::sounds::TOGGLE_OFF
                            };
                            sound.play(cx);
                        }
                        state.update(cx, |state, cx| {
                            if !controlled {
                                state.own = next;
                            }
                            state.toggles += 1;
                            state.votes += usize::from(next);
                            cx.notify();
                        });
                        if let Some(on_voted_change) = &on_voted_change {
                            on_voted_change(next, window, cx);
                        }
                    });
            }
            button.style().refine(&self.style);
            let button = effect(button)
                .transform(Transform::new().scale(scale))
                .opacity(if self.disabled { 0.5 } else { 1. });
            div()
                .relative()
                .flex()
                .flex_none()
                .children(plus)
                .child(button)
        })
    }
}

/// The colour in the button, up to `level` of its height.
fn fill(level: f32, radius: Pixels, color: Hsla) -> Option<impl IntoElement> {
    let pill = effect(div().cover().rounded(radius).bg(color));
    (level > 0.).then(|| {
        if level >= 1. {
            return pill;
        }
        // By hand, because a box would stop at whole device pixels.
        pill.mask(
            drawing(move |bounds, window, _| {
                let (width, height) = (bounds.size.width.into(), bounds.size.height.into());
                let top = height * (1. - level);
                SvgPath::builder()
                    .move_to(0., top)
                    .line_to(width, top)
                    .line_to(width, height)
                    .line_to(0., height)
                    .close()
                    .build()
                    .fill(Placement::at(bounds.origin, 1.), gpui::black(), window);
            })
            .size_full(),
        )
    })
}

/// The arrow, which every toggle replaces: with a vote the old one leaves through the top as the
/// new one rises from below.
fn arrow(
    voted: bool,
    toggles: usize,
    reduce: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let swap = motion::SPRING_SWAP;
    // In percent of its slot.
    let direction = if voted { 110. } else { -110. };
    let hidden = |y| if reduce { [0., 0.] } else { [y, 1.] };
    let present = motion::presence_list("arrows", &[toggles], swap, EXIT, window, cx);
    let arrows: Vec<_> = present
        .into_iter()
        .map(|item| {
            window.with_id(("arrow", item.key), |window| {
                // What it last looked like, and which way it left.
                let last = window.use_keyed_state("last", cx, |_, _| (voted, None));
                let (filled, leaving) = last.update(cx, |last, _| {
                    if item.presence.open {
                        last.0 = voted;
                    } else {
                        last.1.get_or_insert(-direction);
                    }
                    *last
                });
                let (target, transition) = match leaving {
                    None => ([0., 1.], swap),
                    Some(to) => (hidden(to), EXIT),
                };
                let start = if item.initial {
                    [0., 1.]
                } else {
                    hidden(direction)
                };
                let place = animated_from("place", start, target, transition, window, cx);
                (place, filled)
            })
        })
        .collect();
    let arrows = drawing(move |bounds, window, _| {
        let color = window.text_style().color;
        for ([y, opacity], filled) in arrows {
            let mut at = Placement::fit(bounds, 24., 24.);
            at.origin.y += bounds.size.height * (y / 100.);
            let color = alpha(color, opacity);
            for path in lucide::ARROW_BIG_UP.paths() {
                let path = SvgPath::parse(path);
                if filled {
                    path.fill(at, color, window);
                }
                path.stroke(Stroke::round(2.), at, color, window);
            }
        }
    });
    div()
        .flex_none()
        .size(px(18.))
        .overflow_hidden()
        .child(arrows.size_full())
}

/// A +1 over the button that floats up and fades, again for each of `votes`.
fn plus_one(
    voted: bool,
    votes: usize,
    color: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> Vec<AnyElement> {
    let shown = (voted && votes > 0).then_some(votes);
    let present = motion::presence_list(
        "plus",
        shown.as_slice(),
        Transition::NONE,
        FLOAT,
        window,
        cx,
    );
    present
        .into_iter()
        .filter_map(|item| {
            window.with_id(("plus", item.key), |window| {
                let y = animated_from("y", 4., -18., FLOAT, window, cx);
                let seconds = motion::elapsed("seconds", (), Some(FLOAT_SECONDS), window, cx);
                let last = window.use_keyed_state("opacity", cx, |_, _| 0.);
                let opacity = if item.presence.open {
                    let progress = seconds / FLOAT_SECONDS;
                    let opacity =
                        motion::keyframes(&[0., 1., 0.], &[], Ease::LINEAR, Ease::OUT.at(progress));
                    last.update(cx, |last, _| *last = opacity);
                    opacity
                } else {
                    last.read(cx) * item.presence.progress
                };
                let label = div()
                    .absolute()
                    .top(px(-4.))
                    .left_0()
                    .right_0()
                    .flex()
                    .justify_center()
                    .type_xs()
                    .medium()
                    .text_color(color)
                    .child(text("+1").tabular().nowrap());
                (opacity > 0.).then(|| {
                    effect(label)
                        .transform(Transform::new().translate(0., y))
                        .opacity(opacity)
                        .into_any_element()
                })
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{MouseButton, TestAppContext, VisualTestContext};
    use std::{cell::RefCell, rc::Rc, time::Duration};

    type Log<T> = Rc<RefCell<Vec<T>>>;

    struct Stage(Box<dyn Fn() -> AnyElement>);

    impl gpui::Render for Stage {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            div().size_full().pt(px(100.)).child((self.0)())
        }
    }

    fn open(
        draw: impl Fn() -> AnyElement + 'static,
        cx: &mut TestAppContext,
    ) -> &mut VisualTestContext {
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Stage(Box::new(draw)));
        cx.update(|window, _| window.activate_window());
        frames(cx, 2);
        cx
    }

    /// Returns in how many of the frames something waited for the next one.
    fn frames(cx: &mut VisualTestContext, count: usize) -> usize {
        let mut busy = 0;
        for _ in 0..count {
            cx.executor().advance_clock(Duration::from_millis(16));
            busy += usize::from(cx.update(|window, cx| window.simulate_next_frame(cx)) > 0);
            cx.run_until_parked();
        }
        busy
    }

    /// Presses twice before anything is drawn again.
    fn double_click(cx: &mut VisualTestContext, x: f32) {
        cx.update(|window, cx| {
            let (button, position) = (MouseButton::Left, point(px(x), px(118.)));
            for _ in 0..2 {
                let down = gpui::MouseDownEvent {
                    button,
                    position,
                    click_count: 1,
                    ..Default::default()
                };
                window.dispatch_event(gpui::PlatformInput::MouseDown(down), cx);
                let up = gpui::MouseUpEvent {
                    button,
                    position,
                    click_count: 1,
                    ..Default::default()
                };
                window.dispatch_event(gpui::PlatformInput::MouseUp(up), cx);
            }
        });
        cx.run_until_parked();
    }

    #[gpui::test]
    fn presses_count_even_before_they_are_drawn(cx: &mut TestAppContext) {
        let heard: Log<bool> = Rc::default();
        let log = heard.clone();
        let draw = move || {
            let log = log.clone();
            UpvoteButton::new("upvote", 9)
                .on_voted_change(move |voted, _, _| log.borrow_mut().push(voted))
                .into_any_element()
        };
        let cx = open(draw, cx);
        double_click(cx, 20.);
        double_click(cx, 20.);
        assert_eq!(*heard.borrow(), [true, false, true, false]);
        frames(cx, 100);
        assert_eq!(frames(cx, 10), 0, "it rests");
    }
}

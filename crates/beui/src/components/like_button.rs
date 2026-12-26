//! Like button.

use crate::{
    Transform,
    interaction::focus_visible,
    number::{DigitSwap, DigitSwapDirection},
    palette::ROSE_500,
    prelude::*,
    vector::{Placement, SvgPath, drawing},
};
use gpui::{CursorStyle, FocusHandle};

type OnLikedChange = Box<dyn Fn(bool, &mut Window, &mut App)>;

/// A heart that pops, throws sparks and rolls its count up when liked, and drains when unliked.
///
/// It keeps its own state unless [`liked`](Self::liked) is given.
///
/// ```
/// # use beui::{like_button::LikeButton, prelude::*};
/// LikeButton::new("like")
///     .count(128)
///     .on_liked_change(|liked, _, _| println!("liked: {liked}"));
/// ```
#[derive(IntoElement)]
pub struct LikeButton {
    id: ElementId,
    liked: Option<bool>,
    default_liked: bool,
    count: Option<u64>,
    sound: bool,
    disabled: bool,
    aria_label: SharedString,
    focus: Option<FocusHandle>,
    on_liked_change: Option<OnLikedChange>,
    style: StyleRefinement,
}

impl LikeButton {
    /// `id` is unique among its siblings: whether it is liked is kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            liked: None,
            default_liked: false,
            count: None,
            sound: false,
            disabled: false,
            aria_label: "Like".into(),
            focus: None,
            on_liked_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Whether the viewer has liked it, when the caller keeps that.
    pub fn liked(mut self, liked: bool) -> Self {
        self.liked = Some(liked);
        self
    }

    /// Whether it starts liked, when it keeps its own state.
    pub fn default_liked(mut self, liked: bool) -> Self {
        self.default_liked = liked;
        self
    }

    /// Called with the new state on each press.
    pub fn on_liked_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_liked_change = Some(Box::new(handler));
        self
    }

    /// Likes from everyone else. The viewer's own is added to it. Without it no number shows.
    pub fn count(mut self, count: u64) -> Self {
        self.count = Some(count);
        self
    }

    /// Plays a soft tap, higher on like than on unlike.
    pub fn sound(mut self, sound: bool) -> Self {
        self.sound = sound;
        self
    }

    /// Fades it, and takes no presses and no focus from Tab.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Its name for assistive technology, "Like" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = label.into();
        self
    }

    /// Uses this handle instead of one of its own, to focus the button from code.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }
}

impl Styled for LikeButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

const BLOOM: Transition = Transition::tween(0.32, Ease::OUT);
const DRAIN: Transition = Transition::tween(0.18, Ease::OUT);
const RING_SECONDS: f32 = 0.4;
const SPARK_SECONDS: f32 = 0.42;
/// When the last spark is out.
const BURST_SECONDS: f32 = SPARK_SECONDS + 0.07;

#[derive(Default)]
struct State {
    /// Its own state, when the caller doesn't keep it.
    own: bool,
    /// What it was in the last frame.
    seen: bool,
    /// How often it became liked, which dips the heart.
    dips: usize,
    /// How often a press liked it, which throws sparks.
    bursts: usize,
}

impl RenderOnce for LikeButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let rose: Hsla = ROSE_500.into();
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let start = self.liked.unwrap_or(self.default_liked);
            let state = window.use_keyed_state("state", cx, |_, _| State {
                own: start,
                seen: start,
                ..State::default()
            });
            let (liked, dips, bursts) = state.update(cx, |state, _| {
                let liked = self.liked.unwrap_or(state.own);
                state.dips += usize::from(liked && !state.seen);
                state.seen = liked;
                (liked, state.dips, state.bursts)
            });
            let focus = self.focus.unwrap_or_else(|| {
                window
                    .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
                    .read(cx)
                    .clone()
            });
            let pointer = pointer("pointer", window, cx);
            let hovered = pointer.hovered && !self.disabled;
            let color = match (liked, hovered) {
                (true, _) => rose,
                (_, true) => theme.foreground,
                _ => theme.muted_foreground,
            };
            let background = if hovered {
                alpha(theme.muted, 0.6)
            } else {
                gpui::transparent_black()
            };
            let fade = Transition::css(0.2, Ease::TAILWIND);
            let color = animated("color", color, fade, window, cx);
            let background = animated("background", background, fade, window, cx);

            let scale = if dips > 0 && !reduce {
                animated_from(("dip", dips), 0.7, 1., motion::SPRING_PRESS, window, cx)
            } else {
                1.
            };
            let fill = match liked {
                _ if reduce => Transition::NONE,
                true => BLOOM,
                false => DRAIN,
            };
            let fill = animated("fill", if liked { 1. } else { 0. }, fill, window, cx);
            let sparks = (bursts > 0 && !reduce)
                .then(|| burst(bursts, rose, window, cx))
                .flatten();
            let icon = div()
                .relative()
                .flex_none()
                .size_4()
                .children(sparks)
                .child(effect(heart(color, fill)).transform(Transform::new().scale(scale)));
            let count = self.count.map(|count| {
                let count = count + u64::from(liked);
                DigitSwap::new("count", count.to_string()).direction(if liked {
                    DigitSwapDirection::Up
                } else {
                    DigitSwapDirection::Down
                })
            });

            let ringed = focus_visible("ringed", &focus, window, cx) && !self.disabled;
            let mut button = div()
                .id(id)
                .relative()
                .flex()
                .flex_none()
                .h_8()
                .items_center()
                .gap_1p5()
                .rounded_full()
                .px_2p5()
                .type_sm()
                .text_color(color)
                .bg(background)
                .role(gpui::Role::Button)
                .aria_disabled(self.disabled)
                .aria_label(self.aria_label)
                .aria_toggled(liked.into())
                .when(ringed, |this| {
                    this.child(box_shadow(px(16.), [ring(2., alpha(theme.ring, 0.5))]))
                })
                .child(icon)
                .children(count)
                .track_focus(&focus.tab_stop(!self.disabled));
            button = pointer.track(button);
            if !self.disabled {
                let (sound, controlled) = (self.sound, self.liked.is_some());
                let on_liked_change = self.on_liked_change;
                button = button
                    .cursor(CursorStyle::PointingHand)
                    .on_click(move |_, window, cx| {
                        // A press can come before the last one has been drawn.
                        let next = !(if controlled {
                            liked
                        } else {
                            state.read(cx).own
                        });
                        if sound {
                            let pitch = if next { 1.2 } else { 0.85 };
                            crate::sounds::TAP.play_with(1., pitch, cx);
                        }
                        state.update(cx, |state, cx| {
                            if !controlled {
                                state.own = next;
                            }
                            state.bursts += usize::from(next);
                            cx.notify();
                        });
                        if let Some(on_liked_change) = &on_liked_change {
                            on_liked_change(next, window, cx);
                        }
                    });
            }
            button.style().refine(&self.style);
            effect(button).opacity(if self.disabled { 0.5 } else { 1. })
        })
    }
}

/// An outlined heart, filled from its middle as far as `fill` of 0 to 1.
fn heart(color: Hsla, fill: f32) -> gpui::Div {
    let filled = (fill > 0.).then(|| {
        let heart = effect(lucide::HEART.size_4().filled(color));
        // `circle(75% at 50% 55%)`, whose percentages are of the diagonal over the root of two.
        let radius = 0.75 * 16. * fill;
        div().cover().child(if fill < 1. {
            heart.mask(
                drawing(move |bounds, window, _| {
                    let at = Placement::at(bounds.origin + point(px(8.), px(8.8)), radius);
                    SvgPath::parse("M-1 0a1 1 0 1 0 2 0a1 1 0 1 0-2 0Z").fill(
                        at,
                        gpui::black(),
                        window,
                    );
                })
                .size_full(),
            )
        } else {
            heart
        })
    });
    div()
        .relative()
        .size_4()
        .child(lucide::HEART.size_4())
        .children(filled)
}

/// A ring and eight sparks flying off, near and far in turn. `None` once they are gone.
fn burst(nth: usize, color: Hsla, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let run_for = Some(BURST_SECONDS);
    let seconds = motion::elapsed(("burst", nth), (), run_for, window, cx);
    if seconds >= BURST_SECONDS {
        return None;
    }
    let out = Ease::OUT.at(seconds / RING_SECONDS);
    let ring = div()
        .cover()
        .rounded_full()
        .border_2()
        .border_color(alpha(color, 0.7 * (1. - out)));
    let ring = effect(ring).transform(Transform::new().scale(0.3 + 1.6 * out));
    let sparks = (0..8).map(|index| {
        let (distance, size, delay) = if index % 2 == 0 {
            (15., 4., 0.04)
        } else {
            (11., 3., 0.07)
        };
        let t = ((seconds - delay) / SPARK_SECONDS).clamp(0., 1.);
        let angle = std::f32::consts::TAU * index as f32 / 8. - std::f32::consts::FRAC_PI_2;
        let reach = distance * Ease::OUT.at(t);
        let opacity = motion::keyframes(&[0., 1., 0.], &[], Ease::LINEAR, Ease::OUT.at(t));
        (
            angle.cos() * reach,
            angle.sin() * reach,
            size,
            alpha(color, opacity),
        )
    });
    // Painted by hand, because elements snap to whole device pixels.
    let sparks: Vec<_> = sparks.collect();
    let sparks = drawing(move |bounds, window, _| {
        for (x, y, size, color) in sparks {
            let at = Placement::at(bounds.center() + point(px(x), px(y)), size / 2.);
            SvgPath::parse("M-1 0a1 1 0 1 0 2 0a1 1 0 1 0-2 0Z").fill(at, color, window);
        }
    });
    Some(
        div()
            .cover()
            .when(seconds < RING_SECONDS, |this| {
                this.child(div().cover().child(ring))
            })
            .child(sparks.cover())
            .into_any_element(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{TestAppContext, VisualTestContext};
    use std::{cell::Cell, rc::Rc};

    struct Stage(Box<dyn Fn(&mut App) -> AnyElement>);

    impl gpui::Render for Stage {
        fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
            div().size_full().p_5().child((self.0)(cx))
        }
    }

    fn open(
        draw: impl Fn(&mut App) -> AnyElement + 'static,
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
            cx.executor()
                .advance_clock(std::time::Duration::from_millis(16));
            busy += usize::from(cx.update(|window, cx| window.simulate_next_frame(cx)) > 0);
            cx.run_until_parked();
        }
        busy
    }

    fn click(cx: &mut VisualTestContext, x: f32) {
        cx.simulate_click(point(px(20. + x), px(36.)), gpui::Modifiers::default());
    }

    #[gpui::test]
    fn presses_count_even_before_they_are_drawn(cx: &mut TestAppContext) {
        let heard = Rc::new(std::cell::RefCell::new(Vec::new()));
        let log = heard.clone();
        let cx = open(
            move |_| {
                let log = log.clone();
                LikeButton::new("like")
                    .count(9)
                    .on_liked_change(move |liked, _, _| log.borrow_mut().push(liked))
                    .into_any_element()
            },
            cx,
        );
        cx.update(|window, cx| {
            for _ in 0..3 {
                let position = point(px(36.), px(36.));
                let button = gpui::MouseButton::Left;
                window.dispatch_event(
                    gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
                        button,
                        position,
                        click_count: 1,
                        ..Default::default()
                    }),
                    cx,
                );
                window.dispatch_event(
                    gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                        button,
                        position,
                        click_count: 1,
                        ..Default::default()
                    }),
                    cx,
                );
            }
        });
        assert_eq!(*heard.borrow(), [true, false, true]);
        frames(cx, 100);
        assert_eq!(frames(cx, 10), 0, "never comes to rest");
    }

    #[gpui::test]
    fn an_app_can_refuse_a_like_and_disable_it(cx: &mut TestAppContext) {
        let (heard, disabled) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(false)));
        let (count, off) = (heard.clone(), disabled.clone());
        let cx = open(
            move |_| {
                let count = count.clone();
                LikeButton::new("like")
                    .liked(false)
                    .disabled(off.get())
                    .on_liked_change(move |liked, _, _| {
                        assert!(liked);
                        count.set(count.get() + 1);
                    })
                    .into_any_element()
            },
            cx,
        );
        click(cx, 16.);
        click(cx, 16.);
        assert_eq!(heard.get(), 2);
        disabled.set(true);
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        click(cx, 16.);
        cx.simulate_keystrokes("enter");
        assert_eq!(heard.get(), 2);
        frames(cx, 100);
        assert_eq!(frames(cx, 10), 0, "never comes to rest");
    }

    #[gpui::test]
    fn a_screen_reader_knows_a_disabled_button(cx: &mut TestAppContext) {
        let tree = crate::aria::testing::read(cx, || LikeButton::new("like").disabled(true));
        assert_eq!(tree, "Button \"Like\" disabled off\n");
    }
}

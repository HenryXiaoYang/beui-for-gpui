//! The thumb of the area and the sliders, the loupe that lifts off it, and how both are moved.

use super::{ColorPickerContext, convert::Rgba, surface::Fill, surface::Surface};
use crate::{
    Transform,
    interaction::{BoundsTracker, DragPhase, draggable, focus_visible},
    prelude::*,
};
use gpui::{Div, Entity, FocusHandle, KeyDownEvent, Role, Stateful, accesskit, relative};
use std::rc::Rc;

/// Overshoots visibly, so that the loupe reads as picked up, unlike the glide of the thumb.
const LIFT: Transition = Transition::spring(520., 24., 0.6);
const DROP: Transition = Transition::tween(0.12, Ease::OUT);
/// The loupe swings by up to this many degrees, at this many percent per second.
const SWING: f32 = 16.;
const SWING_SPEED: f32 = 400.;
const SIZE: f32 = 18.;
const LOUPE: f32 = 40.;

/// The focus mark that beUI asks for, `outline-2 outline-offset-*`, but never shows: its
/// `outline-none` cancels it.
pub(super) fn outline(offset: f32, cx: &App) -> Div {
    div()
        .absolute()
        .inset(px(-2. - offset))
        .rounded_full()
        .border_2()
        .border_color(cx.theme().foreground)
}

fn glide(id: &'static str, percent: f32, window: &mut Window, cx: &mut App) -> f32 {
    if motion::reduced_motion(cx) {
        return percent;
    }
    // In finer units, because springs stop half a unit away, which is a pixel here.
    const FINE: f32 = 200.;
    motion::follow(id, percent * FINE, motion::SPRING_GLIDE, window, cx) / FINE
}

/// How fast `value` has moved since the last frame, per second.
fn speed(value: f32, window: &mut Window, cx: &mut App) -> f32 {
    let now = motion::now(cx);
    let last = window.use_keyed_state("speed", cx, |_, _| (now, value, 0f32));
    let speed = last.update(cx, |(at, last, speed), _| {
        if now > *at {
            *speed = (value - *last) / (now - *at) as f32;
            (*at, *last) = (now, value);
        }
        *speed
    });
    if speed != 0. {
        window.request_animation_frame();
    }
    speed
}

pub(super) struct Thumb {
    pub color: Rgba,
    /// Percent of the rail.
    pub x: f32,
    /// In the middle if there is only one way to go.
    pub y: Option<f32>,
    pub dragging: bool,
    pub focus: FocusHandle,
}

impl Thumb {
    pub(super) fn render(
        self,
        context: &ColorPickerContext,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let white = gpui::white();
        let black = gpui::black();
        let x = glide("x", self.x, window, cx);
        let y = self.y.map(|y| glide("y", y, window, cx));
        let lifted = self.dragging && !motion::reduced_motion(cx);

        let scale = if lifted { 0.78 } else { 1. };
        let scale = animated("scale", scale, motion::SPRING_PRESS, window, cx);
        let fill = Hsla::from(self.color);
        let dot = div()
            .cover()
            .rounded_full()
            .border_3()
            .border_color(white)
            .bg(fill)
            .child(
                box_shadow(
                    px(SIZE / 2.),
                    [
                        ring(1., alpha(black, 0.12)),
                        shadow(0., 2., 6., 0., alpha(black, 0.25)),
                    ],
                )
                .border(3.),
            );

        let swing = -speed(x, window, cx) / SWING_SPEED * SWING;
        let swing = swing.clamp(-SWING, SWING);
        let swing = animated("swing", swing, motion::SPRING_PRESS, window, cx);
        let loupe = presence("loupe", lifted, LIFT, DROP, window, cx).map(|loupe| {
            let shown = loupe.progress;
            // One corner is sharp, and turned to point at the thumb.
            let round = LOUPE / 2.;
            let radii = gpui::Corners {
                top_left: px(round),
                top_right: px(round),
                bottom_right: px(round),
                bottom_left: px(0.),
            };
            let checks = (self.color.a < 1.).then(|| {
                let mut checks = Surface::new(Fill::Flat, self.color, round);
                checks.hairline = false;
                effect(div().cover().child(checks.cover()))
                    .rounded(radii)
                    .clip()
            });
            let drop = div()
                .absolute()
                .left(px((SIZE - LOUPE) / 2.))
                .top(px(-12. - LOUPE))
                .size(px(LOUPE))
                .rounded_tl(radii.top_left)
                .rounded_tr(radii.top_right)
                .rounded_br(radii.bottom_right)
                .border_3()
                .border_color(white)
                .when(checks.is_none(), |this| this.bg(fill))
                .child(
                    box_shadow(
                        radii,
                        [
                            ring(1., alpha(black, 0.1)),
                            shadow(0., 6., 16., 0., alpha(black, 0.28)),
                        ],
                    )
                    .border(3.),
                )
                .children(checks);
            // It swings around the top of the thumb, 1.3 of its height down.
            let below = LOUPE * 0.8;
            effect(drop).origin(0.5, 1.3).opacity(shown).transform(
                Transform::new()
                    .translate(0., 16. * (1. - shown))
                    .scale(0.3 + 0.7 * shown)
                    .rotate(swing)
                    .translate(0., -below)
                    .rotate(-45.)
                    .translate(0., below),
            )
        });

        let live = context.takes_input();
        let ringed = live && focus_visible("ring", &self.focus, window, cx);
        div()
            .id("thumb")
            .absolute()
            .left(relative(x / 100.))
            .top(relative(y.map_or(0.5, |y| y / 100.)))
            .ml(px(-SIZE / 2.))
            .mt(px(-SIZE / 2.))
            .size(px(SIZE))
            .role(Role::Slider)
            .when(context.disabled(), |this| {
                this.aria(|node| node.set_disabled())
            })
            .track_focus(&self.focus.tab_index(0).tab_stop(live))
            .child(effect(dot).transform(Transform::new().scale(scale)))
            .when(ringed, |this| this.child(outline(2., cx)))
            .children(loupe)
    }
}

/// What a key asks a slider to do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Step {
    X(f64),
    Y(f64),
    Min,
    Max,
}

impl Step {
    fn for_key(key: &str, shift: bool) -> Option<Self> {
        let one = if shift { 10. } else { 1. };
        Some(match key {
            "right" => Self::X(one),
            "left" => Self::X(-one),
            "up" => Self::Y(one),
            "down" => Self::Y(-one),
            "pageup" => Self::Y(10.),
            "pagedown" => Self::Y(-10.),
            "home" => Self::Min,
            "end" => Self::Max,
            _ => return None,
        })
    }
}

type OnPoint = Rc<dyn Fn([f64; 2], &mut Window, &mut App)>;
type OnStep = Rc<dyn Fn(Step, &mut Window, &mut App)>;

/// The state of something that is dragged along a rail.
pub(super) struct Rail {
    pub bounds: BoundsTracker,
    pub focus: FocusHandle,
    pub dragging: bool,
    held: Entity<bool>,
}

impl Rail {
    pub(super) fn new(
        bounds: BoundsTracker,
        context: &ColorPickerContext,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let held = window.use_keyed_state("held", cx, |_, _| false);
        // It can be disabled or closed in the middle of a drag.
        if !context.takes_input() {
            held.update(cx, |held, _| *held = false);
        }
        let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
        Self {
            bounds,
            focus: focus.read(cx).clone(),
            dragging: *held.read(cx),
            held,
        }
    }

    /// Reports where on the rail the pointer is, from 0 to 1 both ways, from a press on `element`
    /// until the release.
    pub(super) fn track(
        self,
        element: Stateful<Div>,
        context: &ColorPickerContext,
        on_point: OnPoint,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let (context, held, focus) = (context.clone(), self.held, self.focus);
        draggable("drag", element, window, cx, move |event, window, cx| {
            let dragging = *held.read(cx);
            match event.phase {
                DragPhase::Start => {
                    window.focus(&focus, cx);
                    // The press would give the focus to something around it.
                    window.prevent_default();
                    held.write(cx, true);
                }
                DragPhase::End if dragging => {
                    held.write(cx, false);
                    context.commit(window, cx);
                    return;
                }
                _ if !dragging => return,
                _ => {}
            }
            let Some(rail) = self.bounds.get(cx) else {
                return;
            };
            let along = |at: Pixels, from: Pixels, length: Pixels| {
                (f64::from((at - from) / length.max(px(1.)))).clamp(0., 1.)
            };
            on_point(
                [
                    along(event.position.x, rail.left(), rail.size.width),
                    along(event.position.y, rail.top(), rail.size.height),
                ],
                window,
                cx,
            );
        })
    }
}

/// Moves a thumb with the keyboard and with assistive technology.
pub(super) fn steps(
    thumb: Stateful<Div>,
    context: &ColorPickerContext,
    on_step: impl Fn(Step, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    if !context.takes_input() {
        return thumb;
    }
    let context = context.clone();
    let on_step: OnStep = Rc::new(move |step, window, cx| {
        on_step(step, window, cx);
        context.commit(window, cx);
    });
    let (more, less) = (on_step.clone(), on_step.clone());
    thumb
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            let keys = &event.keystroke;
            if let Some(step) = Step::for_key(&keys.key, keys.modifiers.shift) {
                cx.stop_propagation();
                on_step(step, window, cx);
            }
        })
        .on_a11y_action(accesskit::Action::Increment, move |_, window, cx| {
            more(Step::X(1.), window, cx)
        })
        .on_a11y_action(accesskit::Action::Decrement, move |_, window, cx| {
            less(Step::X(-1.), window, cx)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_step_by_one_or_ten() {
        assert_eq!(Step::for_key("left", false), Some(Step::X(-1.)));
        assert_eq!(Step::for_key("up", true), Some(Step::Y(10.)));
        assert_eq!(Step::for_key("pagedown", false), Some(Step::Y(-10.)));
        assert_eq!(Step::for_key("end", true), Some(Step::Max));
        assert_eq!(Step::for_key("a", false), None);
    }
}

use super::{Button, ButtonSize, ButtonVariant};
use crate::prelude::*;
use gpui::{ClickEvent, FocusHandle, HoverListenerMode};

/// Pulls its child after the pointer while that is over it, and lets it spring back.
#[derive(IntoElement)]
pub(crate) struct Magnetic {
    id: ElementId,
    strength: f32,
    child: AnyElement,
}

impl Magnetic {
    pub(crate) fn new(id: impl Into<ElementId>, child: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            strength: 0.35,
            child: child.into_any_element(),
        }
    }

    /// How far it follows, as a fraction of the pointer's distance from its centre.
    pub(crate) fn strength(mut self, strength: f32) -> Self {
        self.strength = strength;
        self
    }
}

/// The child's place, chased by beUI's `SPRING_MOUSE`. Unlike `motion::animated` this keeps the
/// spring's exact speed when the target moves, as `useSpring` does, which counts when that is
/// every frame.
#[derive(Default)]
struct Pull {
    from: [f32; 2],
    velocity: [f32; 2],
    to: [f32; 2],
    since: f64,
    /// The target to take up on the frame after this time.
    next: ([f32; 2], f64),
}

impl Pull {
    fn set(&mut self, to: [f32; 2], now: f64) {
        self.next = (to, now);
    }

    /// Where it is, and its speed.
    fn at(&self, now: f64) -> ([f32; 2], [f32; 2]) {
        const STIFFNESS: f32 = 200.;
        const DAMPING: f32 = 15.;
        const MASS: f32 = 0.3;
        let decay = DAMPING / (2. * MASS);
        let angular = (STIFFNESS / MASS - decay * decay).sqrt();
        let t = (now - self.since) as f32;
        let (sin, cos) = (angular * t).sin_cos();
        let envelope = (-decay * t).exp();
        let axis = |i: usize| {
            let away = self.from[i] - self.to[i];
            let push = (self.velocity[i] + decay * away) / angular;
            let x = envelope * (away * cos + push * sin);
            let speed = envelope * angular * (push * cos - away * sin) - decay * x;
            (self.to[i] + x, speed)
        };
        let [x, y] = [axis(0), axis(1)];
        if [x, y]
            .iter()
            .zip(self.to)
            .all(|((at, speed), to)| speed.abs() <= 0.01 && (at - to).abs() <= 0.001)
        {
            return (self.to, [0.; 2]);
        }
        ([x.0, y.0], [x.1, y.1])
    }

    /// Where it is, and whether it has more to do.
    fn step(&mut self, now: f64) -> ([f32; 2], bool) {
        let (at, velocity) = self.at(now);
        let (next, set) = self.next;
        if next != self.to && now > set {
            *self = Self {
                from: at,
                velocity,
                to: next,
                since: now,
                next: self.next,
            };
        }
        (at, at != self.to || next != self.to)
    }
}

impl RenderOnce for Magnetic {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            strength,
            child,
        } = self;
        window.with_id(id.clone(), |window| {
            let holder = div().id(id).flex_none();
            if motion::reduced_motion(cx) {
                return holder.child(child);
            }
            let bounds = bounds_tracker("bounds", window, cx);
            let pull = window.use_keyed_state("pull", cx, |_, _| Pull::default());
            let now = motion::now(cx);
            let ([x, y], moving) = pull.update(cx, |pull, _| pull.step(now));
            if moving {
                window.request_animation_frame();
            }
            let left = pull.clone();
            holder
                .relative()
                .left(px(x))
                .top(px(y))
                .child(bounds.probe())
                .on_mouse_move(move |event, _, cx| {
                    let Some(bounds) = bounds.get(cx) else {
                        return;
                    };
                    let away = (event.position - bounds.center()).map(|d| f32::from(d) * strength);
                    let now = motion::now(cx);
                    pull.update(cx, |pull, cx| {
                        pull.set([away.x, away.y], now);
                        cx.notify();
                    });
                })
                .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
                .on_hover(move |hovered, _, cx| {
                    if *hovered {
                        return;
                    }
                    let now = motion::now(cx);
                    left.update(cx, |pull, cx| {
                        pull.set([0.; 2], now);
                        cx.notify();
                    });
                })
                .child(child)
        })
    }
}

/// A [`Button`] that leans towards the pointer.
///
/// ```
/// # use beui::{button::MagneticButton, prelude::*};
/// MagneticButton::new("start").label("Get started").strength(0.35);
/// ```
#[derive(IntoElement)]
pub struct MagneticButton {
    button: Button,
    strength: f32,
}

impl MagneticButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            button: Button::new(id),
            strength: 0.25,
        }
    }

    /// How far it follows, as a fraction of the pointer's distance from its centre. 0.25 by
    /// default.
    pub fn strength(mut self, strength: f32) -> Self {
        self.strength = strength;
        self
    }
}

forward!(MagneticButton:
    label(label: impl Into<SharedString>),
    aria_label(label: impl Into<SharedString>),
    variant(variant: ButtonVariant),
    size(size: ButtonSize),
    press_scale(scale: f32),
    ripple(),
    sound(),
    disabled(disabled: bool),
    track_focus(focus: &FocusHandle),
    on_click(handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static),
);

impl ParentElement for MagneticButton {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.button.extend(elements);
    }
}

impl Styled for MagneticButton {
    fn style(&mut self) -> &mut StyleRefinement {
        self.button.style()
    }
}

impl RenderOnce for MagneticButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Magnetic::new(self.button.id.clone(), self.button).strength(self.strength)
    }
}

#[cfg(test)]
mod tests {
    use super::Pull;

    #[test]
    fn a_pull_is_felt_a_frame_later() {
        let mut pull = Pull::default();
        pull.set([4., 0.], 1.);
        assert_eq!(pull.step(1.), ([0.; 2], true));
        pull.step(1.016);
        let (at, moving) = pull.step(1.032);
        assert!(at[0] > 0. && at[1] == 0. && moving);
        assert_eq!(pull.step(9.), ([4., 0.], false));
    }

    #[test]
    fn a_moving_target_does_not_cost_speed() {
        let mut pull = Pull::default();
        pull.set([10., 0.], 0.);
        pull.step(0.016);
        let (before, speed) = pull.at(0.05);
        pull.set([12., 0.], 0.04);
        pull.step(0.05);
        let (at, faster) = pull.at(0.05);
        assert!((at[0] - before[0]).abs() < 1e-4 && (faster[0] - speed[0]).abs() < 1e-2);
    }
}

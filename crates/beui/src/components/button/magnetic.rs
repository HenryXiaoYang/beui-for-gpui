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

/// `SPRING_MOUSE`.
const CHASE: Transition = Transition::spring(200., 15., 0.3);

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
            let pull = window.use_keyed_state("pull", cx, |_, _| [0.; 2]);
            let [x, y] = motion::follow("place", *pull.read(cx), CHASE, window, cx);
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
                    pull.update(cx, |pull, cx| {
                        *pull = [away.x, away.y];
                        cx.notify();
                    });
                })
                .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
                .on_hover(move |hovered, _, cx| {
                    if *hovered {
                        return;
                    }
                    left.update(cx, |pull, cx| {
                        *pull = [0.; 2];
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
    /// A primary button without a label. `id` must be unique among its siblings.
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
    ripple(ripple: bool),
    sound(sound: bool),
    disabled(disabled: bool),
    aria_disabled(disabled: bool),
    toggled(on: bool),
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

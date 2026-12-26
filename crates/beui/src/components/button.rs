//! Buttons.

/// Gives a component around a [`Button`] some of the button's own methods.
macro_rules! forward {
    ($name:ident: $($method:ident($($arg:ident: $type:ty)?)),* $(,)?) => {
        impl $name {
            $(
                #[doc = concat!("See [`Button::", stringify!($method), "`].")]
                pub fn $method(mut self $(, $arg: $type)?) -> Self {
                    self.button = self.button.$method($($arg)?);
                    self
                }
            )*
        }
    };
}

mod link;
pub(crate) mod magnetic;
mod metallic;
mod stateful;

pub use link::ButtonLink;
pub use magnetic::MagneticButton;
pub use metallic::MetallicButton;
pub use stateful::{ButtonState, StatefulButton};

use crate::prelude::*;
use gpui::{ClickEvent, CursorStyle, FocusHandle};

/// Visual style.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Ghost,
    Outline,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    Sm,
    #[default]
    Md,
    Lg,
    /// A round button for a single icon.
    Icon,
}

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A pill button that shrinks slightly while pressed.
///
/// ```
/// # use beui::{button::Button, prelude::*};
/// Button::new("continue").label("Continue").child(lucide::ARROW_RIGHT);
/// ```
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    role: gpui::Role,
    variant: ButtonVariant,
    size: ButtonSize,
    press_scale: f32,
    ripple: bool,
    sound: bool,
    disabled: bool,
    aria_label: Option<SharedString>,
    focus: Option<FocusHandle>,
    children: Vec<AnyElement>,
    on_click: Option<OnClick>,
    style: StyleRefinement,
}

impl Button {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            role: gpui::Role::Button,
            variant: ButtonVariant::default(),
            size: ButtonSize::default(),
            press_scale: 0.97,
            ripple: false,
            sound: false,
            disabled: false,
            aria_label: None,
            focus: None,
            children: Vec::new(),
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    /// Adds a text child, and names the button for assistive technology.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        self.aria_label.get_or_insert_with(|| label.clone());
        self.child(text(label).nowrap())
    }

    /// Names a button that has no text, such as one with only an icon.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Scale while pressed. 0.97 by default: subtle, so the press reads as feedback, not a squash.
    pub fn press_scale(mut self, scale: f32) -> Self {
        self.press_scale = scale;
        self
    }

    /// Spawns a ripple from the press point.
    pub fn ripple(mut self) -> Self {
        self.ripple = true;
        self
    }

    /// Plays a soft press sound.
    pub fn sound(mut self) -> Self {
        self.sound = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl ParentElement for Button {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Button {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// A press of a button with ripples, and where it was.
#[derive(Clone, Copy, PartialEq)]
struct Ripple {
    id: usize,
    at: gpui::Point<Pixels>,
}

const RIPPLE: Transition = Transition::tween(0.8, Ease::OUT);

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let clear = gpui::transparent_black();
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let pointer = pointer("pointer", window, cx);
            let hovered = pointer.hovered && !self.disabled;
            let (background, color, border) = match self.variant {
                ButtonVariant::Primary => (
                    if hovered {
                        alpha(theme.primary, 0.9)
                    } else {
                        theme.primary
                    },
                    theme.primary_foreground,
                    None,
                ),
                ButtonVariant::Secondary => (theme.card, theme.foreground, Some(theme.border)),
                ButtonVariant::Ghost => (
                    if hovered {
                        alpha(theme.muted, 0.6)
                    } else {
                        clear
                    },
                    if hovered {
                        theme.foreground
                    } else {
                        theme.muted_foreground
                    },
                    None,
                ),
                ButtonVariant::Outline => (
                    if hovered {
                        alpha(theme.muted, 0.6)
                    } else {
                        clear
                    },
                    theme.foreground,
                    Some(theme.border),
                ),
            };
            let background = animated("background", background, Transition::CSS, window, cx);
            let color = animated("color", color, Transition::CSS, window, cx);
            let pressed = pointer.pressed && !self.disabled && !motion::reduced_motion(cx);
            let scale = if pressed { self.press_scale } else { 1. };
            let scale = animated("scale", scale, motion::SPRING_PRESS, window, cx);
            let ripples = self
                .ripple
                .then(|| Ripples::new(color, window, cx))
                .filter(|_| !self.disabled);

            let mut button = div()
                .id(id)
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .medium()
                .rounded_full()
                .bg(background)
                .text_color(color)
                .role(self.role)
                .when_some(self.aria_label, |this, label| this.aria_label(label))
                .map(|this| match self.size {
                    ButtonSize::Sm => this.h_8().px_3().type_xs().gap_1p5(),
                    ButtonSize::Md => this.h_10().px_5().type_sm().gap_2(),
                    ButtonSize::Lg => this.h_12().px_6().type_base().gap_2(),
                    ButtonSize::Icon => this.size_8(),
                })
                .when_some(border, |this, border| this.border_1().border_color(border));
            let focus = self.focus.clone().unwrap_or_else(|| {
                window
                    .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
                    .read(cx)
                    .clone()
            });
            let ringed =
                crate::interaction::focus_visible("ring", &focus, window, cx) && !self.disabled;
            button = button
                .relative()
                .track_focus(&focus.tab_index(0).tab_stop(!self.disabled));
            // An absolute button keeps its place, and is positioned all the same.
            button.style().refine(&self.style);
            if ringed {
                let corners = &self.style.corner_radii;
                let radius = |corner: Option<gpui::AbsoluteLength>| {
                    corner.map_or(px(9999.), |corner| corner.to_pixels(window.rem_size()))
                };
                let radii = gpui::Corners {
                    top_left: radius(corners.top_left),
                    top_right: radius(corners.top_right),
                    bottom_right: radius(corners.bottom_right),
                    bottom_left: radius(corners.bottom_left),
                };
                let border = if border.is_some() { 1. } else { 0. };
                button = button.child(crate::shadow::browser_ring(radii, border));
            }
            if !self.disabled {
                button = pointer.track(button).cursor(CursorStyle::PointingHand);
                if self.sound {
                    button = button.on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                        crate::sounds::PRESS.play(cx)
                    });
                }
                let (sound, on_click) = (self.sound, self.on_click);
                button = button.on_click(move |event, window, cx| {
                    // A pointer press has already sounded.
                    if sound && matches!(event, ClickEvent::Keyboard(_)) {
                        crate::sounds::PRESS.play(cx);
                    }
                    if let Some(on_click) = &on_click {
                        on_click(event, window, cx);
                    }
                });
            }
            let button = match ripples {
                Some(ripples) => ripples.attach(button),
                None => button,
            };
            effect(button.children(self.children))
                .transform(crate::Transform::new().scale(scale))
                .opacity(if self.disabled { 0.5 } else { 1. })
        })
    }
}

/// The ripples of one button.
struct Ripples {
    layer: AnyElement,
    pressed: gpui::Entity<Vec<Ripple>>,
    bounds: crate::interaction::BoundsTracker,
}

impl Ripples {
    fn new(color: Hsla, window: &mut Window, cx: &mut App) -> Self {
        let pressed = window.use_keyed_state("ripples", cx, |_, _| Vec::<Ripple>::new());
        let bounds = bounds_tracker("bounds", window, cx);
        let current = pressed.read(cx).clone();
        let button = bounds.get(cx).map(|b| b.size).unwrap_or_default();
        let diameter = button.width.max(button.height) * 2.;
        let mut layer = div().cover();
        let mut finished = Vec::new();
        for ripple in &current {
            let t = animated_from(("ripple", ripple.id), 0., 1., RIPPLE, window, cx);
            if t >= 1. {
                finished.push(ripple.id);
                continue;
            }
            let diameter = diameter * (0.05 + 0.95 * t);
            layer = layer.child(
                div()
                    .absolute()
                    .left(ripple.at.x - diameter / 2.)
                    .top(ripple.at.y - diameter / 2.)
                    .size(diameter)
                    .rounded_full()
                    .bg(alpha(color, 0.3 * (1. - t))),
            );
        }
        if !finished.is_empty() {
            pressed.update(cx, |ripples, _| {
                ripples.retain(|ripple| !finished.contains(&ripple.id))
            });
        }
        let layer = if current.is_empty() {
            layer.into_any_element()
        } else {
            let radius = button.height / 2.;
            div()
                .cover()
                .child(effect(layer.size_full()).rounded(radius).clip())
                .into_any_element()
        };
        Self {
            layer,
            pressed,
            bounds,
        }
    }

    fn attach(self, button: gpui::Stateful<gpui::Div>) -> gpui::Stateful<gpui::Div> {
        let Self {
            layer,
            pressed,
            bounds,
        } = self;
        button
            .relative()
            .child(bounds.probe())
            .child(layer)
            .on_mouse_down(gpui::MouseButton::Left, move |event, _, cx| {
                if motion::reduced_motion(cx) {
                    return;
                }
                let Some(at) = bounds.local(event.position, cx) else {
                    return;
                };
                pressed.update(cx, |ripples, cx| {
                    let id = ripples.last().map_or(0, |last| last.id + 1);
                    ripples.push(Ripple { id, at });
                    cx.notify();
                });
            })
    }
}

#[cfg(test)]
mod tests;

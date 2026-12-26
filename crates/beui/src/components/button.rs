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

use crate::{
    interaction::{PointerTracker, focus_visible},
    prelude::*,
};
use gpui::{ClickEvent, CursorStyle, FocusHandle, accesskit::HasPopup};

/// Visual style.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    /// Filled with the primary color.
    #[default]
    Primary,
    /// A bordered card.
    Secondary,
    /// Only its text, until it is hovered.
    Ghost,
    /// A border around nothing, until it is hovered.
    Outline,
}

/// Height, padding and text size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    /// 32px high.
    Sm,
    /// 40px high.
    #[default]
    Md,
    /// 48px high.
    Lg,
    /// A 32px circle for a single icon.
    Icon,
}

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A pill button that shrinks slightly while pressed.
///
/// Labels and icons stand side by side in the order they are added. It is as wide as they are in a
/// flex row, and as wide as its parent in a plain `div()`.
///
/// ```
/// # use beui::{button::Button, prelude::*};
/// Button::new("continue")
///     .label("Continue")
///     .child(lucide::ARROW_RIGHT)
///     .on_click(|_, _, _| println!("on we go"));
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
    aria_disabled: bool,
    busy: bool,
    blocked: bool,
    toggled: Option<bool>,
    opens: Option<(HasPopup, bool)>,
    aria_label: Option<SharedString>,
    focus: Option<FocusHandle>,
    children: Vec<AnyElement>,
    on_click: Option<OnClick>,
    /// Off for a kind that draws its own focus ring.
    browser_ring: bool,
    style: StyleRefinement,
}

impl Button {
    /// `id` is unique among its siblings.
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
            aria_disabled: false,
            busy: false,
            blocked: false,
            toggled: None,
            opens: None,
            aria_label: None,
            focus: None,
            children: Vec::new(),
            on_click: None,
            browser_ring: true,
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

    /// How much it stands out, [`ButtonVariant::Primary`] by default.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Height, padding and text size, [`ButtonSize::Md`] by default.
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
    pub fn ripple(mut self, ripple: bool) -> Self {
        self.ripple = ripple;
        self
    }

    /// Plays a soft press sound.
    pub fn sound(mut self, sound: bool) -> Self {
        self.sound = sound;
        self
    }

    /// Fades it, and takes no presses and no focus from Tab. It keeps a focus it has, for when it is
    /// enabled again.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Fades it and ignores clicks, but leaves it in the Tab order with its focus: for a button that
    /// can't be used for a moment, such as one that is turned off by its own click.
    pub fn aria_disabled(mut self, disabled: bool) -> Self {
        self.aria_disabled = disabled;
        self
    }

    /// For a button whose work is under way and that takes nothing until it is done: dims it a
    /// little, tells assistive technology and ignores clicks. It doesn't respond to the pointer, and
    /// keeps its focus. A [`StatefulButton`] shows the work itself.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// As [`aria_disabled`](Self::aria_disabled) with the look of [`busy`](Self::busy): how the
    /// main button of a game waits for what the player has to do first.
    #[cfg(feature = "slide-game")]
    pub(crate) fn blocked(mut self, blocked: bool) -> Self {
        self.blocked = blocked;
        self
    }

    /// Makes it a toggle for assistive technology, and says whether it is on: `aria-pressed`.
    pub fn toggled(mut self, on: bool) -> Self {
        self.toggled = Some(on);
        self
    }

    /// Tells assistive technology what it opens, and whether that is open: `aria-haspopup` and
    /// `aria-expanded`.
    pub fn opens(mut self, what: HasPopup, open: bool) -> Self {
        self.opens = Some((what, open));
        self
    }

    /// Uses this handle instead of one of its own, to focus the button from code.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// Called for a click, and for Enter or Space while it has focus.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    /// Its pointer, also for a component around it that draws the hover itself.
    fn pointer(&self, window: &mut Window, cx: &mut App) -> PointerTracker {
        window.with_id(self.id.clone(), |window| pointer("pointer", window, cx))
    }

    /// Whether to draw a focus ring, and what has the focus.
    fn focus(&self, window: &mut Window, cx: &mut App) -> (bool, FocusHandle) {
        window.with_id(self.id.clone(), |window| {
            let focus = self.focus.clone().unwrap_or_else(|| {
                window
                    .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
                    .read(cx)
                    .clone()
            });
            let visible = focus_visible("ring", &focus, window, cx) && !self.disabled;
            (visible, focus)
        })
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
        let pointer = self.pointer(window, cx);
        let (focus_visible, focus) = self.focus(window, cx);
        window.with_id(id.clone(), |window| {
            let still = self.disabled || self.busy || self.blocked;
            let hovered = pointer.hovered && !still;
            let faint = |on| if on { alpha(theme.muted, 0.6) } else { clear };
            let (background, color, bordered) = match self.variant {
                ButtonVariant::Primary if hovered => {
                    (alpha(theme.primary, 0.9), theme.primary_foreground, false)
                }
                ButtonVariant::Primary => (theme.primary, theme.primary_foreground, false),
                ButtonVariant::Secondary => (theme.card, theme.foreground, true),
                ButtonVariant::Ghost if hovered => (faint(true), theme.foreground, false),
                ButtonVariant::Ghost => (clear, theme.muted_foreground, false),
                ButtonVariant::Outline => (faint(hovered), theme.foreground, true),
            };
            let background = animated("background", background, Transition::CSS, window, cx);
            let color = animated("color", color, Transition::CSS, window, cx);
            // Without a border its color is the text's, from which a new one fades in.
            let border = f32::from(u8::from(bordered));
            let border = animated("border", border, Transition::CSS, window, cx);
            let border = crate::color::transition(color, theme.border, border);
            let pressed = pointer.pressed && !still && !motion::reduced_motion(cx);
            let scale = if pressed { self.press_scale } else { 1. };
            let scale = animated("scale", scale, motion::SPRING_PRESS, window, cx);
            let radii = {
                let corners = &self.style.corner_radii;
                let radius = |corner: Option<gpui::AbsoluteLength>| {
                    corner.map_or(px(9999.), |corner| corner.to_pixels(window.rem_size()))
                };
                gpui::Corners {
                    top_left: radius(corners.top_left),
                    top_right: radius(corners.top_right),
                    bottom_right: radius(corners.bottom_right),
                    bottom_left: radius(corners.bottom_left),
                }
            };
            let ripples = self.ripple.then(|| Ripples::new(color, radii, window, cx));

            let (unavailable, busy) = (still || self.aria_disabled, self.busy);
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
                .when_some(self.toggled, |this, on| this.aria_toggled(on.into()))
                .when_some(self.opens, |this, (_, open)| this.aria_expanded(open))
                .aria(move |node| {
                    if let Some((what, _)) = self.opens {
                        node.set_has_popup(what);
                    }
                    if unavailable {
                        node.set_disabled();
                    }
                    if busy {
                        node.set_busy();
                    }
                })
                .map(|this| match self.size {
                    ButtonSize::Sm => this.h_8().px_3().type_xs().gap_1p5(),
                    ButtonSize::Md => this.h_10().px_5().type_sm().gap_2(),
                    ButtonSize::Lg => this.h_12().px_6().type_base().gap_2(),
                    ButtonSize::Icon => this.size_8(),
                })
                .when(bordered, |this| this.border_1().border_color(border))
                .relative()
                .track_focus(&focus.tab_index(0).tab_stop(!self.disabled));
            // An absolute button keeps its place, and is positioned all the same.
            button.style().refine(&self.style);
            if focus_visible && self.browser_ring {
                let offset = if self.role == gpui::Role::Link {
                    1.
                } else {
                    0.
                };
                button = button.child(crate::shadow::browser_ring(radii, offset));
            }
            button = pointer.track(button);
            if let Some(ripples) = ripples {
                button = ripples.attach(button, bordered, !still);
            }
            if !self.disabled {
                button = button.cursor(match (busy, unavailable) {
                    // GPUI has no cursor for waiting.
                    (true, _) => CursorStyle::Arrow,
                    (false, true) => CursorStyle::OperationNotAllowed,
                    (false, false) => CursorStyle::PointingHand,
                });
                if self.sound && !still {
                    button = button.on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                        crate::sounds::PRESS.play(cx)
                    });
                }
                let sound = self.sound && !still;
                let on_click = self.on_click.filter(|_| !unavailable);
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
            effect(button.children(self.children))
                .transform(crate::Transform::new().scale(scale))
                .opacity(match (self.disabled || self.aria_disabled, still) {
                    (true, _) => 0.5,
                    (false, true) => 0.6,
                    (false, false) => 1.,
                })
        })
    }
}

/// Those of one button.
#[derive(Default)]
struct Pressed {
    ripples: Vec<Ripple>,
    /// The next one's id. A used one would find the old ripple's animation, at its end.
    next: usize,
}

/// The ripples of one button.
struct Ripples {
    layer: AnyElement,
    pressed: gpui::Entity<Pressed>,
    bounds: crate::interaction::BoundsTracker,
}

impl Ripples {
    fn new(color: Hsla, radii: gpui::Corners<Pixels>, window: &mut Window, cx: &mut App) -> Self {
        let pressed = window.use_keyed_state("ripples", cx, |_, _| Pressed::default());
        let bounds = bounds_tracker("bounds", window, cx);
        let current = pressed.read(cx).ripples.clone();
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
            pressed.update(cx, |pressed, _| {
                pressed
                    .ripples
                    .retain(|ripple| !finished.contains(&ripple.id))
            });
        }
        let layer = if current.is_empty() {
            layer.into_any_element()
        } else {
            div()
                .cover()
                .child(effect(layer.size_full()).rounded(radii).clip())
                .into_any_element()
        };
        Self {
            layer,
            pressed,
            bounds,
        }
    }

    fn attach(
        self,
        button: gpui::Stateful<gpui::Div>,
        bordered: bool,
        enabled: bool,
    ) -> gpui::Stateful<gpui::Div> {
        let Self {
            layer,
            pressed,
            bounds,
        } = self;
        let border = px(if bordered { 1. } else { 0. });
        let probe = div().absolute().inset(-border).child(bounds.probe());
        let button = button.child(probe).child(layer);
        if !enabled {
            return button;
        }
        button.on_mouse_down(gpui::MouseButton::Left, move |event, _, cx| {
            if motion::reduced_motion(cx) {
                return;
            }
            let Some(at) = bounds.local(event.position, cx) else {
                return;
            };
            pressed.update(cx, |pressed, cx| {
                let id = pressed.next;
                pressed.next += 1;
                pressed.ripples.push(Ripple { id, at });
                cx.notify();
            });
        })
    }
}

#[cfg(test)]
mod tests;

//! Input.

use crate::{
    field::{Field, field},
    prelude::*,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::Entity;

/// A labelled text field that shakes and explains itself when its value is wrong.
///
/// The text lives in a [`Field`], which the caller creates and reads:
///
/// ```
/// # use beui::{field::Field, input::Input, prelude::*};
/// # struct Form { email: gpui::Entity<Field> }
/// # impl Form {
/// fn new(window: &mut Window, cx: &mut gpui::Context<Self>) -> Self {
///     Self { email: cx.new(|cx| Field::new(window, cx).placeholder("you@example.com")) }
/// }
/// fn email(&self) -> Input {
///     Input::new(&self.email).label("Email").left_icon(lucide::MAIL)
/// }
/// # }
/// ```
#[derive(IntoElement)]
pub struct Input {
    field: Entity<Field>,
    label: Option<SharedString>,
    error: bool,
    message: Option<SharedString>,
    reserve_error_line: bool,
    success: bool,
    disabled: bool,
    left: Option<AnyElement>,
    right: Option<AnyElement>,
    style: StyleRefinement,
}

impl Input {
    pub fn new(field: &Entity<Field>) -> Self {
        Self {
            field: field.clone(),
            label: None,
            error: false,
            message: None,
            reserve_error_line: false,
            success: false,
            disabled: false,
            left: None,
            right: None,
            style: StyleRefinement::default(),
        }
    }

    /// Text above the field, which also names it for assistive technology.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Marks the value as wrong: a shake and a red border.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.error = invalid;
        self
    }

    /// Marks the value as wrong while there is a message, and shows it under the field.
    pub fn error(mut self, message: Option<impl Into<SharedString>>) -> Self {
        self.message = message.map(Into::into);
        self.error = self.message.is_some();
        self
    }

    /// Keeps a line free for the message, so that validation doesn't shift nearby content.
    pub fn reserve_error_line(mut self) -> Self {
        self.reserve_error_line = true;
        self
    }

    /// Shows a green check in place of the right icon.
    pub fn success(mut self, success: bool) -> Self {
        self.success = success;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// An icon before the text.
    pub fn left_icon(mut self, icon: impl IntoElement) -> Self {
        self.left = Some(icon.into_any_element());
        self
    }

    /// An icon or a button after the text. A button should fill its 44px square.
    pub fn right_icon(mut self, icon: impl IntoElement) -> Self {
        self.right = Some(icon.into_any_element());
        self
    }
}

impl Styled for Input {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

const SHAKE: [f32; 7] = [0., -6., 6., -4., 4., -2., 0.];

impl RenderOnce for Input {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        self.field
            .update(cx, |field, cx| field.set_disabled(self.disabled, cx));
        let focused = self.field.read(cx).is_focused(window);
        let id = ElementId::from(("input", self.field.entity_id()));
        window.with_id(id.clone(), |window| {
            let border = match (self.error, focused) {
                (true, _) => theme.destructive,
                (_, true) => alpha(theme.foreground, 0.4),
                _ => theme.border,
            };
            let fade = Transition::tween(0.2, Ease::TAILWIND);
            let border = animated("border", border, fade, window, cx);
            let ring_color = match (self.error, focused) {
                (true, _) => Some(alpha(theme.destructive, 0.25)),
                (_, true) => Some(alpha(theme.ring, 0.4)),
                _ => None,
            };
            let since = motion::elapsed("shake", self.error, Some(0.45), window, cx);
            let shake = if self.error && !reduce {
                motion::keyframes(&SHAKE, &[], Ease::CSS_OUT, since / 0.45)
            } else {
                0.
            };

            let right = if self.success {
                Some(check(theme.success, reduce, window, cx).into_any_element())
            } else {
                self.right.map(|icon| {
                    div()
                        .absolute()
                        .right_0()
                        .top_0()
                        .h_full()
                        .flex()
                        .items_center()
                        .text_color(theme.muted_foreground)
                        .child(icon)
                        .into_any_element()
                })
            };
            let input = div()
                .size_full()
                .flex()
                .items_center()
                .type_base()
                .text_color(theme.foreground)
                .map(|this| {
                    if self.left.is_some() {
                        this.pl_10()
                    } else {
                        this.pl_3p5()
                    }
                })
                .map(|this| {
                    if right.is_some() {
                        this.pr_10()
                    } else {
                        this.pr_3p5()
                    }
                })
                .child(field(&self.field).placeholder_color(alpha(theme.muted_foreground, 0.6)));
            let left = self.left.map(|icon| {
                div()
                    .absolute()
                    .left_3()
                    .top_0()
                    .h_full()
                    .flex()
                    .items_center()
                    .text_color(theme.muted_foreground)
                    .child(icon)
            });
            let control = div()
                .relative()
                .h_11()
                .rounded_full()
                .border_1()
                .border_color(border)
                .when_some(ring_color, |this, color| {
                    this.child(box_shadow(px(22.), [ring(2., color)]).border(1.))
                })
                .when(self.disabled, |this| this.opacity(0.6))
                .children(left)
                .child(input)
                .children(right);

            let message = presence(
                "message",
                self.message.is_some(),
                Transition::tween(0.2, Ease::CSS_OUT),
                Transition::tween(0.2, Ease::CSS_OUT),
                window,
                cx,
            );
            // The text stays while it fades out, after the caller has dropped it.
            let last = window.use_keyed_state("last-message", cx, |_, _| SharedString::default());
            if let Some(message) = self.message {
                last.update(cx, |last, _| *last = message);
            }
            let last = last.read(cx).clone();
            let message = message.map(|presence| {
                let line = div()
                    .px_1()
                    .type_xs()
                    .text_color(theme.destructive)
                    .child(text(last));
                let shift = if reduce {
                    0.
                } else {
                    -4. * (1. - presence.progress)
                };
                effect(line)
                    .opacity(presence.progress)
                    .transform(crate::Transform::new().translate(0., shift))
                    .blur(if reduce {
                        0.
                    } else {
                        4. * (1. - presence.progress)
                    })
            });

            let mut root = div()
                .id(id)
                .flex()
                .flex_col()
                .gap_1p5()
                .when_some(self.label, |this, label| {
                    this.child(
                        div()
                            .px_1()
                            .type_sm()
                            .medium()
                            .text_color(theme.foreground)
                            .child(text(label)),
                    )
                })
                .child(effect(control).transform(crate::Transform::new().translate(shake, 0.)));
            if self.reserve_error_line {
                root = root.child(div().min_h(px(16.)).children(message));
            } else {
                root = root.children(message);
            }
            root.style().refine(&self.style);
            root
        })
    }
}

/// The check mark, which draws itself as it appears.
fn check(color: Hsla, reduce: bool, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let drawn = if reduce {
        1.
    } else {
        animated_from(
            "check",
            0.,
            1.,
            Transition::tween(0.35, Ease::OUT),
            window,
            cx,
        )
    };
    div()
        .absolute()
        .right_3p5()
        .top_0()
        .h_full()
        .flex()
        .items_center()
        .child(
            drawing(move |bounds, window, _| {
                SvgPath::parse("M5 12.5l4.5 4.5L19 7.5").stroke(
                    Stroke::round(2.5).trim(0., drawn),
                    Placement::fit(bounds, 24., 24.),
                    color,
                    window,
                );
            })
            .size_5(),
        )
}

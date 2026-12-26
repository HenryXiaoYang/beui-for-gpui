//! Input.

use crate::{
    field::{Field, OnText, Watched, field},
    prelude::*,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{CursorStyle, Entity, Focusable as _, MouseButton};
use std::rc::Rc;

/// A labelled text field that shakes and explains itself when its value is wrong.
///
/// ```
/// # use beui::{input::Input, prelude::*};
/// Input::new("email")
///     .label("Email")
///     .placeholder("you@example.com")
///     .left_icon(lucide::MAIL)
///     .on_change(|email, _, _| println!("{email}"));
/// ```
///
/// With [`error`](Self::error) it shakes and says what is wrong, and with
/// [`success`](Self::success) it draws a check. Give both what you know on every render, and reserve the
/// line for the message, or the form below moves when there is one:
///
/// ```
/// # use beui::{input::Input, prelude::*};
/// fn email(text: SharedString, checked: bool) -> Input {
///     let valid = text.contains('@');
///     Input::new("email")
///         .label("Email")
///         .value(text)
///         .reserve_error_line(true)
///         .error((checked && !valid).then_some("Enter an email address"))
///         .success(checked && valid)
/// }
/// ```
///
/// It keeps its text itself. To read or change that at any time, to focus the input from code, or
/// to limit what it takes, keep a [`Field`] and hand it over with [`field`](Self::field):
///
/// ```
/// # use beui::{field::Field, input::Input, prelude::*};
/// # struct Form { code: gpui::Entity<Field> }
/// # impl Form {
/// fn new(window: &mut Window, cx: &mut gpui::Context<Self>) -> Self {
///     Self { code: cx.new(|cx| Field::new(window, cx).max_length(6)) }
/// }
/// fn code(&self) -> Input {
///     Input::new("code").label("Code").field(&self.code)
/// }
/// # }
/// ```
#[derive(IntoElement)]
pub struct Input {
    id: ElementId,
    field: Option<Entity<Field>>,
    value: Option<SharedString>,
    default_value: SharedString,
    placeholder: Option<SharedString>,
    masked: Option<bool>,
    on_change: Option<OnText>,
    on_submit: Option<OnText>,
    label: Option<SharedString>,
    aria_label: Option<SharedString>,
    invalid: bool,
    message: Option<SharedString>,
    reserve_error_line: bool,
    success: bool,
    disabled: bool,
    left: Option<AnyElement>,
    right: Option<AnyElement>,
    box_style: StyleRefinement,
    text_style: StyleRefinement,
    style: StyleRefinement,
}

impl Input {
    /// `id` is unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            field: None,
            value: None,
            default_value: SharedString::default(),
            placeholder: None,
            masked: None,
            on_change: None,
            on_submit: None,
            label: None,
            aria_label: None,
            invalid: false,
            message: None,
            reserve_error_line: false,
            success: false,
            disabled: false,
            left: None,
            right: None,
            box_style: StyleRefinement::default(),
            text_style: StyleRefinement::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Shows and edits this field instead of one of its own.
    pub fn field(mut self, field: &Entity<Field>) -> Self {
        self.field = Some(field.clone());
        self
    }

    /// The text, for controlled use: it changes only when this does.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// The text to start with when it isn't controlled. A [`field`](Self::field) has its own.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = value.into();
        self
    }

    /// Shown while there is no text.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Shows bullets instead of the text, for passwords.
    pub fn masked(mut self, masked: bool) -> Self {
        self.masked = Some(masked);
        self
    }

    /// Called with the new text on every edit.
    pub fn on_change(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Called with the text when Enter is pressed.
    pub fn on_submit(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_submit = Some(Rc::new(handler));
        self
    }

    /// Text above the field, which also names it for assistive technology. A press on it focuses the
    /// field.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Names a field that has no [`label`](Self::label) for assistive technology.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Marks the value as wrong without a message: a shake and a red border.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Marks the value as wrong while there is a message, and shows it under the field.
    pub fn error(mut self, message: Option<impl Into<SharedString>>) -> Self {
        self.message = message
            .map(Into::into)
            .filter(|message| !message.is_empty());
        self
    }

    /// Keeps a line free for the message, so that validation doesn't shift nearby content.
    pub fn reserve_error_line(mut self, reserve_error_line: bool) -> Self {
        self.reserve_error_line = reserve_error_line;
        self
    }

    /// Shows a green check in place of the right icon.
    pub fn success(mut self, success: bool) -> Self {
        self.success = success;
        self
    }

    /// Fades it, and takes no text and no focus.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// An icon before the text.
    pub fn left_icon(mut self, icon: impl IntoElement) -> Self {
        self.left = Some(icon.into_any_element());
        self
    }

    /// An icon or a button after the text. Give a button `.w(px(44.)).h(px(44.))`, the size of the
    /// square it sits in.
    pub fn right_icon(mut self, icon: impl IntoElement) -> Self {
        self.right = Some(icon.into_any_element());
        self
    }

    /// Restyles the box around the text, such as its height and its border, whose color then stays
    /// the same: `.box_style(|style| style.h_10().border_color(gray))`.
    pub fn box_style(mut self, style: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        self.box_style = style(self.box_style);
        self
    }

    /// Restyles the text and the space around it: `.text_style(|style| style.px_4().type_sm())`.
    pub fn text_style(mut self, style: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        self.text_style = style(self.text_style);
        self
    }
}

impl Styled for Input {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

const MESSAGE: Transition = Transition::tween(0.2, Ease::CSS_OUT);
const SHAKE: [f32; 7] = [0., -6., 6., -4., 4., -2., 0.];

impl RenderOnce for Input {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let error = self.invalid || self.message.is_some();
        let id = self.id;
        window.with_id(id.clone(), |window| {
            let state = Watched {
                field: self.field,
                value: self.value,
                default_value: self.default_value,
                on_change: self.on_change,
                on_submit: self.on_submit,
            };
            let state = state.field(window, cx);
            state.update(cx, |field, cx| {
                field.set_disabled(self.disabled, cx);
                if let Some(masked) = self.masked {
                    field.set_masked(masked, cx);
                }
                if let Some(placeholder) = self.placeholder {
                    field.set_placeholder(placeholder, cx);
                }
            });
            let focused = state.read(cx).is_focused(window) && !self.disabled;
            let border = match (error, focused) {
                (true, _) => theme.destructive,
                (_, true) => alpha(theme.foreground, 0.4),
                _ => theme.border,
            };
            let fade = Transition::css(0.2, Ease::TAILWIND);
            let border = animated("border", border, fade, window, cx);
            let ring_color = match (error, focused) {
                (true, _) => Some(alpha(theme.destructive, 0.25)),
                (_, true) => Some(alpha(theme.ring, 0.4)),
                _ => None,
            };
            let shakes = error && !reduce;
            let run_for = if shakes { 0.45 } else { 0. };
            let since = motion::elapsed("shake", error, Some(run_for), window, cx);
            let shake = if shakes {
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
                        // Its presses aren't the field's, which lies under it.
                        .block_mouse_except_scroll()
                        .child(icon)
                        .into_any_element()
                })
            };
            let mut typed = field(&state).placeholder_color(alpha(theme.muted_foreground, 0.6));
            if let Some(name) = self.aria_label.or_else(|| self.label.clone()) {
                typed = typed.aria_label(name);
            }
            if let Some(message) = &self.message {
                typed = typed.aria_description(message.clone());
            }
            if error {
                typed = typed.aria(|node| node.set_invalid(gpui::accesskit::Invalid::True));
            }
            let pressed = state.clone();
            let mut input = div()
                .size_full()
                .cursor(if self.disabled {
                    CursorStyle::OperationNotAllowed
                } else {
                    CursorStyle::IBeam
                })
                .when(!self.disabled, |this| {
                    this.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                        // The line of text hears of its own presses.
                        if !window.default_prevented() {
                            window.prevent_default();
                            pressed.update(cx, |field, cx| field.press(event, window, cx));
                        }
                    })
                })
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
                .child(typed);
            input.style().refine(&self.text_style);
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
            let mut control = div()
                .relative()
                .h_11()
                .rounded_full()
                .border_1()
                .border_color(border)
                .when_some(ring_color, |this, color| {
                    this.child(box_shadow(px(9999.), [ring(2., color)]).border(1.))
                })
                .when(self.disabled, |this| this.opacity(0.6))
                .children(left)
                .child(input)
                .children(right);
            control.style().refine(&self.box_style);

            // A message that is there from the start doesn't come in.
            let told = self.message.is_some();
            let shown = f32::from(u8::from(told));
            let shown = animated("message", shown, MESSAGE, window, cx);
            // The text stays while it fades out, after the caller has dropped it.
            let last = window.use_keyed_state("last-message", cx, |_, _| SharedString::default());
            if let Some(message) = self.message {
                last.update(cx, |last, _| *last = message);
            }
            let last = last.read(cx).clone();
            let message = (told || shown > 0.).then(|| {
                let line = div()
                    .id("error")
                    .announce(last.clone(), gpui::accesskit::Live::Assertive)
                    .px_1()
                    .type_xs()
                    .text_color(theme.destructive)
                    .child(text(last));
                let away = if reduce { 0. } else { 4. * (1. - shown) };
                effect(line)
                    .opacity(shown)
                    .transform(crate::Transform::new().translate(0., -away))
                    .blur(away)
            });

            let mut root = div()
                .id(id)
                .flex()
                .flex_col()
                .gap_1p5()
                .when_some(self.label, |this, label| {
                    this.child(
                        div()
                            .id("label")
                            .px_1()
                            .type_sm()
                            .medium()
                            .text_color(theme.foreground)
                            .when(!self.disabled, |this| {
                                this.on_click(move |_, window, cx| {
                                    state.focus_handle(cx).focus(window, cx);
                                })
                            })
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
                    // Its round ends make a dot before it sets off.
                    Stroke::round(2.5).trim(0., drawn.max(0.001)),
                    Placement::fit(bounds, 24., 24.),
                    color,
                    window,
                );
            })
            .size_5(),
        )
}

#[cfg(test)]
mod tests;

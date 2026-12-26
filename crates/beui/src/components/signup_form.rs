//! A sign-up form.

mod form;
mod rules;

pub use crate::button::ButtonState as SignUpStatus;
pub use rules::{SignUpErrors, SignUpLabels, SignUpValues, password_strength};

use crate::work::{Work, work};
use crate::{
    button::{ButtonSize, StatefulButton},
    checkbox::Checkbox,
    field::Field,
    font,
    input::Input,
    palette,
    prelude::*,
    text::tracking,
};
use form::{Form, FormField};
use gpui::{CursorStyle, Entity, Role, Task, accesskit::Live};
use rules::counted;
use std::{fmt::Debug, rc::Rc};

type OnValues = Box<dyn Fn(&SignUpValues, &mut Window, &mut App)>;
/// Whether it worked, once that is known.
type OnSubmit = Box<dyn Fn(&SignUpValues, &mut Window, &mut App) -> Work>;
type Validate = Box<dyn Fn(&SignUpValues) -> SignUpErrors>;

/// A form for a new account: name, email, password with a strength meter, confirmation and terms.
///
/// It says that a field is wrong once the user has left it, never while they first type in it, and
/// takes that back as soon as the field is right. Its button follows what
/// [`on_submit`](Self::on_submit) returns.
///
/// It keeps its values and its status itself. Pass [`value`](Self::value) or
/// [`status`](Self::status) to keep them yourself.
///
/// ```
/// # use beui::{prelude::*, signup_form::SignUpForm};
/// SignUpForm::new("sign-up").on_submit(|values, _, cx| {
///     let email = values.email.clone();
///     cx.background_executor().spawn(async move {
///         // Send it to your server.
///         if email.contains("taken") { Err("taken") } else { Ok(()) }
///     })
/// });
/// ```
#[derive(IntoElement)]
pub struct SignUpForm {
    id: ElementId,
    rules: Rules,
    default_value: SignUpValues,
    error_message: Option<SharedString>,
    title: Option<Option<SharedString>>,
    description: Option<Option<SharedString>>,
    submit_label: Option<SharedString>,
    footer: Option<AnyElement>,
    strength_meter: bool,
    style: StyleRefinement,
}

/// What the form needs to know when something happens.
#[derive(Default)]
struct Rules {
    value: Option<SignUpValues>,
    status: Option<SignUpStatus>,
    on_change: Option<OnValues>,
    on_submit: Option<OnSubmit>,
    validate: Option<Validate>,
    labels: SignUpLabels,
}

impl Rules {
    fn errors(&self, values: &SignUpValues) -> SignUpErrors {
        match &self.validate {
            Some(validate) => validate(values),
            None => rules::validate(values, &self.labels),
        }
    }
}

impl SignUpForm {
    /// `id` is unique among its siblings: what is typed is kept under it. The fields are empty and
    /// the terms not accepted.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            rules: Rules::default(),
            default_value: SignUpValues::default(),
            error_message: None,
            title: None,
            description: None,
            submit_label: None,
            footer: None,
            strength_meter: true,
            style: StyleRefinement::default(),
        }
    }

    /// What is in the fields, for controlled use: they then only change when you pass others.
    pub fn value(mut self, value: SignUpValues) -> Self {
        self.rules.value = Some(value);
        self
    }

    /// What is in the fields at first.
    pub fn default_value(mut self, value: SignUpValues) -> Self {
        self.default_value = value;
        self
    }

    /// Called with all values when the user changes one.
    pub fn on_change(
        mut self,
        handler: impl Fn(&SignUpValues, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.rules.on_change = Some(Box::new(handler));
        self
    }

    /// Called with the values when the user submits and nothing is wrong with them. Until the task
    /// it returns is done, the button shows progress and the fields are blocked. `Err` offers to
    /// try again; say why with [`error_message`](Self::error_message). Without anything to wait
    /// for, return `Task::ready(Ok::<_, ()>(()))`.
    pub fn on_submit<E: Debug + 'static>(
        mut self,
        handler: impl Fn(&SignUpValues, &mut Window, &mut App) -> Task<Result<(), E>> + 'static,
    ) -> Self {
        self.rules.on_submit = Some(Box::new(move |values, window, cx| {
            work(handler(values, window, cx))
        }));
        self
    }

    /// Replaces the rules. Return a message for each field that is wrong, such as
    /// `SignUpErrors::default().email("Use your work address")`.
    pub fn validate(mut self, validate: impl Fn(&SignUpValues) -> SignUpErrors + 'static) -> Self {
        self.rules.validate = Some(Box::new(validate));
        self
    }

    /// What the button shows, for controlled use.
    pub fn status(mut self, status: SignUpStatus) -> Self {
        self.rules.status = Some(status);
        self
    }

    /// Why submitting failed, shown above the button.
    pub fn error_message(mut self, message: Option<impl Into<SharedString>>) -> Self {
        self.error_message = message.map(Into::into);
        self
    }

    /// The heading, instead of [`SignUpLabels::title`]. `None` leaves it out.
    pub fn title(mut self, title: Option<impl Into<SharedString>>) -> Self {
        self.title = Some(title.map(Into::into));
        self
    }

    /// The line under the heading, instead of [`SignUpLabels::description`]. `None` leaves it out.
    pub fn description(mut self, description: Option<impl Into<SharedString>>) -> Self {
        self.description = Some(description.map(Into::into));
        self
    }

    /// The text of the button, instead of [`SignUpLabels::submit`].
    pub fn submit_label(mut self, label: impl Into<SharedString>) -> Self {
        self.submit_label = Some(label.into());
        self
    }

    /// Goes under the button, such as a way to sign in.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Whether to show how strong the password is, which it does by default.
    pub fn strength_meter(mut self, show: bool) -> Self {
        self.strength_meter = show;
        self
    }

    /// Replaces the texts.
    pub fn labels(mut self, labels: SignUpLabels) -> Self {
        self.rules.labels = labels;
        self
    }
}

impl Styled for SignUpForm {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

const NOTE: Transition = Transition::tween(0.2, Ease::CSS_OUT);
const METER: Transition = Transition::tween(0.18, Ease::OUT);

impl RenderOnce for SignUpForm {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id;
        window.with_id(id.clone(), |window| {
            let form = window.use_keyed_state("form", cx, |window, cx| {
                Form::new(self.default_value, window, cx)
            });
            let rules = Rc::new(self.rules);
            form.update(cx, |form, _| form.rules = rules.clone());
            let now = form.read(cx);
            let labels = &rules.labels;
            let values = now.values(cx);
            let errors = rules.errors(&values);
            let status = now.status();
            let busy = status == SignUpStatus::Loading;
            let (touched, revealed) = (now.touched, now.revealed);
            let shown = |field: FormField, error: &Option<SharedString>| {
                error.clone().filter(|_| touched[field as usize])
            };
            let text_fields = now.fields.clone();
            let input = |field: FormField,
                         label: &SharedString,
                         placeholder: &SharedString,
                         value: &SharedString,
                         error: &Option<SharedString>,
                         icon: Icon| {
                let state: &Entity<Field> = &text_fields[field as usize];
                let good = touched[field as usize] && error.is_none() && !value.is_empty();
                Input::new(field as usize)
                    .field(state)
                    .value(value.clone())
                    .label(label.clone())
                    .placeholder(counted(placeholder))
                    .left_icon(icon)
                    .disabled(busy)
                    .error(shown(field, error))
                    .reserve_error_line(true)
                    .success(good && field != FormField::Password)
            };
            let name = input(
                FormField::Name,
                &labels.name_label,
                &labels.name_placeholder,
                &values.name,
                &errors.name,
                lucide::USER,
            );
            let email = input(
                FormField::Email,
                &labels.email_label,
                &labels.email_placeholder,
                &values.email,
                &errors.email,
                lucide::MAIL,
            );
            let password = input(
                FormField::Password,
                &labels.password_label,
                &labels.password_placeholder,
                &values.password,
                &errors.password,
                lucide::LOCK,
            )
            .masked(!revealed)
            .right_icon(reveal_button(&form, revealed, busy, labels, window, cx));
            let confirm = input(
                FormField::ConfirmPassword,
                &labels.confirm_password_label,
                &labels.confirm_password_placeholder,
                &values.confirm_password,
                &errors.confirm_password,
                lucide::LOCK,
            )
            .masked(!revealed);

            let score = (self.strength_meter && !values.password.is_empty())
                .then(|| password_strength(&values.password));
            let meter = meter(score, labels, window, cx);
            let fields = div()
                .flex()
                .flex_col()
                .gap_1()
                .child(name)
                .child(email)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(password)
                        .children(meter),
                )
                .child(confirm);

            let terms_error = shown(FormField::Terms, &errors.terms);
            let accept = form.clone();
            let mut checkbox = Checkbox::new("terms")
                .checked(values.terms)
                .disabled(busy)
                .label(labels.terms.clone())
                .on_change(move |terms, window, cx| {
                    accept.update(cx, |form, cx| form.accept(terms, window, cx))
                });
            if let Some(error) = &terms_error {
                checkbox = checkbox.aria_description(error.clone());
            }
            let terms_error = note("terms-error", terms_error, true, window, cx).map(|error| {
                error.show(|message| {
                    div()
                        .px_1()
                        .type_xs()
                        .text_color(theme.destructive)
                        .child(message)
                })
            });
            let failure = note("failure", self.error_message, false, window, cx).map(|error| {
                error.show(|message| {
                    div()
                        .rounded(px(16.))
                        .border_1()
                        .border_color(alpha(theme.destructive, 0.3))
                        .bg(alpha(theme.destructive, 0.1))
                        .px_3()
                        .py_2()
                        .type_xs()
                        .text_color(theme.destructive)
                        .child(message)
                })
            });

            let title = self.title.unwrap_or_else(|| Some(labels.title.clone()));
            let description = self
                .description
                .unwrap_or_else(|| Some(labels.description.clone()));
            let header = (title.is_some() || description.is_some()).then(|| {
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .children(title.map(|title| {
                        div()
                            .id("title")
                            .role(Role::Heading)
                            .aria_label(title.clone())
                            .type_xl()
                            .medium()
                            .font_family(font::DISPLAY)
                            .text_color(theme.foreground)
                            .child(text(title).tracking(tracking::TIGHT))
                    }))
                    .children(description.map(|description| {
                        div()
                            .type_sm()
                            .text_color(theme.muted_foreground)
                            .child(text(description).id("description"))
                    }))
            });
            let submit = StatefulButton::new("submit")
                .size(ButtonSize::Lg)
                .state(status)
                .label(self.submit_label.unwrap_or_else(|| labels.submit.clone()))
                .loading_text(labels.submitting.clone())
                .success_text(labels.submitted.clone())
                .error_text(labels.retry.clone())
                .w_full()
                .on_click(move |_, window, cx| form::submit(&form, window, cx));

            let mut root = div()
                .id(id)
                .role(Role::Form)
                .flex()
                .flex_col()
                .w_full()
                .max_w(px(384.))
                .gap_5()
                .rounded(px(24.))
                .border_1()
                .border_color(theme.border)
                .p_6()
                .children(header)
                .child(fields)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1p5()
                        .child(checkbox)
                        .children(terms_error),
                )
                .children(failure)
                .child(submit)
                .children(self.footer.map(|footer| {
                    div()
                        .w_full()
                        .flex()
                        .justify_center()
                        .text_center()
                        .type_sm()
                        .text_color(theme.muted_foreground)
                        .child(footer)
                }));
            root.style().refine(&self.style);
            root
        })
    }
}

/// The eye in the password field.
fn reveal_button(
    form: &Entity<Form>,
    revealed: bool,
    disabled: bool,
    labels: &SignUpLabels,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let form = form.clone();
    window.with_id("reveal", |window| {
        let pointer = pointer("pointer", window, cx);
        let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
        let focus = focus.read(cx).clone().tab_stop(!disabled);
        let ringed = crate::interaction::focus_visible("ringed", &focus, window, cx);
        let color = if pointer.hovered || ringed {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        let color = animated("color", color, Transition::CSS, window, cx);
        let (label, icon) = if revealed {
            (&labels.hide_password, lucide::EYE_OFF)
        } else {
            (&labels.show_password, lucide::EYE)
        };
        let button = pointer
            .track(div().id("reveal"))
            .size_11()
            .flex()
            .items_center()
            .justify_center()
            .text_color(color)
            .role(Role::Button)
            .aria_label(label.clone())
            .aria_disabled(disabled)
            .child(icon);
        if disabled {
            return button;
        }
        button
            .cursor(CursorStyle::PointingHand)
            .track_focus(&focus)
            .on_click(move |_, _, cx| {
                form.update(cx, |form, cx| {
                    form.revealed = !form.revealed;
                    cx.notify();
                })
            })
    })
}

/// Four bars and a word for how strong the password is. `None` once there is no password and it
/// has faded out, which it does as it last was.
fn meter(
    score: Option<usize>,
    labels: &SignUpLabels,
    window: &mut Window,
    cx: &mut App,
) -> Option<impl IntoElement + use<>> {
    let theme = *cx.theme();
    let reduced = motion::reduced_motion(cx);
    window.with_id("meter", |window| {
        let last = window.use_keyed_state("last", cx, |_, _| 0);
        let open = score.is_some();
        let shown = f32::from(u8::from(open));
        let shown = animated("shown", shown, METER, window, cx);
        let score = last.update(cx, |last, _| {
            *last = score.unwrap_or(*last);
            *last
        });
        let colors: [Hsla; 5] = [
            theme.destructive,
            theme.destructive,
            palette::AMBER_500.into(),
            palette::AMBER_400.into(),
            theme.success,
        ];
        // The bars of a meter that appears are already filled.
        let fill = if reduced || shown == 0. {
            Transition::NONE
        } else {
            motion::SPRING_LAYOUT
        };
        let bars: Vec<_> = (0..4)
            .map(|bar| {
                let full = if bar < score { 1. } else { 0. };
                let full = animated(("bar", bar), full, fill, window, cx);
                let filled = div().size_full().rounded_full().bg(colors[score]);
                let filled = (full > 0.).then(|| {
                    effect(filled)
                        .origin(0., 0.5)
                        .transform(crate::Transform::new().scale_xy(full, 1.))
                });
                div()
                    .flex_1()
                    .h_1()
                    .overflow_hidden()
                    .rounded_full()
                    .bg(alpha(theme.muted_foreground, 0.2))
                    .children(filled)
            })
            .collect();
        let away = if reduced { 0. } else { -4. * (1. - shown) };
        let words = labels.strength(score);
        (open || shown > 0.).then(|| {
            effect(
                div()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .px_1()
                    .child(div().flex().gap_1p5().children(bars))
                    .child(
                        div()
                            .type_xs()
                            .text_color(theme.muted_foreground)
                            .child(text(words).id("strength").live()),
                    ),
            )
            .opacity(shown)
            .transform(crate::Transform::new().translate(0., away))
        })
    })
}

/// A message that comes and goes.
struct Note {
    id: &'static str,
    message: SharedString,
    shown: f32,
    away: f32,
    blur: f32,
}

impl Note {
    fn show(self, build: impl FnOnce(crate::text::Text) -> gpui::Div) -> impl IntoElement {
        let note = build(text(self.message.clone()));
        let note = note.id(self.id).announce(self.message, Live::Assertive);
        effect(note)
            .opacity(self.shown)
            .blur(self.blur)
            .transform(crate::Transform::new().translate(0., self.away))
    }
}

fn note(
    id: &'static str,
    message: Option<SharedString>,
    blurs: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<Note> {
    window.with_id(id, |window| {
        let open = message.is_some();
        // The text stays while it fades out.
        let last = window.use_keyed_state("last", cx, |_, _| SharedString::default());
        let message = last.update(cx, |last, _| {
            if let Some(message) = message {
                *last = message;
            }
            last.clone()
        });
        let shown = f32::from(u8::from(open));
        let shown = animated("shown", shown, NOTE, window, cx);
        let away = if motion::reduced_motion(cx) {
            0.
        } else {
            1. - shown
        };
        (open || shown > 0.).then_some(Note {
            id,
            message,
            shown,
            away: -4. * away,
            blur: if blurs { 4. * away } else { 0. },
        })
    })
}

#[cfg(test)]
mod tests;

//! What a sign-up form remembers, and what happens when the user does something.

use super::{Rules, SignUpStatus, SignUpValues};
use crate::field::{Field, FieldEvent};
use gpui::{App, AppContext as _, Context, Entity, SharedString, Subscription, Window};
use std::rc::Rc;

/// The fields in order. All but the terms are text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FormField {
    Name,
    Email,
    Password,
    ConfirmPassword,
    Terms,
}

const TEXTS: [FormField; 4] = [
    FormField::Name,
    FormField::Email,
    FormField::Password,
    FormField::ConfirmPassword,
];

pub(super) struct Form {
    pub fields: [Entity<Field>; 4],
    terms: bool,
    /// Which fields may say that they are wrong, because the user has left them.
    pub touched: [bool; 5],
    pub revealed: bool,
    pub rules: Rc<Rules>,
    status: SignUpStatus,
    /// How often it was submitted, so that only the last one sets the status.
    submissions: usize,
    _subscriptions: [Subscription; 4],
}

impl Form {
    pub fn new(values: SignUpValues, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let texts = [
            values.name,
            values.email,
            values.password,
            values.confirm_password,
        ];
        let fields =
            texts.map(|text| cx.new(|cx| Field::new(window, cx).with_text(text.to_string())));
        let subscriptions = TEXTS.map(|which| {
            cx.subscribe_in(
                &fields[which as usize],
                window,
                move |this, field, event, window, cx| match event {
                    FieldEvent::Change => {
                        let text = field.read(cx).text().to_owned().into();
                        let mut values = this.values(cx);
                        *text_of(&mut values, which) = text;
                        this.change(values, window, cx);
                    }
                    FieldEvent::Blur => {
                        this.touched[which as usize] = true;
                        cx.notify();
                    }
                    FieldEvent::Submit => {
                        let form = cx.entity();
                        window.defer(cx, move |window, cx| submit(&form, window, cx));
                    }
                    FieldEvent::Focus => {}
                },
            )
        });
        Self {
            fields,
            terms: values.terms,
            touched: [false; 5],
            revealed: false,
            rules: Rc::default(),
            status: SignUpStatus::Idle,
            submissions: 0,
            _subscriptions: subscriptions,
        }
    }

    pub fn values(&self, cx: &App) -> SignUpValues {
        if let Some(values) = &self.rules.values {
            return values.clone();
        }
        let [name, email, password, confirm_password] = self
            .fields
            .each_ref()
            .map(|field| SharedString::from(field.read(cx).text().to_owned()));
        SignUpValues {
            name,
            email,
            password,
            confirm_password,
            terms: self.terms,
        }
    }

    pub fn status(&self) -> SignUpStatus {
        self.rules.status.unwrap_or(self.status)
    }

    pub fn accept(&mut self, terms: bool, window: &mut Window, cx: &mut Context<Self>) {
        let mut values = self.values(cx);
        values.terms = terms;
        self.touched[FormField::Terms as usize] = true;
        self.change(values, window, cx);
    }

    fn change(&mut self, values: SignUpValues, window: &mut Window, cx: &mut Context<Self>) {
        self.terms = values.terms;
        // Whatever became of the last try, the form is being filled in again.
        if self.rules.values.is_none() && self.status != SignUpStatus::Loading {
            self.status = SignUpStatus::Idle;
        }
        if let Some(handler) = self.rules.clone().on_values_change.as_ref() {
            handler(&values, window, cx);
        }
        cx.notify();
    }
}

fn text_of(values: &mut SignUpValues, field: FormField) -> &mut SharedString {
    match field {
        FormField::Name => &mut values.name,
        FormField::Email => &mut values.email,
        FormField::Password => &mut values.password,
        // The terms aren't text and never get here.
        FormField::ConfirmPassword | FormField::Terms => &mut values.confirm_password,
    }
}

/// Submits what is in the form, or shows everything that is wrong with it.
pub(super) fn submit(form: &Entity<Form>, window: &mut Window, cx: &mut App) {
    let (values, rules, busy) = form.update(cx, |form, cx| {
        form.touched = [true; 5];
        cx.notify();
        let busy = form.status() == SignUpStatus::Loading;
        (form.values(cx), form.rules.clone(), busy)
    });
    let Some(on_submit) = &rules.on_submit else {
        return;
    };
    if busy || !rules.errors(&values).is_empty() {
        return;
    }
    let nth = form.update(cx, |form, cx| {
        // A field that gets blocked loses the focus, as in a browser.
        if form
            .fields
            .iter()
            .any(|field| field.read(cx).is_focused(window))
        {
            window.blur(cx);
        }
        form.status = SignUpStatus::Loading;
        form.submissions += 1;
        form.submissions
    });
    let task = on_submit(&values, window, cx);
    form.update(cx, |_, cx| {
        cx.spawn(async move |form, cx| {
            let worked = task.await;
            // The form may be gone by now.
            let _ = form.update(cx, |form, cx| {
                if form.submissions == nth {
                    form.status = if worked {
                        SignUpStatus::Success
                    } else {
                        SignUpStatus::Error
                    };
                    cx.notify();
                }
            });
        })
        .detach();
    });
}

//! What a sign-up form says and accepts.

use gpui::SharedString;

/// What is in the fields of a [`SignUpForm`](super::SignUpForm).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SignUpValues {
    /// The person's name. By default it must not be blank.
    pub name: SharedString,
    /// The email address. By default it needs the shape `a@b.c`.
    pub email: SharedString,
    /// The password as it was typed. By default it needs 8 characters.
    pub password: SharedString,
    /// The password typed a second time. By default it has to be the same as `password`.
    pub confirm_password: SharedString,
    /// Whether the terms are accepted.
    pub terms: bool,
}

/// What is wrong with each field of a [`SignUpForm`](super::SignUpForm), if anything.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SignUpErrors {
    /// Shown under the name once the user has left that field or tried to submit. `None` if it is
    /// right.
    pub name: Option<SharedString>,
    /// Shown under the email address once the user has left that field or tried to submit. `None`
    /// if it is right.
    pub email: Option<SharedString>,
    /// Shown under the password once the user has left that field or tried to submit. `None` if it
    /// is right.
    pub password: Option<SharedString>,
    /// Shown under the second password once the user has left that field or tried to submit. `None`
    /// if it is right.
    pub confirm_password: Option<SharedString>,
    /// Shown under the checkbox once the user has pressed it or tried to submit. `None` if it is
    /// right.
    pub terms: Option<SharedString>,
}

impl SignUpErrors {
    /// Says what is wrong with the name, which stops the form from being submitted.
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Says what is wrong with the email address, which stops the form from being submitted.
    pub fn email(mut self, email: impl Into<SharedString>) -> Self {
        self.email = Some(email.into());
        self
    }

    /// Says what is wrong with the password, which stops the form from being submitted.
    pub fn password(mut self, password: impl Into<SharedString>) -> Self {
        self.password = Some(password.into());
        self
    }

    /// Says what is wrong with the second password, which stops the form from being submitted.
    pub fn confirm_password(mut self, confirm_password: impl Into<SharedString>) -> Self {
        self.confirm_password = Some(confirm_password.into());
        self
    }

    /// Says what is wrong with the terms, which stops the form from being submitted.
    pub fn terms(mut self, terms: impl Into<SharedString>) -> Self {
        self.terms = Some(terms.into());
        self
    }

    /// Whether no field is wrong, so that the form can be submitted.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

macro_rules! labels {
    ($($name:ident: $text:literal,)*) => {
        /// Every text of a [`SignUpForm`](super::SignUpForm). `{count}` stands for the shortest
        /// length of a password and `{level}` for one of the `strength_*` texts.
        ///
        /// ```
        /// # use beui::signup_form::SignUpLabels;
        /// SignUpLabels {
        ///     submit: "Join".into(),
        ///     ..Default::default()
        /// };
        /// ```
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct SignUpLabels {
            $(#[doc = concat!("\"", $text, "\" by default.")] pub $name: SharedString,)*
        }

        impl Default for SignUpLabels {
            fn default() -> Self {
                Self { $($name: $text.into(),)* }
            }
        }
    };
}
labels! {
    title: "Create your account",
    description: "Start building in under a minute.",
    submit: "Create account",
    submitting: "Creating account",
    submitted: "Account created",
    retry: "Try again",
    name_label: "Name",
    name_placeholder: "Ada Lovelace",
    email_label: "Email",
    email_placeholder: "you@example.com",
    password_label: "Password",
    password_placeholder: "At least {count} characters",
    show_password: "Show password",
    hide_password: "Hide password",
    confirm_password_label: "Confirm password",
    confirm_password_placeholder: "Re-enter your password",
    terms: "I agree to the Terms and Privacy Policy",
    strength: "Password strength: {level}",
    strength_too_short: "Too short",
    strength_weak: "Weak",
    strength_fair: "Fair",
    strength_good: "Good",
    strength_strong: "Strong",
    name_required: "Enter your name.",
    email_required: "Enter your email.",
    email_invalid: "That doesn't look like an email address.",
    password_required: "Choose a password.",
    password_too_short: "Use at least {count} characters.",
    confirm_password_required: "Confirm your password.",
    password_mismatch: "Passwords don't match.",
    terms_required: "Accept the terms to continue.",
}

const MIN_PASSWORD_LENGTH: usize = 8;

/// Fills in `{count}`.
pub(super) fn counted(label: &SharedString) -> SharedString {
    label
        .replace("{count}", &MIN_PASSWORD_LENGTH.to_string())
        .into()
}

impl SignUpLabels {
    pub(super) fn strength(&self, score: usize) -> SharedString {
        let level = match score {
            0 => &self.strength_too_short,
            1 => &self.strength_weak,
            2 => &self.strength_fair,
            3 => &self.strength_good,
            _ => &self.strength_strong,
        };
        self.strength.replace("{level}", level).into()
    }
}

/// How strong a password is, from 0 for too short to 4.
///
/// Length counts most, as NIST SP 800-63B advises. More kinds of characters only help a little and
/// can't rescue a short password. This is feedback for the user, not an estimate of entropy, so
/// also check passwords against a list of leaked ones on your server.
pub fn password_strength(password: &str) -> usize {
    let length = password.chars().count();
    if length < MIN_PASSWORD_LENGTH {
        return 0;
    }
    let kinds: [fn(char) -> bool; 4] = [
        |c| c.is_ascii_lowercase(),
        |c| c.is_ascii_uppercase(),
        |c| c.is_ascii_digit(),
        |c| !c.is_ascii_alphanumeric(),
    ];
    let kinds = kinds
        .iter()
        .filter(|kind| password.chars().any(kind))
        .count();
    let score = 1 + usize::from(length >= 12) + usize::from(length >= 16) + usize::from(kinds >= 3);
    score.min(4)
}

/// Whether `text` has the shape `a@b.c`. It is permissive on purpose, since stricter rules reject
/// addresses that work: only a mail that arrives proves one.
fn is_email(text: &str) -> bool {
    let Some((local, domain)) = text.split_once('@') else {
        return false;
    };
    let dotted = domain
        .char_indices()
        .any(|(at, c)| c == '.' && at > 0 && at + 1 < domain.len());
    !local.is_empty() && dotted && !domain.contains('@') && !text.contains(char::is_whitespace)
}

/// The rules of a form without its own.
pub(super) fn validate(values: &SignUpValues, labels: &SignUpLabels) -> SignUpErrors {
    let SignUpValues {
        name,
        email,
        password,
        confirm_password,
        terms,
    } = values;
    let short = password.chars().count() < MIN_PASSWORD_LENGTH;
    let first = |rules: [(bool, &SharedString); 2]| {
        let broken = rules.into_iter().find(|(broken, _)| *broken);
        broken.map(|(_, message)| counted(message))
    };
    SignUpErrors {
        name: name.trim().is_empty().then(|| labels.name_required.clone()),
        email: first([
            (email.trim().is_empty(), &labels.email_required),
            (!is_email(email), &labels.email_invalid),
        ]),
        password: first([
            (password.is_empty(), &labels.password_required),
            (short, &labels.password_too_short),
        ]),
        confirm_password: first([
            (
                confirm_password.is_empty(),
                &labels.confirm_password_required,
            ),
            (confirm_password != password, &labels.password_mismatch),
        ]),
        terms: (!terms).then(|| labels.terms_required.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn length_makes_a_password_strong() {
        for (password, score) in [
            ("", 0),
            ("Aa1!Aa1", 0),
            ("password", 1),
            ("Passw0rd", 2),
            ("correct hors", 2),
            ("Correct hors", 3),
            ("correcthorsebatt", 3),
            ("Correct horse battery", 4),
            ("pässwörd", 1),
        ] {
            assert_eq!(password_strength(password), score, "{password}");
        }
    }

    #[test]
    fn addresses() {
        for good in ["a@b.c", "taken@example.com", "x+y@sub.example.co", "é@ü.de"] {
            assert!(is_email(good), "{good}");
        }
        for bad in [
            "", "a", "a@b", "@b.c", "a@.c", "a@b.", "a@b@c.d", "a b@c.d", "a@b.c ",
        ] {
            assert!(!is_email(bad), "{bad}");
        }
    }

    #[test]
    fn each_field_says_what_is_wrong_first() {
        let labels = SignUpLabels::default();
        let errors = validate(&SignUpValues::default(), &labels);
        assert_eq!(errors.email, Some("Enter your email.".into()));
        assert_eq!(errors.password, Some("Choose a password.".into()));
        let mut values = SignUpValues {
            name: " ".into(),
            email: "ada".into(),
            password: "short".into(),
            confirm_password: "other".into(),
            terms: true,
        };
        let errors = validate(&values, &labels);
        assert_eq!(errors.name, Some("Enter your name.".into()));
        assert_eq!(errors.password, Some("Use at least 8 characters.".into()));
        assert_eq!(
            errors.confirm_password,
            Some("Passwords don't match.".into())
        );
        assert_eq!(errors.terms, None);
        values = SignUpValues {
            name: "Ada".into(),
            email: "ada@b.co".into(),
            password: "long enough".into(),
            confirm_password: "long enough".into(),
            terms: true,
        };
        assert!(validate(&values, &labels).is_empty());
    }
}

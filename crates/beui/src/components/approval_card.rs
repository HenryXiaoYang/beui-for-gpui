//! Approval Card.

mod flow;
mod form;
#[cfg(test)]
mod tests;

use crate::prelude::*;
use flow::{Card, Flow};
use std::{collections::BTreeMap, rc::Rc};

/// Where a decision stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ApprovalStatus {
    /// Waits for an answer.
    #[default]
    Pending,
    /// The answer is on its way. The form shows, but takes no input.
    Submitting,
    /// Settled, with a green badge and a check mark.
    Approved,
    /// Settled, with a red badge and a cross.
    Rejected,
    /// Settled, with an amber badge and a check mark.
    ChangesRequested,
    /// Settled, with a green badge that says "Response submitted" and a check mark.
    Answered,
}

impl ApprovalStatus {
    /// Whether the form shows.
    fn interactive(self) -> bool {
        matches!(self, Self::Pending | Self::Submitting)
    }
}

/// A choice of an [`ApprovalQuestion`].
#[derive(Clone, Debug, PartialEq)]
pub struct ApprovalOption {
    value: SharedString,
    label: SharedString,
    description: Option<SharedString>,
    disabled: bool,
}

impl ApprovalOption {
    /// `value` is what the answer holds when this is picked.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
            disabled: false,
        }
    }

    /// Supporting text under the label.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Stops the option from being picked.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// A step of an [`ApprovalCard`].
#[derive(Clone, Debug, PartialEq)]
pub struct ApprovalQuestion {
    id: SharedString,
    title: SharedString,
    description: Option<SharedString>,
    options: Vec<ApprovalOption>,
    multiple: bool,
    auto_advance: bool,
    custom: bool,
    custom_placeholder: Option<SharedString>,
}

impl ApprovalQuestion {
    /// The answer is stored under `id`. The title is the card's heading on this step.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            options: Vec::new(),
            multiple: false,
            auto_advance: true,
            custom: false,
            custom_placeholder: None,
        }
    }

    /// Muted text between the title and the options.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Adds one choice, as [`options`](Self::options) does for several.
    pub fn option(self, option: ApprovalOption) -> Self {
        self.options([option])
    }

    /// Adds choices, of which one can be picked unless it takes [`multiple`](Self::multiple). A
    /// question without any needs [`allow_custom`](Self::allow_custom), or it can't be answered.
    pub fn options(mut self, options: impl IntoIterator<Item = ApprovalOption>) -> Self {
        self.options.extend(options);
        self
    }

    /// Takes any number of options, shown as checkboxes, instead of one.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Whether picking the one option goes on to the next question, which it does by default.
    pub fn auto_advance(mut self, advance: bool) -> Self {
        self.auto_advance = advance;
        self
    }

    /// Adds a text field for an answer in the reader's own words. Unless the question takes
    /// [`multiple`](Self::multiple), typing takes back the pick, and picking empties the field.
    pub fn allow_custom(mut self, custom: bool) -> Self {
        self.custom = custom;
        self
    }

    /// What the text field says while it is empty.
    pub fn custom_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.custom_placeholder = Some(placeholder.into());
        self
    }
}

/// What was answered to one question.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ApprovalAnswer {
    /// The values of the picked options.
    pub selected: Vec<SharedString>,
    /// What was typed.
    pub custom: SharedString,
}

impl ApprovalAnswer {
    /// The values of the picked options.
    pub fn new(selected: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        Self {
            selected: selected.into_iter().map(Into::into).collect(),
            custom: SharedString::default(),
        }
    }

    /// Adds what was typed.
    pub fn custom(mut self, text: impl Into<SharedString>) -> Self {
        self.custom = text.into();
        self
    }

    fn given(&self) -> bool {
        !self.selected.is_empty() || !self.custom.trim().is_empty()
    }
}

/// Answers by the id of their question.
pub type ApprovalAnswers = BTreeMap<SharedString, ApprovalAnswer>;

/// The card's own texts, for translation.
#[derive(Clone, Debug, PartialEq)]
pub struct ApprovalCardLabels {
    /// Heading of a card that has neither a title nor questions, "Approval required" by default.
    pub title: SharedString,
    /// Text of the button that approves, "Approve" by default.
    pub approve: SharedString,
    /// Text of the button that submits the last question, "Submit response" by default.
    pub submit: SharedString,
    /// Text of the button from `on_request_changes`, "Request changes" by default.
    pub request_changes: SharedString,
    /// Text of the button from `on_reject`, "Reject" by default.
    pub reject: SharedString,
    /// Name and tooltip of the cross from `on_dismiss`, "Dismiss" by default.
    pub dismiss: SharedString,
    /// Name and tooltip of the arrow back, "Previous question" by default.
    pub previous_question: SharedString,
    /// Name and tooltip of the arrow forward, "Next question" by default.
    pub next_question: SharedString,
    /// Shown in an empty text field, "Add another response…" by default. A question can have its
    /// own.
    pub custom_placeholder: SharedString,
    /// Read out for the row of dots, "Question {current} of {total}" by default.
    pub question_progress: SharedString,
    /// Count at the top of a card with more than one question, "{current}/{total}" by default.
    pub step_count: SharedString,
    /// Badge of a card without questions while it waits, "Input required" by default.
    pub input_required: SharedString,
    /// Badge of a card without questions while the answer is on its way, "Submitting" by default.
    pub submitting: SharedString,
    /// Badge of an approved card, and its text unless it has a `result`, "Approved" by default.
    pub approved: SharedString,
    /// Badge of a rejected card, and its text unless it has a `result`, "Rejected" by default.
    pub rejected: SharedString,
    /// Badge once changes are requested, and the text without a `result`, "Changes requested" by
    /// default.
    pub changes_requested: SharedString,
    /// Badge once questions are answered, and the text without a `result`, "Response submitted" by
    /// default.
    pub answered: SharedString,
}

impl Default for ApprovalCardLabels {
    fn default() -> Self {
        Self {
            title: "Approval required".into(),
            approve: "Approve".into(),
            submit: "Submit response".into(),
            request_changes: "Request changes".into(),
            reject: "Reject".into(),
            dismiss: "Dismiss".into(),
            previous_question: "Previous question".into(),
            next_question: "Next question".into(),
            custom_placeholder: "Add another response…".into(),
            question_progress: "Question {current} of {total}".into(),
            step_count: "{current}/{total}".into(),
            input_required: "Input required".into(),
            submitting: "Submitting".into(),
            approved: "Approved".into(),
            rejected: "Rejected".into(),
            changes_requested: "Changes requested".into(),
            answered: "Response submitted".into(),
        }
    }
}

impl ApprovalCardLabels {
    fn status(&self, status: ApprovalStatus) -> SharedString {
        match status {
            ApprovalStatus::Pending => &self.input_required,
            ApprovalStatus::Submitting => &self.submitting,
            ApprovalStatus::Approved => &self.approved,
            ApprovalStatus::Rejected => &self.rejected,
            ApprovalStatus::ChangesRequested => &self.changes_requested,
            ApprovalStatus::Answered => &self.answered,
        }
        .clone()
    }
}

fn counted(template: &str, step: usize, total: usize) -> SharedString {
    template
        .replace("{current}", &(step + 1).to_string())
        .replace("{total}", &total.to_string())
        .into()
}

type OnAction = Rc<dyn Fn(&mut Window, &mut App)>;
type OnAnswers = Rc<dyn Fn(&ApprovalAnswers, &mut Window, &mut App)>;
type OnStep = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Where an agent waits for a person: to approve something, or to answer questions one step at a
/// time. Once the caller sets a settled [`status`](Self::status), the form folds away and the
/// result takes its place.
///
/// Children go between the description and the buttons of a card without questions. `Styled`
/// applies to the card.
///
/// ```
/// # use beui::{approval_card::*, prelude::*};
/// ApprovalCard::new("deploy")
///     .title("Deploy to production?")
///     .on_approve(|_, _| println!("go"))
///     .on_reject(|_, _| println!("stop"));
///
/// ApprovalCard::new("setup")
///     .questions([
///         ApprovalQuestion::new("size", "How large should it be?")
///             .options([ApprovalOption::new("s", "Small"), ApprovalOption::new("l", "Large")]),
///         ApprovalQuestion::new("notes", "Anything else?").allow_custom(true),
///     ])
///     .on_submit(|answers, _, _| println!("{:?}", answers["size"].selected));
/// ```
#[derive(IntoElement)]
pub struct ApprovalCard {
    id: ElementId,
    title: Option<SharedString>,
    description: Option<SharedString>,
    children: Vec<AnyElement>,
    questions: Vec<ApprovalQuestion>,
    status: ApprovalStatus,
    answers: Option<ApprovalAnswers>,
    default_answers: ApprovalAnswers,
    on_answers_change: Option<OnAnswers>,
    step: Option<usize>,
    default_step: usize,
    on_step_change: Option<OnStep>,
    on_submit: Option<OnAnswers>,
    on_approve: Option<OnAction>,
    on_reject: Option<OnAction>,
    on_request_changes: Option<OnAction>,
    on_dismiss: Option<OnAction>,
    result: Option<SharedString>,
    labels: ApprovalCardLabels,
    style: StyleRefinement,
}

impl ApprovalCard {
    /// Starts with the heading "Approval required" and a button to approve. `id` must be unique
    /// among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            title: None,
            description: None,
            children: Vec::new(),
            questions: Vec::new(),
            status: ApprovalStatus::default(),
            answers: None,
            default_answers: ApprovalAnswers::new(),
            on_answers_change: None,
            step: None,
            default_step: 0,
            on_step_change: None,
            on_submit: None,
            on_approve: None,
            on_reject: None,
            on_request_changes: None,
            on_dismiss: None,
            result: None,
            labels: ApprovalCardLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// The heading of a card without questions.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Text under the heading of a card without questions.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Adds one question, as [`questions`](Self::questions) does for several.
    pub fn question(self, question: ApprovalQuestion) -> Self {
        self.questions([question])
    }

    /// Questions to answer, in place of the buttons to approve and reject. Their ids must be
    /// unique.
    pub fn questions(mut self, questions: impl IntoIterator<Item = ApprovalQuestion>) -> Self {
        self.questions.extend(questions);
        self
    }

    /// Where the decision stands, [`ApprovalStatus::Pending`] by default. The buttons don't change
    /// it: set it yourself after their handlers have run.
    pub fn status(mut self, status: ApprovalStatus) -> Self {
        self.status = status;
        self
    }

    /// All answers, for controlled use.
    pub fn answers(mut self, answers: ApprovalAnswers) -> Self {
        self.answers = Some(answers);
        self
    }

    /// The answers it starts with when they aren't controlled.
    pub fn default_answers(mut self, answers: ApprovalAnswers) -> Self {
        self.default_answers = answers;
        self
    }

    /// Called with all answers when one changes.
    pub fn on_answers_change(
        mut self,
        handler: impl Fn(&ApprovalAnswers, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_answers_change = Some(Rc::new(handler));
        self
    }

    /// The index of the question to show, for controlled use.
    pub fn step(mut self, step: usize) -> Self {
        self.step = Some(step);
        self
    }

    /// The question it starts with when that isn't controlled.
    pub fn default_step(mut self, step: usize) -> Self {
        self.default_step = step;
        self
    }

    /// Called with the index of the next question to show.
    pub fn on_step_change(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_step_change = Some(Rc::new(handler));
        self
    }

    /// Called with all answers when the last question is submitted.
    pub fn on_submit(
        mut self,
        handler: impl Fn(&ApprovalAnswers, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_submit = Some(Rc::new(handler));
        self
    }

    /// Called when Approve is pressed. The button shows without this too, but not in a card with
    /// questions.
    pub fn on_approve(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_approve = Some(Rc::new(handler));
        self
    }

    /// Adds a button to reject.
    pub fn on_reject(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_reject = Some(Rc::new(handler));
        self
    }

    /// Adds a button to ask for changes.
    pub fn on_request_changes(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_request_changes = Some(Rc::new(handler));
        self
    }

    /// Adds a button that closes the card, which is up to the handler.
    pub fn on_dismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }

    /// The text of the button that approves.
    pub fn approve_label(mut self, label: impl Into<SharedString>) -> Self {
        self.labels.approve = label.into();
        self
    }

    /// The text of the button that submits the last question.
    pub fn submit_label(mut self, label: impl Into<SharedString>) -> Self {
        self.labels.submit = label.into();
        self
    }

    /// What takes the place of the form once the card is settled, instead of the status.
    pub fn result(mut self, result: impl Into<SharedString>) -> Self {
        self.result = Some(result.into());
        self
    }

    /// Replaces the card's own texts, which are in English. It also undoes an earlier
    /// [`approve_label`](Self::approve_label) or [`submit_label`](Self::submit_label).
    pub fn labels(mut self, labels: ApprovalCardLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl ParentElement for ApprovalCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for ApprovalCard {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ApprovalCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        window.with_id(self.id.clone(), |window| {
            let card = Card {
                questions: self.questions,
                status: self.status,
                step: self.step,
                on_answers_change: self.on_answers_change,
                on_step_change: self.on_step_change,
                on_submit: self.on_submit,
            };
            let start = (self.default_answers, self.default_step);
            let flow = Flow::resolve(card, self.answers, start, window, cx);
            let face = form::Face {
                title: self.title,
                description: self.description,
                children: self.children,
                on_approve: self.on_approve,
                on_reject: self.on_reject,
                on_request_changes: self.on_request_changes,
                on_dismiss: self.on_dismiss,
                result: self.result,
                labels: self.labels,
                flow,
            };
            let content = face.render(window, cx);
            let mut frame = crate::shared::agent::ResizeFrame::new(self.id, content).w_full();
            frame.style().refine(&self.style);
            frame
        })
    }
}

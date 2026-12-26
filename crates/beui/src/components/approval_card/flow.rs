//! Which question is shown, and what has been answered.

use super::{ApprovalAnswer, ApprovalAnswers, ApprovalQuestion, ApprovalStatus, OnAnswers, OnStep};
use crate::{prelude::*, shared::agent::use_lasting_state};
use gpui::{Entity, Task};
use std::{rc::Rc, time::Duration};

/// How long a picked option shows before the next question comes.
const ADVANCE: Duration = Duration::from_millis(240);

/// What the caller says about the questions.
pub(super) struct Card {
    pub questions: Vec<ApprovalQuestion>,
    pub status: ApprovalStatus,
    /// `None` when the card keeps it.
    pub step: Option<usize>,
    pub on_answers_change: Option<OnAnswers>,
    pub on_step_change: Option<OnStep>,
    pub on_submit: Option<OnAnswers>,
}

pub(super) struct State {
    /// From the latest render, so that a click before the next one and the timer go by what is
    /// true by then.
    card: Rc<Card>,
    answers: ApprovalAnswers,
    step: usize,
    /// Which way the last step went, 1 for forward and -1 for back.
    direction: f32,
    advance: Option<Task<()>>,
}

#[derive(Clone)]
pub(super) struct Flow(Entity<State>);

impl Flow {
    pub(super) fn resolve(
        card: Card,
        answers: Option<ApprovalAnswers>,
        (default_answers, default_step): (ApprovalAnswers, usize),
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let card = Rc::new(card);
        let state = use_lasting_state("flow", window, cx, |_, _| State {
            card: card.clone(),
            answers: default_answers,
            step: default_step,
            direction: 1.,
            advance: None,
        });
        state.update(cx, |state, _| {
            state.card = card;
            if let Some(answers) = answers {
                state.answers = answers;
            }
        });
        Self(state)
    }

    pub(super) fn card(&self, cx: &App) -> Rc<Card> {
        self.0.read(cx).card.clone()
    }

    pub(super) fn direction(&self, cx: &App) -> f32 {
        self.0.read(cx).direction
    }

    pub(super) fn step(&self, cx: &App) -> usize {
        let state = self.0.read(cx);
        let last = state.card.questions.len().saturating_sub(1);
        state.card.step.unwrap_or(state.step).min(last)
    }

    pub(super) fn answer_to(&self, question: &str, cx: &App) -> ApprovalAnswer {
        let answers = &self.0.read(cx).answers;
        answers.get(question).cloned().unwrap_or_default()
    }

    pub(super) fn answer(
        &self,
        question: &ApprovalQuestion,
        answer: ApprovalAnswer,
        window: &mut Window,
        cx: &mut App,
    ) {
        let answers = self.0.update(cx, |state, cx| {
            state.answers.insert(question.id.clone(), answer);
            cx.notify();
            state.answers.clone()
        });
        if let Some(on_change) = &self.card(cx).on_answers_change {
            on_change(&answers, window, cx);
        }
    }

    pub(super) fn go(&self, step: usize, window: &mut Window, cx: &mut App) {
        let now = self.step(cx);
        let card = self.card(cx);
        self.0.update(cx, |state, cx| {
            state.advance = None;
            state.direction = if step < now { -1. } else { 1. };
            if card.step.is_none() {
                state.step = step;
            }
            cx.notify();
        });
        if let Some(on_change) = &card.on_step_change {
            on_change(step, window, cx);
        }
    }

    /// Goes to the next question, or submits the last.
    pub(super) fn go_on(&self, window: &mut Window, cx: &mut App) {
        let (step, card) = (self.step(cx), self.card(cx));
        if step + 1 < card.questions.len() {
            self.go(step + 1, window, cx);
        } else if let Some(on_submit) = &card.on_submit {
            let answers = self.0.read(cx).answers.clone();
            on_submit(&answers, window, cx);
        }
    }

    /// The question shown now, if a pick answers it and another one follows.
    fn advances(&self, cx: &App) -> Option<SharedString> {
        let (step, card) = (self.step(cx), self.card(cx));
        let question = card.questions.get(step)?;
        let advances = question.auto_advance
            && !question.multiple
            && step + 1 < card.questions.len()
            && card.status == ApprovalStatus::Pending;
        advances.then(|| question.id.clone())
    }

    /// Goes on in a moment, unless something else happens until then.
    pub(super) fn picked(&self, window: &mut Window, cx: &mut App) {
        let Some(question) = self.advances(cx) else {
            return;
        };
        let weak = self.0.downgrade();
        let advance = window.spawn(cx, async move |cx| {
            cx.background_executor().timer(ADVANCE).await;
            cx.update(|window, cx| {
                let Some(flow) = weak.upgrade().map(Self) else {
                    return;
                };
                if flow.advances(cx) == Some(question) {
                    flow.go(flow.step(cx) + 1, window, cx);
                }
            })
            .ok();
        });
        self.0.update(cx, |state, _| state.advance = Some(advance));
    }
}

//! The game: bets, rounds and the reel's way from one to the next.

use super::{
    GetResult, OnNumber, SlideGameLabels, format_multiplier,
    reel::{Leg, Reel},
};
use crate::{
    field::{Field, FieldEvent},
    format::{round, to_fixed},
    prelude::*,
    shared::{
        casino::{PRESS_GUARD, answered, fill, floor2, format_short, history::Entry, sounds},
        tick,
    },
};
use gpui::{Entity, Subscription, Task};
use std::rc::Rc;

/// A result from one draw of chance, from 0 up to 1: the reel reaches `m` or more with a
/// probability of `(1 - house_edge) / m`, floored to two decimals and at most 1,000,000.
///
/// ```
/// # use beui::slide_game::slide_result;
/// assert_eq!(slide_result(0.5, 0.01), 1.98);
/// ```
pub fn slide_result(draw: f64, house_edge: f64) -> f64 {
    let edge = house_edge.clamp(0., 1.);
    ((100. * (1. - edge) / (1. - draw)).floor() / 100.).clamp(1., 1_000_000.)
}

/// Results never land below 1, so a lower target would always win and pay nothing.
pub(super) const MIN_TARGET: f64 = 1.01;
/// Where doubling the bet stops.
pub(super) const MAX_BET: f64 = 1_000_000_000.;
pub(super) const HISTORY: usize = 12;
/// Seconds the landed card takes to click into the centre.
pub(super) const DETENT_SECONDS: f32 = 0.35;
/// The least time between two ticks, so that the opening rush whirrs.
pub(super) const TICK_GAP: f64 = 0.04;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Phase {
    Idle,
    Starting,
    Sliding,
    Settled,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Round {
    pub id: usize,
    pub result: f64,
    pub target: f64,
    pub bet: f64,
}

impl Round {
    pub(super) fn won(self) -> bool {
        self.result >= self.target
    }
}

pub(super) struct State {
    pub target: f64,
    pub sound: bool,
    /// What the player typed, such as "1." halfway through.
    pub draft: Entity<Field>,
    pub on_bet_change: Option<OnNumber>,
    pub phase: Phase,
    pub round: Option<Round>,
    pub rounds: usize,
    pub ended: f64,
    pub settled: f64,
    pub last_tick: f64,
    pub history: Vec<Entry>,
    pub announcement: SharedString,
    pub reel: Reel,
    /// The result on its way.
    pub pending: Option<Task<()>>,
    _typing: Subscription,
}

impl State {
    pub(super) fn new(
        target: f64,
        bet: f64,
        sound: bool,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) -> Self {
        let draft = cx.new(|cx| Field::new(window, cx).with_text(bet.to_string()));
        let typing = cx.subscribe_in(&draft, window, |this, draft, event, window, cx| {
            if let (FieldEvent::Change, Some(on_change)) = (event, this.on_bet_change.clone()) {
                let bet = parse_bet(draft.read(cx).text());
                on_change(bet, window, cx);
            }
            cx.notify();
        });
        Self {
            target,
            sound,
            draft,
            on_bet_change: None,
            phase: Phase::Idle,
            round: None,
            rounds: 0,
            ended: f64::NEG_INFINITY,
            settled: 0.,
            last_tick: f64::NEG_INFINITY,
            history: Vec::new(),
            announcement: SharedString::default(),
            reel: Reel::new(),
            pending: None,
            _typing: typing,
        }
    }

    fn slide(&mut self, round: Round, labels: &SlideGameLabels, cx: &App) {
        self.rounds += 1;
        let round = Round {
            id: self.rounds,
            result: settle(round.result),
            ..round
        };
        self.round = Some(round);
        self.phase = Phase::Sliding;
        let target = format_short(round.target);
        self.announcement = fill(&labels.announce_sliding, &[("target", &target)]);
        let (now, reduce) = (motion::now(cx), motion::reduced_motion(cx));
        self.reel.spin(round.id, round.result, now, reduce);
    }
}

/// The amount in what was typed, as JavaScript's `parseFloat` finds it, or 0.
pub(super) fn parse_bet(text: &str) -> f64 {
    let text = text.trim_start();
    let end = text
        .find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E')))
        .unwrap_or(text.len());
    (1..=end)
        .rev()
        .find_map(|len| text[..len].parse::<f64>().ok())
        .filter(|bet| bet.is_finite() && *bet > 0.)
        .unwrap_or(0.)
}

/// What a round plays with in place of a result: at least 1, with two decimals.
pub(super) fn settle(result: f64) -> f64 {
    if result.is_finite() {
        floor2(result).max(1.)
    } else {
        1.
    }
}

/// What playing needs to know.
#[derive(Clone)]
pub(super) struct Game {
    pub state: Entity<State>,
    pub labels: Rc<SlideGameLabels>,
    pub get_result: Option<GetResult>,
    pub target: f64,
    pub bet: f64,
}

impl Game {
    /// The next round, without its result.
    fn round(&self) -> Round {
        Round {
            id: 0,
            result: 1.,
            target: self.target,
            bet: self.bet,
        }
    }

    pub(super) fn play(&self, window: &mut Window, cx: &mut App) {
        let now = motion::now(cx);
        let (phase, ended) = {
            let state = self.state.read(cx);
            (state.phase, state.ended)
        };
        let busy = matches!(phase, Phase::Starting | Phase::Sliding);
        if busy || self.bet <= 0. || now - ended < PRESS_GUARD {
            return;
        }
        self.state.update(cx, |state, cx| {
            state.phase = Phase::Starting;
            state.announcement = SharedString::default();
            cx.notify();
        });
        let Some(get_result) = &self.get_result else {
            let result = slide_result(crate::env::random(cx).into(), 0.01);
            let round = Round {
                result,
                ..self.round()
            };
            return self
                .state
                .update(cx, |state, cx| state.slide(round, &self.labels, cx));
        };
        let request = get_result(window, cx);
        let round = self.round();
        let labels = self.labels.clone();
        let pending = answered(request, &self.state, cx, move |state, result, cx| {
            state.update(cx, |state, cx| {
                match result {
                    Ok(result) => state.slide(Round { result, ..round }, &labels, cx),
                    Err(_) => {
                        state.phase = phase;
                        state.announcement = labels.announce_failed.clone();
                    }
                }
                cx.notify();
            });
        });
        self.state.update(cx, |state, _| state.pending = pending);
    }

    /// Moves the reel for this frame and returns the round that ended in it.
    pub(super) fn advance(
        &self,
        seconds: f32,
        sound: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Round> {
        let now = motion::now(cx);
        let mut leg = self.state.read(cx).reel.leg;
        let mut position = None;
        if let Leg::Sliding(start) = leg {
            let (x, done) = self.state.read(cx).reel.slide(start, now, seconds);
            position = Some(x);
            if done {
                leg = Leg::Settling(now);
            }
        }
        let mut over = false;
        if let Leg::Settling(start) = leg {
            let reel = &self.state.read(cx).reel;
            let (to, rest, id) = (reel.to, reel.rest, self.state.read(cx).rounds);
            let detent = Transition::spring_for(DETENT_SECONDS, 0.2);
            let x = animated_from(("detent", id), to, rest, detent, window, cx);
            position = Some(x);
            over = (now - start) as f32 >= DETENT_SECONDS || motion::reduced_motion(cx);
            if over {
                position = Some(rest);
                leg = Leg::Still;
            }
        }
        let x = position?;
        window.request_animation_frame();
        let (round, ticks) = self.state.update(cx, |state, _| {
            state.reel.leg = leg;
            let crossed = state.reel.move_to(x);
            let ticks = crossed && sound && now - state.last_tick >= TICK_GAP;
            if ticks {
                state.last_tick = now;
            }
            let round = state.round.filter(|_| over);
            if let Some(round) = round {
                state.ended = now;
                state.settled = now;
                state.phase = Phase::Settled;
                let entry = Entry {
                    id: round.id,
                    value: round.result,
                };
                state.history.insert(0, entry);
                state.history.truncate(HISTORY);
                let template = if round.won() {
                    &self.labels.announce_win
                } else {
                    &self.labels.announce_loss
                };
                let result = format_multiplier(round.result);
                let target = format_short(round.target);
                let values = [("result", &*result), ("target", &target)];
                state.announcement = fill(template, &values);
            }
            (round, ticks)
        });
        if ticks {
            tick::play(1., cx);
        }
        if sound && round.is_some_and(Round::won) {
            sounds::cash_out(cx);
        }
        round
    }

    pub(super) fn scale_bet(&self, factor: f64, window: &mut Window, cx: &mut App) {
        let next = (round(self.bet * factor * 100.) / 100.).clamp(0.01, MAX_BET);
        let on_change = self.state.update(cx, |state, cx| {
            state
                .draft
                .update(cx, |draft, cx| draft.set_text(to_fixed(next, 2), cx));
            cx.notify();
            state.on_bet_change.clone()
        });
        if let Some(on_change) = on_change {
            on_change(next, window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn results_follow_the_curve() {
        assert_eq!(slide_result(0., 0.), 1.);
        assert_eq!(slide_result(0., 0.01), 1.);
        assert_eq!(slide_result(0.9, 0.), 10.);
        assert_eq!(slide_result(1., 0.01), 1_000_000.);
        assert_eq!(settle(2.349), 2.34);
        assert_eq!(settle(f64::NAN), 1.);
        assert_eq!(settle(-3.), 1.);
    }

    #[test]
    fn bets_are_read_as_far_as_they_are_numbers() {
        assert_eq!(parse_bet("1."), 1.);
        assert_eq!(parse_bet(" 2.5 apples"), 2.5);
        assert_eq!(parse_bet("1.2.3"), 1.2);
        assert_eq!(parse_bet("1e3"), 1000.);
        assert_eq!(parse_bet("3e"), 3.);
        for nothing in ["", "-4", "0", "abc", "inf", "€5", "1e999"] {
            assert_eq!(parse_bet(nothing), 0., "{nothing}");
        }
    }
}

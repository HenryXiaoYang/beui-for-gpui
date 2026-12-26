//! The game every Crash design shares: the clock, the crash point, cashing out, milestones, history,
//! sound and announcements.

use super::{CrashLabels, CrashReveal, Options};
use crate::{
    motion,
    shared::casino::{
        PRESS_GUARD, answered, fill, floor2, format_multiplier, format_short, history::Entry,
        sounds,
    },
};
use gpui::{App, Entity, Global, SharedString, Task, Window};
use std::rc::Rc;

/// The multiplier grows exponentially: 2× after 5.8s, 10× after 19s.
pub(super) const GROWTH: f64 = 0.12;
const MAX_CRASH: f64 = 1_000_000.;
/// The highest multiplier a round can show.
const CEILING: f64 = 1e100;
/// The targets in the menu.
const AUTO_STEPS: [f64; 7] = [1.5, 2., 3., 5., 10., 25., 100.];
/// Seconds that skipping runs the rest of the flight in, at most.
const SKIP_SECONDS: f64 = 0.8;
const HISTORY: usize = 12;

pub(super) fn growth(seconds: f64) -> f64 {
    (GROWTH * seconds).exp()
}

pub(super) fn time_at(multiplier: f64) -> f64 {
    multiplier.ln() / GROWTH
}

/// A crash point from one draw of chance, from 0 up to 1: the round reaches `m` with a probability
/// of `(1 - house_edge) / m`, floored to two decimals and at most 1,000,000. An edge of 0 is a fair
/// game.
///
/// ```
/// # use beui::crash::crash_point;
/// assert_eq!(crash_point(0.5, 0.), 2.);
/// ```
pub fn crash_point(draw: f64, house_edge: f64) -> f64 {
    let edge = house_edge.clamp(0., 1.);
    ((100. * (1. - edge) / (1. - draw)).floor() / 100.).clamp(1., MAX_CRASH)
}

/// A crash point as the game plays it.
fn settle(point: f64) -> f64 {
    if point.is_finite() {
        floor2(point.min(CEILING)).max(1.)
    } else {
        1.
    }
}

/// What is announced while the player is in: 2× to 5×, then 10×, 20×, 50×, 100× and on.
fn milestone(index: usize) -> f64 {
    match index.checked_sub(4) {
        None => index as f64 + 2.,
        Some(late) => [10., 20., 50.][late % 3] * 10f64.powi((late / 3) as i32),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Event {
    /// The player is out, at this multiplier.
    CashedOut(f64),
    /// It stands, because the crash point is known to be above it.
    Paid(f64),
    /// How many milestones have been passed, and the last one.
    Milestone(usize, f64),
}

/// One round in the air.
#[derive(Clone, Debug)]
struct Flight {
    round: u64,
    live: bool,
    t: f64,
    rate: f64,
    /// Infinite while a live round's isn't known.
    crash: f64,
    auto: Option<f64>,
    milestone: usize,
    /// A live cash out waits for the crash point.
    held: bool,
    cashed: Option<f64>,
    /// Seconds into the flight at the cash out.
    cashed_t: Option<f64>,
}

impl Flight {
    fn new(round: u64, live: bool, crash: f64, auto: Option<f64>) -> Self {
        Self {
            round,
            live,
            t: 0.,
            rate: 1.,
            crash,
            auto,
            milestone: 0,
            held: false,
            cashed: None,
            cashed_t: None,
        }
    }

    fn cash_out(&mut self, value: f64, t: f64, events: &mut Vec<Event>) {
        if self.cashed.is_some() {
            return;
        }
        self.cashed = Some(value);
        self.cashed_t = Some(t);
        events.push(Event::CashedOut(value));
        if self.crash.is_finite() {
            events.push(Event::Paid(value));
        } else {
            self.held = true;
        }
    }

    /// Runs the rest of the flight quickly, if it is known where that ends.
    fn skip(&mut self, reduce: bool) {
        if self.crash.is_finite() {
            self.rate = if reduce {
                1e9
            } else {
                ((time_at(self.crash) - self.t) / SKIP_SECONDS).max(1.)
            };
        }
    }

    fn forget_cash_out(&mut self) {
        self.cashed = None;
        self.cashed_t = None;
        self.held = false;
    }

    /// Flies on for `dt` seconds. `reveal` is this round's crash point if the server has told it,
    /// and `live` whether there is a server to wait for. Returns whether the round has crashed.
    fn step(
        &mut self,
        dt: f64,
        reveal: Option<f64>,
        live: bool,
        reduce: bool,
        events: &mut Vec<Event>,
    ) -> bool {
        if self.live && !self.crash.is_finite() {
            if let Some(point) = reveal {
                self.crash = settle(point);
                self.skip(reduce);
                // The crash came before the player's cash out, which never happened then.
                if self.cashed.is_some_and(|cashed| cashed > self.crash) {
                    self.forget_cash_out();
                }
            } else if !live {
                // Nothing can end the round any more, so it ends here.
                self.crash = settle(growth(self.t));
                if self.held {
                    self.forget_cash_out();
                }
            }
        }
        if let (true, true, Some(cashed)) = (self.held, self.crash.is_finite(), self.cashed) {
            self.held = false;
            events.push(Event::Paid(cashed));
        }
        let end = time_at(self.crash);
        self.t = (self.t + dt * self.rate).min(end).min(time_at(CEILING));
        let value = growth(self.t);
        if self.cashed.is_none() {
            // A target at or below the crash point always pays, at the target.
            let paid =
                (self.auto).filter(|auto| *auto <= self.crash && (value >= *auto || self.t >= end));
            if let Some(auto) = paid {
                self.cash_out(auto, time_at(auto), events);
            } else if self.rate == 1. && self.t < end && value >= milestone(self.milestone) {
                // A long frame can cross several; only the last is told.
                while value >= milestone(self.milestone + 1) {
                    self.milestone += 1;
                }
                self.milestone += 1;
                let passed = milestone(self.milestone - 1);
                events.push(Event::Milestone(self.milestone, passed));
            }
        }
        self.t >= end
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Idle,
    Starting,
    Running,
    Crashed,
}

pub(super) struct State {
    phase: Phase,
    /// 0 before the first.
    round: u64,
    flight: Flight,
    crashed_at: Option<f64>,
    /// Milestones passed this round.
    pulse: usize,
    /// The target locked in when the round started.
    round_auto: Option<f64>,
    history: Vec<Entry>,
    announcement: SharedString,
    auto: Option<f64>,
    sound: bool,
    /// When the last frame was, and the last take-off, cash out by hand or crash.
    last: f64,
    pressed: f64,
    pending: Option<Task<()>>,
}

impl State {
    pub(super) fn new(auto: Option<f64>, sound: bool) -> Self {
        Self {
            phase: Phase::Idle,
            round: 0,
            flight: Flight::new(0, false, 1., None),
            crashed_at: None,
            pulse: 0,
            round_auto: None,
            history: Vec::new(),
            announcement: SharedString::default(),
            auto,
            sound,
            last: 0.,
            pressed: f64::NEG_INFINITY,
            pending: None,
        }
    }

    fn fly(&mut self, point: f64, live: bool, auto: Option<f64>, labels: &CrashLabels, cx: &App) {
        self.flight = Flight::new(self.round, live, point, auto);
        self.phase = Phase::Running;
        self.last = motion::now(cx);
        self.announcement = match auto {
            None => labels.announce_started.clone(),
            Some(auto) => {
                let value = format_multiplier(auto);
                fill(&labels.announce_started_auto, &[("multiplier", &value)])
            }
        };
    }
}

/// Counts the rounds of the whole app, so that a crash point meant for one game can't end another's
/// round.
#[derive(Default)]
struct Rounds(u64);

impl Global for Rounds {}

/// A game in one frame.
#[derive(Clone)]
pub(super) struct Game {
    state: Entity<State>,
    options: Rc<Options>,
    pub labels: Rc<CrashLabels>,
    pub reduce: bool,
    pub running: bool,
    pub starting: bool,
    pub crashed: bool,
    /// Crashed with the player still in.
    pub lost: bool,
    /// Seconds into the flight, frozen at the crash.
    pub t: f64,
    pub multiplier: f64,
    pub cashed: Option<f64>,
    pub cashed_t: Option<f64>,
    pub round: u64,
    pub pulse: usize,
    pub history: Vec<Entry>,
    pub announcement: SharedString,
    /// The target ahead of the flight, until it pays.
    pub target: Option<f64>,
    /// Where the last round crashed.
    pub ghost: Option<f64>,
    pub round_auto: Option<f64>,
    pub auto: Option<f64>,
    pub sound: bool,
    /// The rest of the flight runs out quickly, and scenery that streams with it would only flicker.
    pub skipping: bool,
    /// Whether the round's crash point is known.
    known: bool,
    /// Whether the odds are those of the fair built-in crash point.
    pub fair: bool,
}

impl Game {
    /// Moves the game on to this frame.
    pub(super) fn new(
        state: &Entity<State>,
        options: &Rc<Options>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let reduce = motion::reduced_motion(cx);
        let labels = Rc::new(options.labels.clone());
        let sound = options.sound.unwrap_or(state.read(cx).sound);
        if state.read(cx).phase == Phase::Running {
            window.request_animation_frame();
            advance(state, options, &labels, sound, window, cx);
        }
        let state_ = state.read(cx);
        let auto = options.auto(state_.auto);
        let flight = &state_.flight;
        let (running, crashed) = (
            state_.phase == Phase::Running,
            state_.phase == Phase::Crashed,
        );
        let t = match state_.crashed_at {
            Some(point) if crashed => time_at(point),
            _ if running => flight.t,
            _ => 0.,
        };
        let multiplier = match state_.crashed_at {
            Some(point) if crashed => point,
            _ => floor2(growth(t)),
        };
        let shown = running || crashed;
        let cashed = flight.cashed.filter(|_| shown);
        let known = !flight.live || options.reveal(state_.round).is_some();
        Self {
            state: state.clone(),
            options: options.clone(),
            labels,
            reduce,
            running,
            starting: state_.phase == Phase::Starting,
            crashed,
            lost: crashed && cashed.is_none(),
            t,
            multiplier,
            cashed,
            cashed_t: flight.cashed_t.filter(|_| shown),
            round: state_.round,
            pulse: state_.pulse,
            history: state_.history.clone(),
            announcement: state_.announcement.clone(),
            target: match (cashed, crashed, running) {
                (Some(_), _, _) | (_, true, _) => None,
                (_, _, true) => state_.round_auto,
                _ => auto,
            },
            ghost: (state_.history.get(usize::from(crashed))).map(|entry| entry.value),
            round_auto: state_.round_auto,
            auto,
            sound,
            skipping: running && flight.rate > 1.,
            known,
            fair: options.crash_at.is_none() && options.get_crash_point.is_none(),
        }
    }

    /// The server has ended the round, and the display catches up.
    fn overtaken(&self, cx: &App) -> bool {
        self.running && self.state.read(cx).flight.live && self.known
    }

    pub(super) fn action(&self, cx: &App) -> SharedString {
        let labels = &self.labels;
        if self.starting {
            return labels.starting.clone();
        }
        if !self.running {
            return if self.crashed {
                labels.play_again.clone()
            } else {
                labels.start.clone()
            };
        }
        match (self.cashed, self.known) {
            (None, _) if self.overtaken(cx) => labels.crashing.clone(),
            (None, _) => {
                let value = format_multiplier(self.multiplier);
                fill(&labels.cash_out, &[("multiplier", &value)])
            }
            (Some(_), true) => labels.skip.clone(),
            (Some(_), false) => labels.waiting.clone(),
        }
    }

    /// Whether the main button can't act right now.
    pub(super) fn busy(&self, cx: &App) -> bool {
        self.starting
            || (self.running && self.cashed.is_some() && !self.known)
            || (self.overtaken(cx) && self.cashed.is_none())
    }

    /// Starts, cashes out or skips, whichever the round is ready for.
    pub(super) fn act(&self, window: &mut Window, cx: &mut App) {
        let now = motion::now(cx);
        let (phase, pressed, in_flight, decided) = {
            let state = self.state.read(cx);
            let flight = &state.flight;
            (
                state.phase,
                state.pressed,
                flight.cashed.is_none(),
                flight.live && flight.crash.is_finite(),
            )
        };
        // A double tap on Start mustn't cash out, nor a mashed cash out skip or start the next round.
        if phase == Phase::Starting || now - pressed < PRESS_GUARD {
            return;
        }
        if phase != Phase::Running {
            return self.start(window, cx);
        }
        if !in_flight {
            let reduce = self.reduce;
            return (self.state).update(cx, |state, _| state.flight.skip(reduce));
        }
        if self.overtaken(cx) || decided {
            return;
        }
        let mut events = Vec::new();
        self.state.update(cx, |state, cx| {
            state.pressed = now;
            let t = state.flight.t;
            (state.flight).cash_out(floor2(growth(t)), t, &mut events);
            cx.notify();
        });
        self.tell(&events, window, cx);
    }

    fn tell(&self, events: &[Event], window: &mut Window, cx: &mut App) {
        let (state, options, labels) = (&self.state, &self.options, &self.labels);
        for paid in tell(events, state, labels, self.sound, cx) {
            if let Some(on_cash_out) = &options.on_cash_out {
                on_cash_out(paid, window, cx);
            }
        }
    }

    fn start(&self, window: &mut Window, cx: &mut App) {
        let round = {
            let rounds = cx.default_global::<Rounds>();
            rounds.0 += 1;
            rounds.0
        };
        if let Some(on_start) = &self.options.on_start {
            on_start(round, window, cx);
        }
        let (now, auto) = (motion::now(cx), self.auto);
        self.state.update(cx, |state, cx| {
            state.pressed = now;
            state.crashed_at = None;
            state.pulse = 0;
            state.round_auto = auto;
            state.round = round;
            state.flight = Flight::new(round, false, 1., None);
            cx.notify();
        });
        if self.options.crash_at.is_some() {
            return self.fly(f64::INFINITY, true, cx);
        }
        let Some(get_crash_point) = &self.options.get_crash_point else {
            let point = crash_point(crate::env::random(cx).into(), 0.);
            return self.fly(point, false, cx);
        };
        self.state.update(cx, |state, _| {
            state.phase = Phase::Starting;
            state.announcement = self.labels.announce_starting.clone();
        });
        let request = get_crash_point(window, cx);
        let (labels, auto) = (self.labels.clone(), self.auto);
        let pending = answered(request, &self.state, cx, move |state, point, cx| {
            state.update(cx, |state, cx| {
                match point {
                    Ok(point) => state.fly(settle(point), false, auto, &labels, cx),
                    Err(_) => {
                        state.phase = Phase::Idle;
                        state.announcement = labels.announce_start_failed.clone();
                    }
                }
                cx.notify();
            });
        });
        self.state.update(cx, |state, _| state.pending = pending);
    }

    /// Takes off, to crash at `point`.
    fn fly(&self, point: f64, live: bool, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            state.fly(point, live, self.auto, &self.labels, cx);
            cx.notify();
        });
    }

    pub(super) fn auto_options(&self) -> Vec<f64> {
        let mut options = AUTO_STEPS.to_vec();
        if let Some(auto) = self.auto.filter(|auto| !AUTO_STEPS.contains(auto)) {
            options.push(auto);
            options.sort_by(f64::total_cmp);
        }
        options
    }

    pub(super) fn set_auto(&self, auto: Option<f64>, window: &mut Window, cx: &mut App) {
        if self.options.auto.is_none() {
            self.state.update(cx, |state, cx| {
                state.auto = auto;
                cx.notify();
            });
        }
        if let Some(on_change) = &self.options.on_auto_change {
            on_change(auto, window, cx);
        }
    }

    pub(super) fn toggle_sound(&self, window: &mut Window, cx: &mut App) {
        let sound = !self.sound;
        self.state.update(cx, |state, cx| {
            state.sound = sound;
            cx.notify();
        });
        if let Some(on_change) = &self.options.on_sound_change {
            on_change(sound, window, cx);
        }
    }

    pub(super) fn eyebrow(&self) -> SharedString {
        let labels = &self.labels;
        if self.lost {
            &labels.state_crashed
        } else if self.crashed {
            &labels.state_cashed_out
        } else if self.running {
            &labels.state_flying
        } else if self.starting {
            &labels.state_starting
        } else {
            &labels.state_ready
        }
        .clone()
    }

    /// The line of context under the multiplier.
    pub(super) fn status(&self) -> SharedString {
        let labels = &self.labels;
        let with =
            |template: &SharedString, name: &str, value: String| fill(template, &[(name, &value)]);
        let crash = format_multiplier(self.multiplier);
        if self.crashed {
            return match (self.cashed, self.round_auto) {
                // Within 10% of the crash is a close call.
                (Some(cashed), _) if self.multiplier / cashed < 1.1 => {
                    with(&labels.status_close_call, "multiplier", crash)
                }
                (Some(_), _) => with(&labels.status_flew_on, "multiplier", crash),
                (None, Some(auto)) => with(&labels.status_short, "target", format_short(auto)),
                (None, None) => labels.status_still_in.clone(),
            };
        }
        // In flight the round's own target, not one picked since.
        let auto = if self.running {
            self.round_auto
        } else {
            self.auto
        };
        match auto {
            Some(auto) => with(&labels.status_auto, "multiplier", format_multiplier(auto)),
            None if self.running => labels.status_flying.clone(),
            None => labels.status_idle.clone(),
        }
    }
}

/// Announces and sounds what happened, and returns the cash outs that stand.
fn tell(
    events: &[Event],
    state: &Entity<State>,
    labels: &CrashLabels,
    sound: bool,
    cx: &mut App,
) -> Vec<f64> {
    let mut paid = Vec::new();
    for event in events {
        match *event {
            Event::Paid(value) => paid.push(value),
            Event::CashedOut(value) => {
                let value = format_multiplier(value);
                let message = fill(&labels.announce_cashed_out, &[("multiplier", &value)]);
                state.update(cx, |state, _| state.announcement = message);
                if sound {
                    sounds::cash_out(cx);
                }
            }
            Event::Milestone(streak, value) => {
                state.update(cx, |state, _| {
                    state.announcement = format_short(value).into();
                    state.pulse += 1;
                });
                if sound {
                    sounds::gem(streak, cx);
                }
            }
        }
    }
    paid
}

/// Flies on to this frame, and tells the caller after it.
fn advance(
    state: &Entity<State>,
    options: &Rc<Options>,
    labels: &CrashLabels,
    sound: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let (now, reduce) = (motion::now(cx), motion::reduced_motion(cx));
    let mut events = Vec::new();
    let (was_in, crashed) = state.update(cx, |state, _| {
        let dt = (now - state.last).max(0.);
        state.last = now;
        let was_in = state.flight.cashed.is_none();
        let reveal = options.reveal(state.flight.round);
        let live = options.crash_at.is_some();
        let over = state.flight.step(dt, reveal, live, reduce, &mut events);
        (was_in, over)
    });
    let paid = tell(&events, state, labels, sound, cx);
    let mut crash = None;
    if crashed {
        crash = Some(state.update(cx, |state, _| {
            let (round, point, cashed) = (state.round, state.flight.crash, state.flight.cashed);
            state.pressed = now;
            state.crashed_at = Some(point);
            state.phase = Phase::Crashed;
            state.history.insert(
                0,
                Entry {
                    id: round as usize,
                    value: point,
                },
            );
            state.history.truncate(HISTORY);
            let value = format_multiplier(point);
            let value = [("multiplier", &*value)];
            state.announcement = match cashed {
                None => fill(&labels.announce_lost, &value),
                Some(cashed) => {
                    let crashed = fill(&labels.announce_crashed, &value);
                    let cashed = format_multiplier(cashed);
                    let cashed = fill(&labels.announce_cashed_out, &[("multiplier", &cashed)]);
                    // A cash out in this same frame would never be heard otherwise.
                    if was_in {
                        format!("{cashed} {crashed}").into()
                    } else {
                        crashed
                    }
                }
            };
            (point, cashed)
        }));
        if sound {
            sounds::mine(cx);
        }
    }
    if paid.is_empty() && crash.is_none() {
        return;
    }
    let options = options.clone();
    window.defer(cx, move |window, cx| {
        for paid in paid {
            if let Some(on_cash_out) = &options.on_cash_out {
                on_cash_out(paid, window, cx);
            }
        }
        if let (Some((point, cashed)), Some(on_crash)) = (crash, &options.on_crash) {
            on_crash(point, cashed, window, cx);
        }
    });
}

impl Options {
    /// The target in effect, given the one the game keeps.
    fn auto(&self, own: Option<f64>) -> Option<f64> {
        (self.auto.unwrap_or(own))
            .filter(|auto| auto.is_finite())
            .map(|auto| floor2(auto).max(1.01))
    }

    /// The crash point of `round`, if a server has told it.
    fn reveal(&self, round: u64) -> Option<f64> {
        let reveal: CrashReveal = self.crash_at.flatten()?;
        (reveal.round == round).then_some(reveal.value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f64 = 0.016;

    /// Flies until the crash or for `seconds`, and returns what happened.
    fn fly(flight: &mut Flight, seconds: f64, reveal: Option<f64>) -> (Vec<Event>, bool) {
        let mut events = Vec::new();
        for _ in 0..(seconds / FRAME) as usize {
            if flight.step(FRAME, reveal, true, false, &mut events) {
                return (events, true);
            }
        }
        (events, false)
    }

    #[test]
    fn crash_points_are_fair() {
        assert_eq!(crash_point(0., 0.), 1.);
        assert_eq!(crash_point(0.75, 0.), 4.);
        assert_eq!(crash_point(0.5, 0.01), 1.98);
        assert_eq!(crash_point(1., 0.), MAX_CRASH);
        assert_eq!(settle(2.349), 2.34);
        assert_eq!(settle(f64::INFINITY), 1.);
        assert_eq!(settle(-1.), 1.);
    }

    #[test]
    fn milestones_thin_out() {
        let first: Vec<_> = (0..9).map(milestone).collect();
        assert_eq!(first, [2., 3., 4., 5., 10., 20., 50., 100., 200.]);
    }

    #[test]
    fn a_round_ends_at_its_crash_point() {
        let mut flight = Flight::new(1, false, 3.5, None);
        let (events, crashed) = fly(&mut flight, 60., None);
        assert!(crashed);
        assert_eq!(events, [Event::Milestone(1, 2.), Event::Milestone(2, 3.)]);
        assert!((growth(flight.t) - 3.5).abs() < 1e-9);
        assert_eq!(flight.cashed, None);
    }

    #[test]
    fn a_target_pays_up_to_the_crash_point() {
        for (crash, pays) in [(2., true), (1.99, false)] {
            let mut flight = Flight::new(1, false, crash, Some(2.));
            let (events, crashed) = fly(&mut flight, 60., None);
            assert!(crashed);
            assert_eq!(flight.cashed.is_some(), pays);
            assert_eq!(events.contains(&Event::Paid(2.)), pays);
        }
    }

    #[test]
    fn skipping_takes_less_than_a_second() {
        let mut flight = Flight::new(1, false, 1000., None);
        fly(&mut flight, 1., None);
        flight.cash_out(1.12, flight.t, &mut Vec::new());
        flight.skip(false);
        assert!(fly(&mut flight, 0.9, None).1);
    }

    #[test]
    fn a_live_cash_out_waits_for_the_crash_point() {
        let mut flight = Flight::new(7, true, f64::INFINITY, None);
        assert!(!fly(&mut flight, 5., None).1);
        let mut events = Vec::new();
        flight.cash_out(1.8, flight.t, &mut events);
        assert_eq!(events, [Event::CashedOut(1.8)]);
        let mut late = flight.clone();
        // The crash was after it, so it stands.
        assert_eq!(fly(&mut flight, 5., Some(2.5)).0, [Event::Paid(1.8)]);
        assert_eq!(flight.cashed, Some(1.8));
        // The crash was before it, so it never happened.
        let (events, crashed) = fly(&mut late, 5., Some(1.5));
        assert!(crashed && events.is_empty());
        assert_eq!(late.cashed, None);
    }

    #[test]
    fn a_live_round_without_a_server_ends() {
        let mut flight = Flight::new(7, true, f64::INFINITY, None);
        fly(&mut flight, 5., None);
        let mut events = Vec::new();
        flight.cash_out(1.8, flight.t, &mut events);
        assert!(flight.step(FRAME, None, false, false, &mut events));
        assert_eq!(flight.cashed, None);
        assert!(!events.contains(&Event::Paid(1.8)));
    }
}

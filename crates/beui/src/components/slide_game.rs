//! Slide.

mod game;
mod labels;
mod reel;
mod stage;

pub use crate::shared::casino::format_multiplier;
pub use game::slide_result;
pub use labels::SlideGameLabels;

use crate::{
    button::{Button, ButtonSize, ButtonVariant},
    field::{Field, field},
    format::{NumberFormat, to_fixed},
    palette,
    prelude::*,
    select::{Select, SelectItem},
    shadow::ring,
    shared::casino::{self, Eyebrow, History, RoundState, fill, format_short},
};
use game::{Game, MIN_TARGET, Phase, Round, State, parse_bet};
use gpui::{Entity, FocusHandle, FontFeatures, Role, Task};
use stage::Stage;
use std::{rc::Rc, time::Duration};

type OnNumber = Rc<dyn Fn(f64, &mut Window, &mut App)>;
type OnResult = Rc<dyn Fn(f64, f64, f64, &mut Window, &mut App)>;
type OnSoundChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type GetResult = Rc<dyn Fn(&mut Window, &mut App) -> Task<gpui::Result<f64>>>;
type FormatAmount = Rc<dyn Fn(f64) -> SharedString>;

/// A slide game: set a bet and a target, then a reel of multiplier cards races past two tabs in the
/// middle of the stage, turning in 3D as they pass, slows through the last few and clicks the
/// result into place between them. At or above the target wins.
///
/// The result comes from [`get_result`](Self::get_result), so a server can decide it and the reel
/// only plays it back.
///
/// ```
/// # use beui::{prelude::*, slide_game::SlideGame};
/// SlideGame::new("slide")
///     .default_bet(5.)
///     .on_result(|result, target, bet, _, _| {
///         let won = if result >= target { bet * (target - 1.) } else { -bet };
///         println!("{won}");
///     });
/// ```
#[derive(IntoElement)]
pub struct SlideGame {
    id: ElementId,
    target: Option<f64>,
    default_target: f64,
    on_target_change: Option<OnNumber>,
    targets: Vec<f64>,
    bet: Option<f64>,
    default_bet: f64,
    on_bet_change: Option<OnNumber>,
    currency: SharedString,
    format_amount: Option<FormatAmount>,
    get_result: Option<GetResult>,
    on_result: Option<OnResult>,
    duration: f32,
    sound: Option<bool>,
    default_sound: bool,
    on_sound_change: Option<OnSoundChange>,
    labels: SlideGameLabels,
    style: StyleRefinement,
}

impl SlideGame {
    /// `id` is unique among its siblings: the bet, the target and the last rounds are kept under
    /// it. It starts with a bet of 1 and a target of 2.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            target: None,
            default_target: 2.,
            on_target_change: None,
            targets: vec![1.5, 2., 3., 5., 10., 25., 100.],
            bet: None,
            default_bet: 1.,
            on_bet_change: None,
            currency: "$".into(),
            format_amount: None,
            get_result: None,
            on_result: None,
            duration: 4.,
            sound: None,
            default_sound: false,
            on_sound_change: None,
            labels: SlideGameLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// The multiplier to reach, when the caller keeps that. Applies from the next round on, and is
    /// at least 1.01.
    pub fn target(mut self, target: f64) -> Self {
        self.target = Some(target);
        self
    }

    /// The target at first, 2 by default.
    pub fn default_target(mut self, target: f64) -> Self {
        self.default_target = target;
        self
    }

    /// Called when another target is picked from the menu.
    pub fn on_target_change(
        mut self,
        handler: impl Fn(f64, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_target_change = Some(Rc::new(handler));
        self
    }

    /// The targets in the menu: 1.5, 2, 3, 5, 10, 25 and 100 by default. Those below 1.01 are left
    /// out.
    pub fn targets(mut self, targets: impl IntoIterator<Item = f64>) -> Self {
        self.targets = targets.into_iter().collect();
        self
    }

    /// The bet, when the caller keeps that.
    pub fn bet(mut self, bet: f64) -> Self {
        self.bet = Some(bet);
        self
    }

    /// The bet at first, 1 by default.
    pub fn default_bet(mut self, bet: f64) -> Self {
        self.default_bet = bet;
        self
    }

    /// Called when the bet changes, with 0 while the field holds no amount.
    pub fn on_bet_change(mut self, handler: impl Fn(f64, &mut Window, &mut App) + 'static) -> Self {
        self.on_bet_change = Some(Rc::new(handler));
        self
    }

    /// The sign before the bet and the profit, "$" by default.
    pub fn currency(mut self, currency: impl Into<SharedString>) -> Self {
        self.currency = currency.into();
        self
    }

    /// Writes the profit. By default that is the currency and two decimals: $1.50.
    pub fn format_amount<S: Into<SharedString>>(
        mut self,
        format: impl Fn(f64) -> S + 'static,
    ) -> Self {
        self.format_amount = Some(Rc::new(move |amount| format(amount).into()));
        self
    }

    /// Decides the result of each round, once as it starts: a server's answer, or
    /// `Task::ready(Ok(2.5))`. The button says that the round is starting until it is there, for as
    /// long as that takes, and an error cancels the round. The request is dropped if the game goes
    /// away. Anything below 1 plays as 1.
    ///
    /// Without it, chance decides with [`slide_result`] and its house edge of 1%, which the chance
    /// to win on show always assumes.
    pub fn get_result(
        mut self,
        result: impl Fn(&mut Window, &mut App) -> Task<gpui::Result<f64>> + 'static,
    ) -> Self {
        self.get_result = Some(Rc::new(result));
        self
    }

    /// Called when the reel stops, with the result, the round's target and its bet. The round wins
    /// if the result is at least the target. Not called for a round that is still sliding when the
    /// game goes away.
    pub fn on_result(
        mut self,
        handler: impl Fn(f64, f64, f64, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_result = Some(Rc::new(handler));
        self
    }

    /// How long a slide takes: 4 seconds by default.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration.as_secs_f32();
        self
    }

    /// Whether cards tick as they pass and a win chimes, when the caller keeps that.
    pub fn sound(mut self, sound: bool) -> Self {
        self.sound = Some(sound);
        self
    }

    /// Whether the sound is on at first. It is off by default.
    pub fn default_sound(mut self, sound: bool) -> Self {
        self.default_sound = sound;
        self
    }

    /// Called when the sound button is pressed.
    pub fn on_sound_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_sound_change = Some(Rc::new(handler));
        self
    }

    /// Replaces the English texts.
    pub fn labels(mut self, labels: SlideGameLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl Styled for SlideGame {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The game's width from which its controls stand beside the stage.
const WIDE: f32 = 576.;

impl RenderOnce for SlideGame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let labels = Rc::new(self.labels);
        let mut root = div()
            .id(self.id.clone())
            .relative()
            .w_full()
            .max_w(px(768.))
            .role(Role::Region)
            .aria_label(labels.label.clone());
        root.style().refine(&self.style);
        window.with_id(self.id, |window| {
            let state = window.use_keyed_state("state", cx, |window, cx| {
                let bet = self.bet.unwrap_or(self.default_bet);
                State::new(self.default_target, bet, self.default_sound, window, cx)
            });
            let (own_target, own_sound, draft) = {
                let state = state.read(cx);
                (state.target, state.sound, state.draft.clone())
            };
            let target = self.target.unwrap_or(own_target);
            let target = if target.is_finite() {
                target.max(MIN_TARGET)
            } else {
                MIN_TARGET
            };
            // A bet from the caller that disagrees with the field replaces what is in it.
            if let Some(bet) = self.bet {
                let shown = draft.read(cx).text();
                if bet != parse_bet(shown) && bet.to_string() != shown {
                    draft.update(cx, |draft, cx| draft.set_text(bet.to_string(), cx));
                }
            }
            let bet = self.bet.unwrap_or_else(|| parse_bet(draft.read(cx).text()));
            let bet = if bet.is_finite() { bet } else { 0. };
            let sound = self.sound.unwrap_or(own_sound);
            let game = Game {
                state: state.clone(),
                labels: labels.clone(),
                get_result: self.get_result,
                target,
                bet,
            };
            state.update(cx, |state, _| state.on_bet_change = self.on_bet_change);
            if let Some(ended) = game.advance(self.duration, sound, window, cx)
                && let Some(on_result) = self.on_result
            {
                window.defer(cx, move |window, cx| {
                    on_result(ended.result, ended.target, ended.bet, window, cx);
                });
            }
            let (phase, round, announcement, history) = {
                let state = state.read(cx);
                (
                    state.phase,
                    state.round,
                    state.announcement.clone(),
                    state.history.clone(),
                )
            };
            let busy = matches!(phase, Phase::Starting | Phase::Sliding);
            draft.update(cx, |draft, cx| draft.set_disabled(busy, cx));
            let won = round.filter(|_| phase == Phase::Settled).map(Round::won);

            let odds = 99. / target;
            let chance = if odds < 0.01 {
                "<0.01%".to_owned()
            } else {
                format!("{}%", to_fixed(odds, 2))
            };
            let profit = bet * (target - 1.);
            let profit = match &self.format_amount {
                Some(format) => format(profit),
                None => {
                    let amount = NumberFormat::new().decimals(2).format(profit);
                    format!("{}{amount}", self.currency).into()
                }
            };

            let width = bounds_tracker("width", window, cx);
            let wide = (width.get(cx))
                .map_or(window.viewport_size().width, |bounds| bounds.size.width)
                >= px(WIDE);

            let bet_field = bet_field(&game, &draft, &self.currency, busy, window, cx);
            let menu =
                {
                    let (state, on_change) = (state.clone(), self.on_target_change);
                    let controlled = self.target.is_some();
                    let mut options: Vec<f64> = (self.targets.iter())
                        .copied()
                        .filter(|step| *step >= MIN_TARGET)
                        .collect();
                    if !options.contains(&target) {
                        options.push(target);
                        options.sort_by(f64::total_cmp);
                    }
                    Select::new("target")
                        .value(Some(target.to_string()))
                        .aria_label(labels.target.clone())
                        .disabled(busy)
                        // Only the button's digits are tabular, not those of the options.
                        .trigger_style(|trigger| trigger.h_10().font_features(tabular()))
                        .items(options.into_iter().map(|step| {
                            SelectItem::new(step.to_string()).label(format_short(step))
                        }))
                        .on_change(move |value, window, cx| {
                            let Ok(next) = value.parse() else { return };
                            if !controlled {
                                state.update(cx, |state, cx| {
                                    state.target = next;
                                    cx.notify();
                                });
                            }
                            if let Some(on_change) = &on_change {
                                on_change(next, window, cx);
                            }
                        })
                };
            let labelled = |label: SharedString, control: AnyElement| {
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap_1p5()
                    .child(
                        div()
                            .type_xs()
                            .medium()
                            .text_color(theme.muted_foreground)
                            .child(text(label)),
                    )
                    .child(control)
            };
            let stacked = |row: gpui::Div| if wide { row.flex_col() } else { row };
            let inputs = stacked(div().flex().gap_3())
                .child(labelled(
                    labels.bet_amount.clone(),
                    bet_field.into_any_element(),
                ))
                .child(labelled(labels.target.clone(), menu.into_any_element()));
            let fact = |id: &'static str, label: SharedString, value: SharedString| {
                div()
                    .id(id)
                    .flex()
                    .flex_1()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .text_color(theme.muted_foreground)
                            .child(text(label).id("name")),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_right()
                            .medium()
                            .child(text(value).tabular().id("value")),
                    )
            };
            let facts = stacked(div().flex())
                .when_else(wide, |this| this.gap_2(), |this| this.gap_3())
                .rounded_xl()
                .bg(alpha(theme.muted, 0.4))
                .px_3()
                .py_2p5()
                .type_xs()
                .child(fact(
                    "chance",
                    labels.win_chance.clone(),
                    chance.clone().into(),
                ))
                .child(fact("profit", labels.profit_on_win.clone(), profit));

            let action = match phase {
                Phase::Starting => &labels.starting,
                Phase::Sliding => &labels.sliding,
                _ if bet <= 0. => &labels.enter_bet,
                Phase::Settled => &labels.slide_again,
                Phase::Idle => &labels.slide,
            };
            let action = Button::new("play")
                .h_12()
                .w_full()
                .type_base()
                .press_scale(0.96)
                .blocked(bet <= 0.)
                .busy(busy)
                .aria_label(action.clone())
                .child(text(action).tabular().nowrap())
                .on_click({
                    let game = game.clone();
                    move |_, window, cx| game.play(window, cx)
                });
            let controls = div()
                .flex()
                .flex_col()
                .flex_none()
                .gap_3()
                .when(wide, |this| this.w_56())
                .child(inputs)
                .child(facts)
                .child(div().when(wide, |this| this.mt_auto()).child(action));

            let toggle = {
                let (state, on_change) = (state.clone(), self.on_sound_change);
                casino::sound_toggle(
                    sound,
                    labels.sound.clone(),
                    window,
                    cx,
                    move |window, cx| {
                        state.update(cx, |state, cx| {
                            state.sound = !sound;
                            cx.notify();
                        });
                        if let Some(on_change) = &on_change {
                            on_change(!sound, window, cx);
                        }
                    },
                )
            };
            let past = History::new(
                history,
                labels.recent_slides.clone(),
                labels.recent_empty.clone(),
            )
            .tier(stage::tier);
            let header = div()
                .flex()
                .h_8()
                .items_center()
                .gap_2()
                .pl_1()
                .child(
                    lucide::ROTATE_CCW_CLOCK
                        .size_3p5()
                        .stroke_width(1.75)
                        .text_color(theme.muted_foreground)
                        .flex_none(),
                )
                .child(past)
                .child(toggle);

            // Pips mark the sliding round's target, and the next one's otherwise.
            let goal = match round {
                Some(round) if phase == Phase::Sliding => round.target,
                _ => target,
            };
            let tone = match won {
                Some(false) => palette::ROSE_500.into(),
                None if !busy => alpha(theme.foreground, 0.5),
                _ => theme.primary,
            };
            let reel = {
                let now = motion::now(cx);
                let state = state.read(cx);
                Stage {
                    tiles: state.reel.tiles.clone(),
                    x: state.reel.x,
                    goal,
                    landed: (phase == Phase::Settled)
                        .then_some((state.reel.landed, (now - state.settled) as f32)),
                    tone,
                }
            };
            let tone = Transition::css(0.15, Ease::OUT);
            let reel = Stage {
                tone: animated("tone", reel.tone, tone, window, cx),
                ..reel
            };

            let needed = format_short(round.map_or(target, |round| round.target));
            let needed = [("target", &*needed)];
            let (label, mark) = match (phase, won) {
                (Phase::Starting, _) => (labels.state_starting.clone(), RoundState::Live),
                (Phase::Sliding, _) => (fill(&labels.state_sliding, &needed), RoundState::Live),
                (_, Some(true)) => (fill(&labels.state_won, &needed), RoundState::Won),
                (_, Some(false)) => (fill(&labels.state_missed, &needed), RoundState::Lost),
                _ => {
                    let next = format_short(target);
                    let values = [("chance", &*chance), ("target", &next)];
                    (fill(&labels.state_idle, &values), RoundState::Idle)
                }
            };
            let status = div()
                .flex()
                .h_8()
                .items_center()
                .justify_center()
                .child(Eyebrow::new(label, mark).centered());

            let game = div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .gap_2()
                .child(header)
                .child(reel.element(window, cx))
                .child(status);
            let card = div()
                .flex()
                .when_else(wide, |this| this.flex_row(), |this| this.flex_col_reverse())
                .gap_3()
                .rounded_3xl()
                .border_1()
                .border_color(theme.border)
                .p_3()
                .child(controls)
                .child(game);
            root.child(width.probe())
                .child(crate::aria::announcement("announcement", announcement))
                .child(card)
        })
    }
}

fn tabular() -> FontFeatures {
    FontFeatures(std::sync::Arc::new(vec![("tnum".into(), 1)]))
}

/// The amount, with buttons that halve and double it.
fn bet_field(
    game: &Game,
    draft: &Entity<Field>,
    currency: &SharedString,
    busy: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let missing = game.bet <= 0.;
    let pointer = pointer("bet-pointer", window, cx);
    let edge = match (missing, pointer.hovered) {
        (true, _) => alpha(palette::ROSE_500, 0.6),
        (false, true) => theme.border_strong,
        (false, false) => theme.border,
    };
    let edge = animated("bet-edge", edge, Transition::CSS, window, cx);
    let buttons = window.use_keyed_state("bet-buttons", cx, |_, cx| {
        [cx.focus_handle(), cx.focus_handle()]
    });
    let [halve, double] = buttons.read(cx).clone();
    let focused = !busy
        && (draft.read(cx).is_focused(window)
            || halve.is_focused(window)
            || double.is_focused(window));
    let button = |focus: &FocusHandle, sign: &'static str, name: &SharedString, factor: f64| {
        let game = game.clone();
        Button::new(sign)
            .track_focus(focus)
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .press_scale(0.96)
            .px_2p5()
            .disabled(busy)
            .aria_label(name.clone())
            .child(text(sign).tabular().nowrap())
            .on_click(move |_, window, cx| game.scale_bet(factor, window, cx))
    };
    let amount = field(draft)
        .snug()
        .aria_label(game.labels.bet_amount.clone())
        .aria(move |node| {
            if missing {
                node.set_invalid(gpui::accesskit::Invalid::True);
            }
        });
    let amount = div()
        .w_full()
        .min_w_0()
        .type_sm()
        .medium()
        .font_features(tabular())
        .child(amount);
    let row = div()
        .id("bet")
        .relative()
        .flex()
        .h_10()
        .items_center()
        .gap_0p5()
        .rounded_full()
        .border_1()
        .border_color(edge)
        .bg(theme.background)
        .pr_1()
        .pl_3();
    pointer
        .track(row)
        .when(focused, |this| {
            let ring = ring(2., alpha(theme.foreground, 0.2));
            this.child(box_shadow(px(20.), [ring]).border(1.))
        })
        .when(!currency.is_empty(), |this| {
            this.child(
                div()
                    .flex_none()
                    .pr_0p5()
                    .type_sm()
                    .medium()
                    .text_color(theme.muted_foreground)
                    .child(text(currency.clone())),
            )
        })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(effect(amount).opacity(if busy { 0.5 } else { 1. })),
        )
        .child(button(&halve, "½", &game.labels.halve_bet, 0.5))
        .child(button(&double, "2×", &game.labels.double_bet, 2.))
}

#[cfg(test)]
mod tests;

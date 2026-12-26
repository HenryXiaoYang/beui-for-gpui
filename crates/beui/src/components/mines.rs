//! Mines.

mod board;
mod game;
mod labels;
mod result;

pub use crate::shared::casino::format_multiplier;
pub use game::{MinesTile, mines_multiplier};
pub use labels::MinesLabels;

use crate::{
    action_swap::ActionSwapIcon,
    adaptive_stepper::AdaptiveStepper,
    button::{Button, ButtonVariant},
    number::NumberTicker,
    prelude::*,
    shared::casino::{self, format_odds, sounds, ticket},
    tooltip::Tooltip,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use game::{Game, Phase};
use gpui::{Context, Entity, FocusHandle, KeyDownEvent, Role, Task};
use std::{rc::Rc, time::Duration};

type OnMinesChange = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type OnReveal = Rc<dyn Fn(usize, MinesTile, f64, &mut Window, &mut App)>;
type OnCashOut = Rc<dyn Fn(f64, usize, &mut Window, &mut App)>;
type OnSoundChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type GetMines = Rc<dyn Fn(usize, &mut Window, &mut App) -> Task<gpui::Result<Vec<usize>>>>;

/// A mines board: pick tiles to find gems, each of which raises the multiplier, and cash out
/// before you hit a mine. The end of a round reveals every tile.
///
/// It places the mines itself, by chance, as each round starts, unless the app does with
/// [`get_mines`](Self::get_mines). Arrow keys, Home and End move between the tiles.
///
/// ```
/// # use beui::{mines::Mines, prelude::*};
/// Mines::new("mines")
///     .default_mines(5)
///     .on_cash_out(|multiplier, gems, _, _| println!("{gems} gems pay {multiplier}"));
/// ```
#[derive(IntoElement)]
pub struct Mines {
    id: ElementId,
    size: usize,
    mines: Option<usize>,
    default_mines: usize,
    on_mines_change: Option<OnMinesChange>,
    get_mines: Option<GetMines>,
    handlers: Handlers,
    sound: Option<bool>,
    default_sound: bool,
    on_sound_change: Option<OnSoundChange>,
    show_result: bool,
    labels: MinesLabels,
    style: StyleRefinement,
}

/// What a round reports.
#[derive(Clone, Default)]
struct Handlers {
    on_reveal: Option<OnReveal>,
    on_cash_out: Option<OnCashOut>,
}

impl Mines {
    /// A board of 5 by 5 tiles with 3 mines, on which the player starts a round. `id` is unique
    /// among its siblings, and the round is kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            size: 5,
            mines: None,
            default_mines: 3,
            on_mines_change: None,
            get_mines: None,
            handlers: Handlers::default(),
            sound: None,
            default_sound: false,
            on_sound_change: None,
            show_result: true,
            labels: MinesLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Tiles per side, 5 by default and at least 2. Changing it ends the round.
    pub fn size(mut self, size: usize) -> Self {
        self.size = size.max(2);
        self
    }

    /// Mines on the board, when the caller keeps that. From 1 to one less than there are tiles, and
    /// in effect from the next round on.
    pub fn mines(mut self, mines: usize) -> Self {
        self.mines = Some(mines);
        self
    }

    /// Mines on the board at first, 3 by default.
    pub fn default_mines(mut self, mines: usize) -> Self {
        self.default_mines = mines;
        self
    }

    /// Called when the number of mines is changed between rounds.
    pub fn on_mines_change(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_mines_change = Some(Rc::new(handler));
        self
    }

    /// Decides where the mines are, once as each round starts: a server's answer, or
    /// `Task::ready(Ok(vec![3, 7, 12]))`. It gets how many the player chose. Tiles count from 0, row
    /// by row, and the payout follows the mines that are really there.
    ///
    /// The main button is busy until the answer comes, for as long as that takes, and an error
    /// cancels the round. Where stakes are real the server has to check every pick that
    /// [`on_reveal`](Self::on_reveal) tells of itself, since the app knows the mines from the start.
    pub fn get_mines(
        mut self,
        mines: impl Fn(usize, &mut Window, &mut App) -> Task<gpui::Result<Vec<usize>>> + 'static,
    ) -> Self {
        self.get_mines = Some(Rc::new(mines));
        self
    }

    /// Called for every tile picked, counted from 0, with the multiplier so far. A mine has
    /// multiplier 0 and ends the round.
    pub fn on_reveal(
        mut self,
        handler: impl Fn(usize, MinesTile, f64, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.handlers.on_reveal = Some(Rc::new(handler));
        self
    }

    /// Called with the multiplier and the number of gems when the player cashes out, or has found
    /// every gem.
    pub fn on_cash_out(
        mut self,
        handler: impl Fn(f64, usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.handlers.on_cash_out = Some(Rc::new(handler));
        self
    }

    /// Whether gems chime, mines blast and cashing out plays an arpeggio, when the caller keeps
    /// that.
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

    /// Whether a ticket sums up each round. It does by default.
    pub fn show_result(mut self, show: bool) -> Self {
        self.show_result = show;
        self
    }

    /// Replaces the English texts.
    pub fn labels(mut self, labels: MinesLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl Styled for Mines {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

struct State {
    game: Game,
    /// The mines of the next round, on their way.
    pending: Option<Task<()>>,
    /// Counts the boards, for the ids of what moves on one.
    serial: usize,
    /// When the round started, a tile was last picked and the round ended.
    started: Option<f64>,
    ended: Option<f64>,
    /// The icons of the last board, which are leaving, and since when.
    leaving: Vec<board::Icon>,
    left: f64,
    /// The icons as last drawn.
    icons: Vec<board::Icon>,
    cursor: usize,
    announcement: SharedString,
    /// The board whose result was shown already, if results were on then.
    told: Option<usize>,
    result_open: bool,
    mines: usize,
    sound: bool,
    section: FocusHandle,
    main: FocusHandle,
    backdrop: FocusHandle,
    tiles: Vec<FocusHandle>,
}

impl State {
    fn new(size: usize, mines: usize, sound: bool, cx: &App) -> Self {
        Self {
            game: Game::new(size),
            pending: None,
            serial: 0,
            started: None,
            ended: None,
            leaving: Vec::new(),
            left: 0.,
            icons: Vec::new(),
            cursor: 0,
            announcement: SharedString::default(),
            told: None,
            result_open: false,
            mines,
            sound,
            section: cx.focus_handle(),
            main: cx.focus_handle(),
            backdrop: cx.focus_handle(),
            tiles: (0..size * size).map(|_| cx.focus_handle()).collect(),
        }
    }

    /// Starts a round, or says that it couldn't.
    fn start(&mut self, mines: Vec<usize>, labels: &MinesLabels, cx: &mut Context<Self>) {
        cx.notify();
        let mut game = Game::new(self.game.size);
        if !game.start(mines) {
            self.announcement = labels.announce_start_failed.clone();
            return;
        }
        let now = motion::now(cx);
        let mines = labels.mine_count(game.mine_count());
        self.reset(now);
        self.game = game;
        self.started = Some(now);
        self.announcement = casino::fill(&labels.round_started, &[("mines", &mines)]);
    }

    /// Clears the board. Its icons fade away.
    fn reset(&mut self, now: f64) {
        self.game = Game::new(self.game.size);
        self.pending = None;
        self.serial += 1;
        self.leaving = std::mem::take(&mut self.icons);
        self.left = now;
        self.started = None;
        self.ended = None;
        self.told = None;
        self.result_open = false;
    }
}

/// A round as its handlers see it.
#[derive(Clone)]
struct Round {
    state: Entity<State>,
    handlers: Handlers,
    get_mines: Option<GetMines>,
    labels: Rc<MinesLabels>,
    sound: bool,
    /// Mines of the next round.
    mines: usize,
}

impl Round {
    fn start(&self, window: &mut Window, cx: &mut App) {
        if self.state.read(cx).pending.is_some() {
            return;
        }
        if let Some(get_mines) = &self.get_mines {
            let request = get_mines(self.mines, window, cx);
            let labels = self.labels.clone();
            let pending = casino::answered(request, &self.state, cx, move |state, mines, cx| {
                state.update(cx, |state, cx| {
                    state.pending = None;
                    state.start(mines.unwrap_or_default(), &labels, cx);
                });
            });
            return self.state.update(cx, |state, cx| {
                state.pending = pending;
                cx.notify();
            });
        }
        let tiles = self.state.read(cx).game.tiles();
        let mut order: Vec<usize> = (0..tiles).collect();
        for i in (1..tiles).rev() {
            let j = (crate::env::random(cx) * (i + 1) as f32) as usize;
            order.swap(i, j.min(i));
        }
        order.truncate(self.mines);
        (self.state).update(cx, |state, cx| state.start(order, &self.labels, cx));
    }

    fn pick(&self, tile: usize, window: &mut Window, cx: &mut App) {
        let now = motion::now(cx);
        let Some((found, cleared)) = self.state.update(cx, |state, cx| {
            let found = state.game.pick(tile)?;
            if found == MinesTile::Mine {
                state.ended = Some(now);
                state.announcement = self.labels.mine_found.clone();
            }
            cx.notify();
            Some((found, state.game.is_cleared()))
        }) else {
            return;
        };
        let (gems, multiplier) = {
            let game = &self.state.read(cx).game;
            (game.gems(), game.multiplier())
        };
        if self.sound {
            match found {
                MinesTile::Gem => sounds::gem(gems, cx),
                MinesTile::Mine => sounds::mine(cx),
            }
        }
        let reported = if found == MinesTile::Gem {
            multiplier
        } else {
            0.
        };
        if let Some(on_reveal) = &self.handlers.on_reveal {
            on_reveal(tile, found, reported, window, cx);
        }
        if found == MinesTile::Mine {
            return;
        }
        if cleared {
            return self.cash_out(window, cx);
        }
        let value = format_multiplier(multiplier);
        let message = casino::fill(&self.labels.gem_found, &[("multiplier", &value)]);
        self.state
            .update(cx, |state, _| state.announcement = message);
    }

    fn cash_out(&self, window: &mut Window, cx: &mut App) {
        let now = motion::now(cx);
        let Some((multiplier, gems)) = self.state.update(cx, |state, cx| {
            let multiplier = state.game.cash_out()?;
            state.ended = Some(now);
            let value = format_multiplier(multiplier);
            state.announcement =
                casino::fill(&self.labels.cashed_out_at, &[("multiplier", &value)]);
            cx.notify();
            Some((multiplier, state.game.gems()))
        }) else {
            return;
        };
        if self.sound {
            sounds::cash_out(cx);
        }
        if let Some(on_cash_out) = &self.handlers.on_cash_out {
            on_cash_out(multiplier, gems, window, cx);
        }
    }

    fn close_result(&self, window: &mut Window, cx: &mut App) {
        let main = self.state.update(cx, |state, cx| {
            state.result_open = false;
            cx.notify();
            state.main.clone()
        });
        window.focus(&main, cx);
    }
}

impl RenderOnce for Mines {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let labels = Rc::new(self.labels);
        let size = self.size;
        let mut root = div()
            .id(self.id.clone())
            .flex()
            .flex_col()
            .w_full()
            .max_w(px(448.))
            .gap_4()
            .role(Role::Region)
            .aria_label(labels.label.clone());
        root.style().refine(&self.style);
        window.with_id(self.id, |window| {
            let state = window.use_keyed_state("state", cx, |_, cx| {
                State::new(size, self.default_mines, self.default_sound, cx)
            });
            let now = motion::now(cx);
            if state.read(cx).game.size != size {
                // A new size renumbers every tile.
                state.update(cx, |state, cx| {
                    state.game.size = size;
                    state.reset(now);
                    state.leaving.clear();
                    state.cursor = 0;
                    state.tiles = (0..size * size).map(|_| cx.focus_handle()).collect();
                });
            }
            let (own_mines, own_sound) = {
                let state = state.read(cx);
                (state.mines, state.sound)
            };
            let most = size * size - 1;
            let chosen = self.mines.unwrap_or(own_mines).clamp(1, most);
            let sound = self.sound.unwrap_or(own_sound);
            let round = Round {
                state: state.clone(),
                handlers: self.handlers,
                get_mines: self.get_mines,
                labels: labels.clone(),
                sound,
                mines: chosen,
            };
            tell(&state, self.show_result, window, cx);

            let (game, starting, main, section, announcement, result_open) = {
                let state = state.read(cx);
                (
                    state.game.clone(),
                    state.pending.is_some(),
                    state.main.clone(),
                    state.section.clone(),
                    state.announcement.clone(),
                    state.result_open && self.show_result && state.game.is_over(),
                )
            };
            let mines = if game.phase == Phase::Idle {
                chosen
            } else {
                game.mine_count()
            };
            let gems = game.gems();
            let tiles = game.tiles();
            let multiplier = mines_multiplier(tiles, mines, gems);

            let stepper = {
                let (state, on_change) = (state.clone(), self.on_mines_change);
                let (names, controlled) = (labels.clone(), self.mines.is_some());
                AdaptiveStepper::new("mine-count")
                    .value(chosen as f64)
                    .min(1.)
                    .max(most as f64)
                    .disabled(starting || game.phase == Phase::Playing)
                    .format_value_text(move |mines| names.mine_count(mines as usize))
                    .aria_label(labels.mine_count.clone())
                    .render_value(move |mines, _, _| {
                        div()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            // The browser puts it on the baseline of a taller line.
                            .mb(px(1.))
                            .child(mine_icon(16., theme.muted_foreground))
                            .child(text(mines.to_string()).tabular())
                    })
                    .on_change(move |mines, window, cx| {
                        let (mines, now) = (mines as usize, motion::now(cx));
                        state.update(cx, |state, cx| {
                            // A finished board shows the old count's mines.
                            if state.game.is_over() {
                                state.reset(now);
                            }
                            if !controlled {
                                state.mines = mines;
                            }
                            cx.notify();
                        });
                        if let Some(on_change) = &on_change {
                            on_change(mines, window, cx);
                        }
                    })
            };
            let readout = if game.phase == Phase::Busted {
                ticket::struck(
                    format_multiplier(multiplier),
                    ticket::STRIKE_2XL,
                    theme.muted_foreground,
                )
                .into_any_element()
            } else {
                NumberTicker::new("multiplier", multiplier)
                    .decimals(2)
                    .format(format_odds)
                    .suffix("×")
                    .start_on_view(false)
                    .duration(Duration::from_millis(350))
                    .into_any_element()
            };
            let safe = (tiles - mines - gems) as f64 / (tiles - gems) as f64;
            let percent = crate::format::round(safe * 100.).to_string();
            let caption = match game.phase {
                Phase::Busted => labels.multiplier_lost.clone(),
                Phase::Cashed => labels.multiplier.clone(),
                Phase::Playing => {
                    let next = format_multiplier(mines_multiplier(tiles, mines, gems + 1));
                    let values = [("percent", &*percent), ("multiplier", &next)];
                    casino::fill(&labels.odds_next, &values)
                }
                Phase::Idle => casino::fill(&labels.odds_first, &[("percent", &percent)]),
            };
            let caption = div()
                .flex()
                .items_center()
                .justify_end()
                .gap_1p5()
                .type_xs()
                .text_color(theme.muted_foreground)
                .when(!game.is_over(), |this| {
                    this.child(odds_ring(safe as f32, window, cx))
                })
                .child(text(caption).tabular().nowrap().id("odds"));
            let header = div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_3()
                .child(stepper)
                .child(
                    div()
                        .child(
                            div()
                                .flex()
                                .justify_end()
                                .type_2xl()
                                .medium()
                                .child(readout),
                        )
                        .child(caption),
                );

            let panel = bounds_tracker("panel", window, cx);
            // The ticket is 16px from its sides, and drops its map when it is under 240px wide.
            let map = panel
                .get(cx)
                .is_none_or(|panel| panel.size.width >= px(272.));
            let result = result::element(&round, &game, result_open, map, window, cx);
            let panel = div()
                .relative()
                .child(panel.probe())
                .rounded_3xl()
                .bg(alpha(theme.muted, 0.4))
                .p_3()
                .child(board::element(&round, &game, result_open, window, cx))
                .children(result);

            let playing = game.phase == Phase::Playing;
            let action = if playing {
                let value = format_multiplier(multiplier);
                casino::fill(&labels.cash_out, &[("multiplier", &value)])
            } else if game.is_over() {
                labels.play_again.clone()
            } else {
                labels.start.clone()
            };
            let action = Button::new("main")
                .flex_1()
                .press_scale(0.96)
                .aria_disabled(playing && gems == 0)
                .busy(starting)
                .track_focus(&main)
                .label(action)
                .on_click({
                    let round = round.clone();
                    move |_, window, cx| {
                        if round.state.read(cx).game.phase == Phase::Playing {
                            round.cash_out(window, cx);
                        } else {
                            round.start(window, cx);
                        }
                    }
                });
            let toggle = {
                let on_change = self.on_sound_change;
                sound_button(
                    sound,
                    labels.sound.clone(),
                    window,
                    cx,
                    move |on, window, cx| {
                        state.update(cx, |state, cx| {
                            state.sound = on;
                            cx.notify();
                        });
                        if let Some(on_change) = &on_change {
                            on_change(on, window, cx);
                        }
                    },
                )
            };
            root.track_focus(&section)
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if event.keystroke.key == "escape" && result_open {
                        cx.stop_propagation();
                        round.close_result(window, cx);
                    }
                })
                .child(crate::aria::announcement("announcement", announcement))
                .child(header)
                .child(panel)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(action)
                        .child(toggle),
                )
        })
    }
}

/// Opens the result once the board's closing animation has played.
fn tell(state: &Entity<State>, show: bool, window: &mut Window, cx: &mut App) {
    let (ended, serial, told) = {
        let state = state.read(cx);
        (state.ended, state.serial, state.told)
    };
    if !show {
        // Turning results on again shows the last one after another wait.
        return state.update(cx, |state, _| state.told = None);
    }
    if ended.is_none() || told == Some(serial) {
        return;
    }
    let reduce = motion::reduced_motion(cx);
    let closing = state.read(cx).game.closing_seconds(reduce);
    // Counts from the end of the round, or from when results were turned on.
    if motion::elapsed("closing", serial, Some(closing), window, cx) < closing - 1e-4 {
        return;
    }
    let (section, main) = state.update(cx, |state, _| {
        state.told = Some(serial);
        state.result_open = true;
        (state.section.clone(), state.main.clone())
    });
    // The main button already says Play again, so a player still on the board lands there.
    if section.contains_focused(window, cx) {
        window.defer(cx, move |window, cx| window.focus(&main, cx));
    }
}

/// The classic minesweeper mine, on a grid of 24 units.
fn mine_icon(size: f32, color: Hsla) -> impl IntoElement {
    drawing(move |bounds, window, _| {
        let at = Placement::fit(bounds, 24., 24.);
        for spike in 0..8u8 {
            let main = spike % 2 == 0;
            let (reach, width) = if main { (10.5, 2.5) } else { (9., 2.) };
            let (sin, cos) = (f32::from(spike) * std::f32::consts::FRAC_PI_4).sin_cos();
            SvgPath::builder()
                .move_to(12. + cos * 6., 12. + sin * 6.)
                .line_to(12. + cos * reach, 12. + sin * reach)
                .build()
                .stroke(Stroke::round(width), at, color, window);
        }
        circle(12., 12., 6.5).fill(at, color, window);
        circle(9.75, 9.75, 1.6).fill(at, gpui::white().opacity(0.75), window);
    })
    .flex_none()
    .size(px(size))
}

fn circle(x: f32, y: f32, radius: f32) -> SvgPath {
    SvgPath::builder()
        .move_to(x + radius, y)
        .arc_to(radius, radius, false, true, [x - radius, y])
        .arc_to(radius, radius, false, true, [x + radius, y])
        .close()
        .build()
}

/// A small ring that fills with the chance that the next pick is safe.
fn odds_ring(safe: f32, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = *cx.theme();
    let change = if motion::reduced_motion(cx) {
        Transition::NONE
    } else {
        Transition::tween(0.2, Ease::OUT)
    };
    let filled = animated("odds", safe, change, window, cx);
    let color: Hsla = match (safe < 0.5, theme.dark) {
        (false, _) => theme.primary,
        (true, false) => crate::palette::ROSE_500.into(),
        (true, true) => crate::palette::ROSE_400.into(),
    };
    drawing(move |bounds, window, _| {
        let at = Placement::fit(bounds, 14., 14.).rotated(-90.);
        let ring = circle(7., 7., 5.5);
        ring.stroke(Stroke::new(2.), at, alpha(theme.foreground, 0.1), window);
        let arc = Stroke::round(2.).trim(0., filled);
        ring.stroke(arc, at, color, window);
    })
    .flex_none()
    .size(px(14.))
}

fn sound_button(
    on: bool,
    label: SharedString,
    window: &mut Window,
    cx: &mut App,
    on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let theme = *cx.theme();
    // Muted when off: the slash alone is a thin cue.
    let color = if on {
        theme.foreground
    } else {
        theme.muted_foreground
    };
    let color = animated("sound-color", color, Transition::CSS, window, cx);
    let (value, icon) = if on {
        ("on", lucide::VOLUME_2)
    } else {
        ("off", lucide::VOLUME_X)
    };
    Tooltip::new("sound-tip").label(label.clone()).child(
        Button::new("sound")
            .variant(ButtonVariant::Secondary)
            .aria_label(label)
            .toggled(on)
            .press_scale(0.96)
            .w_10()
            .px_0()
            .text_color(color)
            .on_click(move |_, window, cx| on_toggle(!on, window, cx))
            .child(ActionSwapIcon::new("icon", value, icon).cascade().size_4()),
    )
}

#[cfg(test)]
mod tests;

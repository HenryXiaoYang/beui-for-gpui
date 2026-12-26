//! Plinko.

mod game;
mod paint;

use crate::{
    action_swap::ActionSwapIcon,
    button::{Button, ButtonVariant},
    prelude::*,
    shared::tick,
    tooltip::Tooltip,
};
use game::{Ball, Board, Plan, State};
use gpui::{Entity, Role, Task};
use paint::Picture;
use std::{collections::HashMap, rc::Rc};

type OnLand = Rc<dyn Fn(usize, &PlinkoValue, &mut Window, &mut App)>;
type GetSlot = Rc<dyn Fn(&mut Window, &mut App) -> Task<gpui::Result<usize>>>;
type OnToggle = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// What a slot of a [`Plinko`] board says.
#[derive(Clone, Debug, PartialEq)]
pub enum PlinkoValue {
    /// A number, shown as it is: 0.5 or 100.
    Number(f64),
    /// Any other text, for which [`number`](Self::number) is `None`.
    Text(SharedString),
}

impl PlinkoValue {
    /// Its number, unless it is text.
    pub fn number(&self) -> Option<f64> {
        match self {
            Self::Number(number) => Some(*number),
            Self::Text(_) => None,
        }
    }
}

impl std::fmt::Display for PlinkoValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Number(number) => number.fmt(f),
            Self::Text(text) => text.fmt(f),
        }
    }
}

impl From<f64> for PlinkoValue {
    fn from(number: f64) -> Self {
        Self::Number(number)
    }
}

impl From<i32> for PlinkoValue {
    fn from(number: i32) -> Self {
        Self::Number(number.into())
    }
}

impl From<&'static str> for PlinkoValue {
    fn from(text: &'static str) -> Self {
        Self::Text(text.into())
    }
}

impl From<SharedString> for PlinkoValue {
    fn from(text: SharedString) -> Self {
        Self::Text(text)
    }
}

/// The texts of a [`Plinko`] board, for translation. Names in braces are filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct PlinkoLabels {
    /// Name of the board for screen readers. "Plinko board" by default.
    pub board: SharedString,
    /// On the button that drops a ball. "Drop ball" by default.
    pub drop: SharedString,
    /// Tooltip and name of the button that turns the flashing of pegs on and off. "Peg flash" by
    /// default.
    pub peg_flash: SharedString,
    /// Tooltip and name of the button that turns the sound on and off. "Sound" by default.
    pub sound: SharedString,
    /// Announced for each ball by screen readers. "Ball {ball} landed in slot {slot}: {value}" by
    /// default.
    pub landed: SharedString,
    /// Announced by screen readers when [`Plinko::get_slot`] fails. "The ball couldn't drop. Try
    /// again." by default.
    pub failed: SharedString,
}

impl Default for PlinkoLabels {
    fn default() -> Self {
        Self {
            board: "Plinko board".into(),
            drop: "Drop ball".into(),
            peg_flash: "Peg flash".into(),
            sound: "Sound".into(),
            landed: "Ball {ball} landed in slot {slot}: {value}".into(),
            failed: "The ball couldn't drop. Try again.".into(),
        }
    }
}

/// A Plinko board: balls drop through rows of pegs, bounce left or right off each one and land in a
/// slot. Pegs flash when hit and the slot pulses on landing. Chance decides where a ball goes,
/// unless the app does with [`get_slot`](Self::get_slot).
///
/// Optional sound clicks on every peg and lands with a thunk that brightens toward the rarer edge
/// slots. With reduced motion a ball lands at once.
///
/// ```
/// # use beui::{plinko::Plinko, prelude::*};
/// Plinko::new("plinko")
///     .rows(8)
///     .on_land(|slot, value, _, _| println!("slot {slot} pays {value}"));
/// ```
#[derive(IntoElement)]
pub struct Plinko {
    id: ElementId,
    rows: usize,
    slots: Option<Vec<PlinkoValue>>,
    get_slot: Option<GetSlot>,
    on_land: Option<OnLand>,
    max_balls: usize,
    peg_flash: Option<bool>,
    default_peg_flash: bool,
    on_peg_flash_change: Option<OnToggle>,
    sound: Option<bool>,
    default_sound: bool,
    on_sound_change: Option<OnToggle>,
    labels: PlinkoLabels,
    style: StyleRefinement,
}

impl Plinko {
    /// A board of 12 rows whose slots pay from 1 in the middle to 100 at the ends. `id` is unique
    /// among its siblings, and the balls are kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            rows: 12,
            slots: None,
            get_slot: None,
            on_land: None,
            max_balls: 12,
            peg_flash: None,
            default_peg_flash: true,
            on_peg_flash_change: None,
            sound: None,
            default_sound: false,
            on_sound_change: None,
            labels: PlinkoLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Rows of pegs, 12 by default, with the slots of [`plinko_slots`].
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows;
        self
    }

    /// Slot values, left to right, in place of [`rows`](Self::rows): n slots get n - 1 rows of
    /// pegs. Fewer than 2 slots draw nothing.
    pub fn slots<V: Into<PlinkoValue>>(mut self, slots: impl IntoIterator<Item = V>) -> Self {
        self.slots = Some(slots.into_iter().map(Into::into).collect());
        self
    }

    /// Decides the slot of each ball, counted from 0, once as it is dropped: a server's answer, or
    /// `Task::ready(Ok(3))`. The ball enters when the answer comes, and counts as in flight until
    /// then. A number too high stands for the last slot. An error drops none.
    pub fn get_slot(
        mut self,
        slot: impl Fn(&mut Window, &mut App) -> Task<gpui::Result<usize>> + 'static,
    ) -> Self {
        self.get_slot = Some(Rc::new(slot));
        self
    }

    /// Called with the slot, from 0, and its value when a ball lands. Balls in flight when the board
    /// changes its size or goes away never do.
    pub fn on_land(
        mut self,
        handler: impl Fn(usize, &PlinkoValue, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_land = Some(Rc::new(handler));
        self
    }

    /// Balls allowed in flight at once, 12 by default.
    pub fn max_balls(mut self, balls: usize) -> Self {
        self.max_balls = balls;
        self
    }

    /// Whether each peg flashes as a ball hits it, when the caller keeps that. Its button is hidden
    /// with reduced motion, where no pegs are hit.
    pub fn peg_flash(mut self, flash: bool) -> Self {
        self.peg_flash = Some(flash);
        self
    }

    /// Whether pegs flash at first. They do by default.
    pub fn default_peg_flash(mut self, flash: bool) -> Self {
        self.default_peg_flash = flash;
        self
    }

    /// Called when the peg flash button is pressed.
    pub fn on_peg_flash_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_peg_flash_change = Some(Rc::new(handler));
        self
    }

    /// Whether every peg hit and landing clicks, when the caller keeps that.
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
    pub fn labels(mut self, labels: PlinkoLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl Styled for Plinko {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Slot values for a board of `rows`: `center` in the middle, growing geometrically to `edge` at
/// both ends, where landing is rarest. beUI's board goes from 1 to 100.
///
/// Values from 1 to 10 are whole numbers and the rest has one significant figure. `rows` is at
/// least 1, `center` at least 0.01 and `edge` at least `center`.
///
/// ```
/// # use beui::plinko::plinko_slots;
/// assert_eq!(
///     plinko_slots(8, 0.5, 10.),
///     [10., 5., 2., 1., 0.5, 1., 2., 5., 10.]
/// );
/// ```
pub fn plinko_slots(rows: usize, center: f64, edge: f64) -> Vec<f64> {
    let rows = rows.max(1);
    let center = center.max(0.01);
    let edge = edge.max(center);
    let half = rows as f64 / 2.;
    (0..=rows)
        .map(|slot| {
            let value = center * (edge / center).powf((slot as f64 - half).abs() / half);
            if (1. ..10.).contains(&value) {
                value.round()
            } else {
                // Through text, so that 0.3 is the number written that way.
                format!("{value:.0e}").parse().unwrap_or(value)
            }
        })
        .collect()
}
/// Rate of the landing's tick in the centre, and what the edges add.
const LANDING_RATE: f32 = 0.55;
const LANDING_SPREAD: f32 = 0.4;

impl RenderOnce for Plinko {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut root = div()
            .id(self.id.clone())
            .flex()
            .flex_col()
            .items_center()
            .w_full()
            .gap_4()
            .role(Role::Region)
            .aria_label(self.labels.board.clone());
        root.style().refine(&self.style);
        let values: Rc<[PlinkoValue]> = match self.slots {
            Some(slots) => slots.into(),
            None => plinko_slots(self.rows, 1., 100.)
                .into_iter()
                .map(PlinkoValue::Number)
                .collect(),
        };
        if values.len() < 2 {
            return div().into_any_element();
        }
        let board = Board {
            rows: values.len() - 1,
        };
        let labels = self.labels;
        let reduce = motion::reduced_motion(cx);
        window.with_id(self.id, |window| {
            let state = window.use_keyed_state("state", cx, |_, _| State {
                board,
                balls: Vec::new(),
                waiting: HashMap::new(),
                dropped: 0,
                pegs: HashMap::new(),
                slots: HashMap::new(),
                last_slot: None,
                landings: 0,
                announcement: SharedString::default(),
                flash: self.default_peg_flash,
                sound: self.default_sound,
            });
            let now = motion::now(cx);
            let (picture, events, flash, sound, full, announcement) =
                state.update(cx, |state, _| {
                    // The balls in flight point at pegs that have moved.
                    if state.board != board {
                        state.board = board;
                        state.balls.clear();
                        state.waiting.clear();
                        state.pegs.clear();
                        state.slots.clear();
                        state.last_slot = None;
                    }
                    let flash = self.peg_flash.unwrap_or(state.flash);
                    let sound = self.sound.unwrap_or(state.sound);
                    let (balls, events) = state.step(now, flash);
                    for slot in &events.landed {
                        state.land(*slot, &values[*slot], &labels.landed);
                    }
                    if state.moving() {
                        window.request_animation_frame();
                    }
                    let picture = Picture {
                        board,
                        values: values.clone(),
                        balls,
                        pegs: state
                            .pegs
                            .iter()
                            .map(|(peg, hit)| (*peg, (now - hit) as f32))
                            .collect(),
                        slots: state
                            .slots
                            .iter()
                            .map(|(slot, hit)| (*slot, (now - hit) as f32))
                            .collect(),
                        last_slot: state.last_slot,
                    };
                    let full = state.in_flight() >= self.max_balls;
                    (
                        picture,
                        events,
                        flash,
                        sound,
                        full,
                        state.announcement.clone(),
                    )
                });
            if sound && events.clicks > 0 {
                tick::play(1., cx);
            }
            for slot in events.landed {
                if sound {
                    tick::play(landing_rate(slot, board.rows), cx);
                }
                if let Some(on_land) = self.on_land.clone() {
                    let values = values.clone();
                    window.defer(cx, move |window, cx| {
                        on_land(slot, &values[slot], window, cx)
                    });
                }
            }

            let throw = Throw {
                board,
                values: values.clone(),
                on_land: self.on_land,
                landed: labels.landed,
                sound,
            };
            let drop = {
                let (state, get_slot, max) = (state.clone(), self.get_slot, self.max_balls);
                let failed = labels.failed;
                move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
                    if state.read(cx).in_flight() >= max {
                        return;
                    }
                    let Some(get_slot) = &get_slot else {
                        let plan = Plan::new(board, || crate::env::random(cx) < 0.5);
                        return throw.start(&state, plan, window, cx);
                    };
                    let request = get_slot(window, cx);
                    let (throw, failed, here) = (throw.clone(), failed.clone(), state.downgrade());
                    let ball = state.read(cx).dropped;
                    let waiting = window.spawn(cx, async move |cx| {
                        let slot = request.await;
                        // Neither the window nor the board has to be there any more.
                        let _ = cx.update(|window, cx| {
                            let Some(state) = here.upgrade() else { return };
                            let waiting = state.update(cx, |state, cx| {
                                cx.notify();
                                if slot.is_err() {
                                    state.announcement = failed;
                                }
                                state.waiting.remove(&ball)
                            });
                            if let (Some(_), Ok(slot)) = (waiting, slot) {
                                let plan = Plan::to(board, slot, || crate::env::random(cx));
                                throw.start(&state, plan, window, cx);
                            }
                        });
                    });
                    state.update(cx, |state, cx| {
                        state.dropped += 1;
                        state.waiting.insert(ball, waiting);
                        cx.notify();
                    });
                }
            };
            let drop = Button::new("drop")
                .label(labels.drop)
                .press_scale(0.96)
                .on_click(drop);
            let toggle = |id: &'static str, on, label: SharedString, icons: [Icon; 2]| Toggle {
                id,
                on,
                label,
                icons,
            };
            root.child(crate::aria::announcement("announcement", announcement))
                .child(picture.draw())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(drop.aria_disabled(full))
                        .when(!reduce, |this| {
                            let (state, report) = (state.clone(), self.on_peg_flash_change);
                            this.child(
                                toggle(
                                    "peg-flash",
                                    flash,
                                    labels.peg_flash,
                                    [lucide::ZAP, lucide::ZAP_OFF],
                                )
                                .element(
                                    window,
                                    cx,
                                    move |on, window, cx| {
                                        set(&state, |state| state.flash = on, cx);
                                        if let Some(report) = &report {
                                            report(on, window, cx);
                                        }
                                    },
                                ),
                            )
                        })
                        .child({
                            let report = self.on_sound_change;
                            toggle(
                                "sound",
                                sound,
                                labels.sound,
                                [lucide::VOLUME_2, lucide::VOLUME_X],
                            )
                            .element(
                                window,
                                cx,
                                move |on, window, cx| {
                                    set(&state, |state| state.sound = on, cx);
                                    if let Some(report) = &report {
                                        report(on, window, cx);
                                    }
                                },
                            )
                        }),
                )
                .into_any_element()
        })
    }
}

/// Everything a ball needs besides its way.
#[derive(Clone)]
struct Throw {
    board: Board,
    values: Rc<[PlinkoValue]>,
    on_land: Option<OnLand>,
    landed: SharedString,
    sound: bool,
}

impl Throw {
    /// Lets a ball fall. With reduced motion it lands at once.
    fn start(&self, state: &Entity<State>, plan: Plan, window: &mut Window, cx: &mut App) {
        if !motion::reduced_motion(cx) {
            return state.update(cx, |state, cx| {
                state.balls.push(Ball::new(plan));
                cx.notify();
            });
        }
        let now = motion::now(cx);
        let (slot, value) = (plan.slot, &self.values[plan.slot]);
        state.update(cx, |state, cx| {
            state.slots.insert(slot, now);
            state.land(slot, value, &self.landed);
            cx.notify();
        });
        if self.sound {
            tick::play(landing_rate(slot, self.board.rows), cx);
        }
        if let Some(on_land) = &self.on_land {
            on_land(slot, value, window, cx);
        }
    }
}

fn set(state: &Entity<State>, change: impl FnOnce(&mut State), cx: &mut App) {
    state.update(cx, |state, cx| {
        change(state);
        cx.notify();
    });
}

/// Lower than a peg's in the centre, and brighter toward the edges, so that a good drop is heard.
fn landing_rate(slot: usize, rows: usize) -> f32 {
    let half = rows as f32 / 2.;
    LANDING_RATE + LANDING_SPREAD * (slot as f32 - half).abs() / half
}

/// An icon button that shows and toggles one setting.
struct Toggle {
    id: &'static str,
    on: bool,
    label: SharedString,
    icons: [Icon; 2],
}

impl Toggle {
    fn element(
        self,
        window: &mut Window,
        cx: &mut App,
        on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        let theme = *cx.theme();
        let on = self.on;
        // Muted when off: the slash alone is a thin cue.
        let color = if on {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        let color = animated((self.id, 0usize), color, Transition::CSS, window, cx);
        let [shown, hidden] = self.icons;
        let icon = if on { shown } else { hidden };
        Tooltip::new((self.id, 1usize))
            .label(self.label.clone())
            .child(
                Button::new(self.id)
                    .variant(ButtonVariant::Secondary)
                    .aria_label(self.label)
                    .toggled(on)
                    .press_scale(0.96)
                    .w_10()
                    .px_0()
                    .text_color(color)
                    .on_click(move |_, window, cx| on_toggle(!on, window, cx))
                    .child(
                        ActionSwapIcon::new("icon", if on { "on" } else { "off" }, icon)
                            .cascade()
                            .size_4(),
                    ),
            )
    }
}

// The other games' parts aren't there when only this one is.
#[cfg(test)]
#[allow(clippy::duplicate_mod)]
#[path = "../shared/casino/testing.rs"]
mod testing;
#[cfg(test)]
mod tests;

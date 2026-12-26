//! Crash.

mod balloon;
mod game;
mod labels;
mod plane;
mod scene;
mod shell;
mod tower;

pub use crate::shared::casino::format_multiplier;
pub use game::crash_point;
pub use labels::CrashLabels;

use crate::prelude::*;
use gpui::Task;
use std::rc::Rc;

type OnAuto = Rc<dyn Fn(Option<f64>, &mut Window, &mut App)>;
type OnStart = Rc<dyn Fn(u64, &mut Window, &mut App)>;
type OnCashOut = Rc<dyn Fn(f64, &mut Window, &mut App)>;
type OnCrash = Rc<dyn Fn(f64, Option<f64>, &mut Window, &mut App)>;
type OnSoundChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type GetCrashPoint = Rc<dyn Fn(&mut Window, &mut App) -> Task<gpui::Result<f64>>>;

/// Where a live round crashed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CrashReveal {
    /// The round `on_start` was given. A reveal for any other is ignored.
    pub round: u64,
    /// The multiplier it crashes at, such as 2.5 for 2.5×.
    pub value: f64,
}

impl CrashReveal {
    /// `round` is the number that `on_start` was called with, and `value` the multiplier it crashes
    /// at.
    pub const fn new(round: u64, value: f64) -> Self {
        Self { round, value }
    }
}

/// What every design takes.
struct Options {
    id: ElementId,
    /// Kept by the caller, who may have it off.
    auto: Option<Option<f64>>,
    default_auto: Option<f64>,
    on_auto_change: Option<OnAuto>,
    get_crash_point: Option<GetCrashPoint>,
    crash_at: Option<Option<CrashReveal>>,
    on_start: Option<OnStart>,
    on_cash_out: Option<OnCashOut>,
    on_crash: Option<OnCrash>,
    sound: Option<bool>,
    default_sound: bool,
    on_sound_change: Option<OnSoundChange>,
    labels: CrashLabels,
    style: StyleRefinement,
}

macro_rules! design {
    ($(#[$doc:meta])* $name:ident, $draw:path) => {
        $(#[$doc])*
        #[derive(IntoElement)]
        pub struct $name(Options);

        impl $name {
            /// A game that waits for its first round, up to 448px wide, silent and without an
            /// automatic cash out. The round and its history are kept under `id`, so it must be
            /// unique among its siblings.
            pub fn new(id: impl Into<ElementId>) -> Self {
                Self(Options {
                    id: id.into(),
                    auto: None,
                    default_auto: None,
                    on_auto_change: None,
                    get_crash_point: None,
                    crash_at: None,
                    on_start: None,
                    on_cash_out: None,
                    on_crash: None,
                    sound: None,
                    default_sound: false,
                    on_sound_change: None,
                    labels: CrashLabels::default(),
                    style: StyleRefinement::default(),
                })
            }

            /// The multiplier to cash out at by itself, or `None` to play by hand, when the caller
            /// keeps that. Applies from the next round on.
            pub fn auto_cash_out(mut self, target: Option<f64>) -> Self {
                self.0.auto = Some(target);
                self
            }

            /// The multiplier to cash out at by itself at first. Off by default.
            pub fn default_auto_cash_out(mut self, target: f64) -> Self {
                self.0.default_auto = Some(target);
                self
            }

            /// Called when another target is picked from the menu.
            pub fn on_auto_cash_out_change(
                mut self,
                handler: impl Fn(Option<f64>, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.0.on_auto_change = Some(Rc::new(handler));
                self
            }

            /// Decides where each round crashes, once as it starts: a server's answer, or
            /// `Task::ready(Ok(2.5))`. The main button says that the round is starting until it is
            /// there, for as long as that takes, and an error goes back to the start. The request is
            /// dropped if the game goes away. Anything below 1 plays as 1.
            ///
            /// Without it, chance decides with [`crash_point`], fairly. Ignored in live rounds.
            pub fn get_crash_point(
                mut self,
                point: impl Fn(&mut Window, &mut App) -> Task<gpui::Result<f64>> + 'static,
            ) -> Self {
                self.0.get_crash_point = Some(Rc::new(point));
                self
            }

            /// Plays live rounds, for a server that keeps the crash point secret until it happens.
            /// Pass `None` until then, and afterwards the round that [`on_start`](Self::on_start)
            /// was given with its crash point.
            ///
            /// A point at or below the multiplier on show crashes at once, and a cash out above it
            /// never happened: the round is lost. One still ahead means that the display is behind
            /// the server, so the flight runs out to it quickly.
            pub fn crash_at(mut self, reveal: Option<CrashReveal>) -> Self {
                self.0.crash_at = Some(reveal);
                self
            }

            /// Called as the player starts a round, before its crash point is known, with the
            /// round's number. No other game in the app has the same.
            pub fn on_start(
                mut self,
                handler: impl Fn(u64, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.0.on_start = Some(Rc::new(handler));
                self
            }

            /// Called with the multiplier when the player cashes out, by hand or not. In a live
            /// round that waits for the crash point, so it is only called for one that stands.
            pub fn on_cash_out(
                mut self,
                handler: impl Fn(f64, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.0.on_cash_out = Some(Rc::new(handler));
                self
            }

            /// Called when the round crashes, with the crash point and the cash out, or `None` if
            /// the player was still in.
            pub fn on_crash(
                mut self,
                handler: impl Fn(f64, Option<f64>, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.0.on_crash = Some(Rc::new(handler));
                self
            }

            /// Whether milestones chime, cashing out plays an arpeggio and the crash blasts, when
            /// the caller keeps that.
            pub fn sound(mut self, sound: bool) -> Self {
                self.0.sound = Some(sound);
                self
            }

            /// Whether the sound is on at first. It is off by default.
            pub fn default_sound(mut self, sound: bool) -> Self {
                self.0.default_sound = sound;
                self
            }

            /// Called when the sound button is pressed.
            pub fn on_sound_change(
                mut self,
                handler: impl Fn(bool, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.0.on_sound_change = Some(Rc::new(handler));
                self
            }

            /// Replaces the English texts.
            pub fn labels(mut self, labels: CrashLabels) -> Self {
                self.0.labels = labels;
                self
            }
        }

        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.0.style
            }
        }

        impl RenderOnce for $name {
            fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
                shell::render::<$draw>(self.0, window, cx)
            }
        }
    };
}

design!(
    /// A crash game: a paper plane flies the multiplier up a curve until it crashes. Cash out before
    /// it does. The flight goes on after a cash out, so the player sees what was left on the table.
    ///
    /// The app may decide where each round crashes, with [`get_crash_point`](Self::get_crash_point)
    /// or, for a server that keeps it secret, [`crash_at`](Self::crash_at). [`CrashBalloon`] and
    /// [`CrashTower`] are the same game in other pictures.
    ///
    /// ```
    /// # use beui::{crash::Crash, prelude::*};
    /// Crash::new("crash")
    ///     .default_auto_cash_out(2.)
    ///     .on_cash_out(|multiplier, _, _| println!("out at {multiplier}"))
    ///     .on_crash(|point, _, _, _| println!("crashed at {point}"));
    /// ```
    Crash,
    plane::Plane
);

design!(
    /// [`Crash`] as a hot-air balloon by an altimeter: the multiplier is the altitude. Cash out to
    /// bail before the envelope pops.
    CrashBalloon,
    balloon::Balloon
);

design!(
    /// [`Crash`] as a tower: a block stacks on at every 8% more, and the tower sways harder the
    /// taller it gets, until the crash topples it.
    CrashTower,
    tower::Tower
);

#[cfg(test)]
mod tests;

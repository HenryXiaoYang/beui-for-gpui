use crate::shared::casino::fill;
use gpui::SharedString;

macro_rules! labels {
    ($($name:ident: $text:literal,)*) => {
        /// The texts of a [`Mines`](super::Mines) board, for translation. Names in braces are
        /// filled in.
        #[derive(Clone, Debug, PartialEq)]
        pub struct MinesLabels {
            $(#[doc = concat!("\"", $text, "\" by default.")] pub $name: SharedString,)*
        }

        impl Default for MinesLabels {
            fn default() -> Self {
                Self { $($name: $text.into(),)* }
            }
        }
    };
}

labels! {
    label: "Mines",
    mine_count: "Mine count",
    mine_one: "{count} mine",
    mine_many: "{count} mines",
    multiplier: "Multiplier",
    multiplier_lost: "Multiplier lost",
    odds_next: "{percent}% safe · next {multiplier}",
    odds_first: "First pick {percent}% safe",
    tiles: "Tiles",
    tile: "Row {row}, column {column}, {state}",
    tile_hidden: "hidden",
    tile_gem_not_picked: "gem, not picked",
    tile_mine_not_picked: "mine, not picked",
    tile_gem_picked: "gem, pick {pick}",
    tile_mine_hit: "mine, hit",
    start: "Start",
    cash_out: "Cash out {multiplier}",
    play_again: "Play again",
    sound: "Sound",
    announce_start_failed: "The round couldn't start. Try again.",
    round_started: "Round started with {mines}.",
    gem_found: "Gem. {multiplier}.",
    mine_found: "Mine. The round is over.",
    cashed_out_at: "Cashed out at {multiplier}.",
    hide_result: "Hide result and show the board",
    round_result: "Round result",
    cashed_out: "Cashed out",
    mine_hit: "Mine hit",
    gems: "Gems",
    gems_of: "{gems} of {total}",
    mines: "Mines",
    odds_beaten: "Odds beaten",
    odds_beaten_value: "1 in {odds}",
    lost_on_pick: "Lost on pick",
}

impl MinesLabels {
    pub(super) fn mine_count(&self, count: usize) -> SharedString {
        let template = if count == 1 {
            &self.mine_one
        } else {
            &self.mine_many
        };
        fill(template, &[("count", &count.to_string())])
    }
}

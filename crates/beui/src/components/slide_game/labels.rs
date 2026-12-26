use gpui::SharedString;

macro_rules! labels {
    ($($name:ident: $text:literal,)*) => {
        /// The texts of a [`SlideGame`](super::SlideGame), for translation. Names in braces are
        /// filled in.
        #[derive(Clone, Debug, PartialEq)]
        pub struct SlideGameLabels {
            $(#[doc = concat!("\"", $text, "\" by default.")] pub $name: SharedString,)*
        }

        impl Default for SlideGameLabels {
            fn default() -> Self {
                Self { $($name: $text.into(),)* }
            }
        }
    };
}

labels! {
    label: "Slide",
    bet_amount: "Bet amount",
    halve_bet: "Halve bet",
    double_bet: "Double bet",
    target: "Target",
    win_chance: "Win chance",
    profit_on_win: "Profit on win",
    slide: "Slide",
    starting: "Starting…",
    sliding: "Sliding…",
    enter_bet: "Enter a bet",
    slide_again: "Slide again",
    recent_slides: "Recent slides",
    recent_empty: "Recent rounds show here",
    sound: "Sound",
    state_starting: "Starting",
    state_sliding: "Sliding · needs {target}",
    state_won: "Won · beat {target}",
    state_missed: "Missed · needed {target}",
    state_idle: "{chance} chance of {target} · marked cards win",
    announce_sliding: "Sliding. Target {target}.",
    announce_failed: "Couldn't start the round. Try again.",
    announce_win: "Landed on {result}. Win, target {target}.",
    announce_loss: "Landed on {result}. Loss, target {target}.",
}

use gpui::SharedString;

macro_rules! labels {
    ($($name:ident: $text:literal,)*) => {
        /// The texts of the Crash games, for translation. Names in braces are filled in.
        #[derive(Clone, Debug, PartialEq)]
        pub struct CrashLabels {
            $(#[doc = concat!("\"", $text, "\" by default.")] pub $name: SharedString,)*
        }

        impl Default for CrashLabels {
            fn default() -> Self {
                Self { $($name: $text.into(),)* }
            }
        }
    };
}

labels! {
    region: "Crash",
    recent_crashes: "Recent crashes",
    recent_empty: "Recent rounds show here",
    sound: "Sound",
    auto: "Auto",
    auto_off: "Off",
    start: "Start",
    starting: "Starting…",
    cash_out: "Cash out {multiplier}",
    crashing: "Crashing…",
    skip: "Skip to crash",
    waiting: "Waiting for crash",
    play_again: "Play again",
    state_ready: "Ready",
    state_starting: "Starting",
    state_flying: "In flight",
    state_cashed_out: "Cashed out",
    state_crashed: "Crashed",
    status_idle: "Start a round",
    status_flying: "Cash out before it crashes",
    status_auto: "Auto cash out at {multiplier}",
    status_close_call: "Crashed at {multiplier}, a close call",
    status_flew_on: "It flew on to {multiplier}",
    status_short: "Short of your {target} target",
    status_still_in: "You were still in",
    cashed_badge: "Cashed out {multiplier}",
    announce_starting: "Starting round.",
    announce_started: "Round started.",
    announce_started_auto: "Round started. Auto cash out at {multiplier}.",
    announce_start_failed: "The round couldn't start. Try again.",
    announce_cashed_out: "Cashed out at {multiplier}.",
    announce_crashed: "Crashed at {multiplier}.",
    announce_lost: "Crashed at {multiplier}. The round is lost.",
    result: "Round result",
    hide_result: "Hide result and show the flight",
    crashed_at: "Crashed at",
    flight: "Flight",
    seconds: "{seconds}s",
    odds_beaten: "Odds beaten",
    odds: "1 in {odds}",
    left_at: "You left at",
    auto_target: "Auto target",
    auto_mark: "Auto {multiplier}",
    target_mark: "target",
    target_mark_value: "target {multiplier}",
    last_mark: "Last {multiplier}",
    target_mark_tower: "Target {multiplier}",
}

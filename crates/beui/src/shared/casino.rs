//! Pieces of the casino games, and their sounds: `components/motion/casino/game-parts.tsx` and
//! `lib/game-sounds.ts`.

pub(crate) mod eyebrow;
pub(crate) mod history;
pub(crate) mod sounds;
#[cfg(test)]
pub(crate) mod testing;
pub(crate) mod ticket;

pub(crate) use eyebrow::{Eyebrow, RoundState};
pub(crate) use history::History;

use crate::{
    action_swap::ActionSwapIcon,
    button::{Button, ButtonVariant},
    format::{NumberFormat, to_fixed},
    palette,
    prelude::*,
    tooltip::Tooltip,
};
use gpui::{Entity, Task};
use std::{pin::Pin, task::Poll};

/// Presses this soon after a round starts or ends, in seconds, are the same press repeated.
pub(crate) const PRESS_GUARD: f64 = 0.4;
pub(crate) const EXIT: Transition = Transition::tween(0.12, Ease::OUT);
/// Seconds a loss shakes the readout for.
pub(crate) const SHAKE_SECONDS: f32 = 0.3;

/// Status lines and markers swap on a spring with no bounce.
pub(crate) fn swap() -> Transition {
    Transition::spring_for(0.3, 0.)
}

/// The primary color for small text: a shade darker on light surfaces and lighter on dark ones.
pub(crate) fn primary_text(cx: &App) -> Hsla {
    let theme = cx.theme();
    if theme.dark {
        mix(theme.primary, gpui::white(), 0.2)
    } else {
        mix(theme.primary, gpui::black(), 0.25)
    }
}

/// How hot a multiplier reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Heat {
    Cool,
    Warm,
    Hot,
    /// For games that mark 100 and up.
    Jackpot,
}

impl Heat {
    /// Cool under 2, warm to 10, hot beyond.
    pub(crate) fn of(multiplier: f64) -> Self {
        if multiplier >= 10. {
            Self::Hot
        } else if multiplier >= 2. {
            Self::Warm
        } else {
            Self::Cool
        }
    }

    fn ink(self, cx: &App) -> Option<Hsla> {
        let [light, dark] = match self {
            Self::Cool => return None,
            Self::Warm => [palette::EMERALD_700, palette::EMERALD_400],
            Self::Hot => [palette::AMBER_700, palette::AMBER_400],
            Self::Jackpot => [palette::ROSE_700, palette::ROSE_400],
        };
        Some(if cx.theme().dark { dark } else { light }.into())
    }

    /// The color of a readout.
    pub(crate) fn text(self, cx: &App) -> Hsla {
        self.ink(cx).unwrap_or(cx.theme().foreground)
    }

    /// The background and text of a pill.
    pub(crate) fn pill(self, cx: &App) -> [Hsla; 2] {
        let theme = cx.theme();
        let ink = self.ink(cx).unwrap_or(theme.muted_foreground);
        let fill = match self {
            Self::Cool => return [alpha(theme.foreground, 0.05), ink],
            Self::Warm => palette::EMERALD_500,
            Self::Hot => palette::AMBER_500,
            Self::Jackpot => palette::ROSE_500,
        };
        [alpha(fill, 0.15), ink]
    }
}

/// Large values: compact up to trillions, then scientific. Truncated, never rounded up.
fn format_large(multiplier: f64) -> String {
    if multiplier < 1e15 {
        return NumberFormat::new()
            .compact()
            .max_decimals(1)
            .truncate()
            .format(multiplier);
    }
    let text = format!("{multiplier:.6e}");
    let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    let mantissa = mantissa.parse::<f64>().unwrap_or(1.);
    format!("{}e{exponent}", (mantissa * 10.).floor() / 10.)
}

/// Floors to two decimals, the precision every game settles at. The 1e-9 keeps 2.3 from flooring
/// to 2.29.
pub(crate) fn floor2(value: f64) -> f64 {
    (value * 100. + 1e-9).floor() / 100.
}

/// A multiplier's number without the sign: 2.50, or shortened when large, as 12.5K and 1.4e20.
pub(crate) fn format_odds(multiplier: f64) -> String {
    if multiplier < 10_000. {
        to_fixed(multiplier, 2)
    } else {
        format_large(multiplier)
    }
}

/// A multiplier as the casino games show it: 2.50×, or shortened when large, as 12.5K× and 1.4e20×.
pub fn format_multiplier(multiplier: f64) -> String {
    format!("{}×", format_odds(multiplier))
}

/// Scale and menu labels: 1.5×, 2×, 1.2K×.
pub(crate) fn format_short(multiplier: f64) -> String {
    if multiplier < 1000. {
        let rounded: f64 = to_fixed(multiplier, 2).parse().unwrap_or(multiplier);
        format!("{rounded}×")
    } else {
        format!("{}×", format_large(multiplier))
    }
}

/// Fills in the names in braces of a translatable text.
pub(crate) fn fill(template: &str, values: &[(&str, &str)]) -> SharedString {
    values
        .iter()
        .fold(template.to_owned(), |text, (name, value)| {
            text.replace(&format!("{{{name}}}"), value)
        })
        .into()
}

/// Calls `then` with the answer to `request`: at once if it is there already, or else when it comes,
/// unless the game has gone by then. Hold on to the task that waits for it. If that is dropped, so
/// is the request.
pub(crate) fn answered<S: 'static, T: Unpin + 'static>(
    mut request: Task<gpui::Result<T>>,
    state: &Entity<S>,
    cx: &mut App,
    then: impl FnOnce(Entity<S>, gpui::Result<T>, &mut App) + 'static,
) -> Option<Task<()>> {
    let mut once = std::task::Context::from_waker(std::task::Waker::noop());
    if let Poll::Ready(answer) = Pin::new(&mut request).poll(&mut once) {
        then(state.clone(), answer, cx);
        return None;
    }
    let state = state.downgrade();
    Some(cx.spawn(async move |cx| {
        let answer = request.await;
        cx.update(|cx| {
            if let Some(state) = state.upgrade() {
                then(state, answer, cx);
            }
        });
    }))
}

/// Which way the speaker of a sound button faces.
fn speaker(on: bool) -> ActionSwapIcon {
    let (value, icon) = if on {
        ("on", lucide::VOLUME_2)
    } else {
        ("off", lucide::VOLUME_X)
    };
    ActionSwapIcon::new("speaker", value, icon)
        .cascade()
        .size_4()
}

/// The sound toggle in a game card's header.
pub(crate) fn sound_toggle(
    on: bool,
    label: SharedString,
    window: &mut Window,
    cx: &mut App,
    on_toggle: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let theme = *cx.theme();
    let pointer = pointer("sound-pointer", window, cx);
    let color = if on || pointer.hovered {
        theme.foreground
    } else {
        theme.muted_foreground
    };
    let color = animated("sound-color", color, Transition::CSS, window, cx);
    let button = Button::new("sound")
        .variant(ButtonVariant::Ghost)
        .aria_label(label.clone())
        .toggled(on)
        .press_scale(0.96)
        .size_8()
        .px_0()
        .text_color(color)
        .on_click(move |_, window, cx| on_toggle(window, cx))
        .child(speaker(on));
    pointer
        .track(div().id("sound-hover").flex_none())
        .child(Tooltip::new("sound-tip").label(label).child(button))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multipliers_read_as_beuis_do() {
        assert_eq!(format_multiplier(2.5), "2.50×");
        assert_eq!(format_multiplier(10_960.), "10.9K×");
        assert_eq!(format_multiplier(1e100), "1e100×");
        assert_eq!(format_multiplier(1.49e20), "1.4e20×");
        assert_eq!(format_short(1.5), "1.5×");
        assert_eq!(format_short(2.), "2×");
        assert_eq!(format_short(1250.), "1.2K×");
        assert_eq!(floor2(2.3), 2.3);
        assert_eq!(floor2(1.999), 1.99);
    }

    #[test]
    fn heat_has_three_steps() {
        assert_eq!(Heat::of(1.99), Heat::Cool);
        assert_eq!(Heat::of(2.), Heat::Warm);
        assert_eq!(Heat::of(10.), Heat::Hot);
    }

    #[test]
    fn names_in_braces_are_filled_in() {
        assert_eq!(
            fill("{gems} of {total}", &[("gems", "3"), ("total", "22")]),
            "3 of 22"
        );
    }
}

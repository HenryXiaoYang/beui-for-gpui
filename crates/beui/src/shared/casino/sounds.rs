//! Gem chimes that climb with a streak, a mine's blast and a cash-out arpeggio.

use crate::sound::{FilterKind, NoiseBurst, Sound, Tone, Voice, Wave};
use gpui::App;

/// beUI's level for games, 0.12, over the engine's own.
const LEVEL: f32 = 0.75;
/// beUI's attack climbs exponentially over 5ms, and is heard only in the last of them.
const ATTACK: f32 = 0.001;
const ONSET: f32 = 0.004;
/// The first chime, G5. Pentatonic steps from it keep any run of gems in key.
const BASE: f32 = 783.99;
const SCALE: [usize; 5] = [0, 2, 4, 7, 9];

/// A pitched tone that is silent again `duration` after `at`.
fn tone(voice: &mut Voice, wave: Wave, freq: f32, at: f32, duration: f32, gain: f32) {
    voice.tone(Tone {
        wave,
        freq,
        at: at + ONSET,
        attack: ATTACK,
        decay: duration - ONSET - ATTACK,
        gain: gain * LEVEL,
        ..Default::default()
    });
}

/// Glassy: a sine with a quiet triangle an octave up.
fn chime(voice: &mut Voice, at: f32) {
    tone(voice, Wave::Sine, BASE, at, 0.18, 0.9);
    tone(voice, Wave::Triangle, BASE * 2., at, 0.12, 0.15);
}

/// A sparkle a fifth above answers the chime.
fn sparkle(voice: &mut Voice, at: f32) {
    tone(voice, Wave::Sine, BASE * 1.5, at + 0.05, 0.1, 0.25);
}

const GEM: Sound = Sound::new("Gem", 0.18, |voice| chime(voice, 0.)).room(0.);
const GEM_STREAK: Sound = Sound::new("Gem", 0.18, |voice| {
    chime(voice, 0.);
    sparkle(voice, 0.);
})
.room(0.);
/// Waits for the two notes that lead in.
const GEM_FIFTH: Sound = Sound::new("Gem", 0.24, |voice| {
    chime(voice, 0.06);
    sparkle(voice, 0.06);
})
.room(0.);
const LEAD_IN: [Sound; 2] = [
    Sound::new("Lead-in", 0.08, |voice| {
        tone(voice, Wave::Sine, BASE, 0., 0.08, 0.35)
    })
    .room(0.),
    Sound::new("Lead-in", 0.11, |voice| {
        tone(voice, Wave::Sine, BASE, 0.03, 0.08, 0.35)
    })
    .room(0.),
];

const MINE: Sound = Sound::new("Mine", 0.45, |voice| {
    // beUI's noise also fades by itself, so together they fall quicker than its envelope.
    voice.noise(NoiseBurst {
        filter: FilterKind::Lowpass,
        freq: 1600.,
        to: Some(212.),
        attack: 0.0005,
        decay: 0.37,
        gain: 1.1 * LEVEL,
        ..Default::default()
    });
    voice.tone(Tone {
        freq: 110.,
        to: Some(42.),
        glide: Some(0.3),
        attack: 0.0005,
        decay: 0.32,
        gain: 1.4 * LEVEL,
        ..Default::default()
    });
})
.room(0.);

/// A rising major arpeggio that ends on a held shimmer.
const CASH_OUT: Sound = Sound::new("Cash out", 0.68, |voice| {
    for (at, freq) in [(0., 523.25), (0.06, 659.25), (0.12, 783.99)] {
        tone(voice, Wave::Triangle, freq, at, 0.14, 0.6);
    }
    tone(voice, Wave::Triangle, 1046.5, 0.18, 0.45, 0.6);
    tone(voice, Wave::Sine, 2093., 0.18, 0.5, 0.15);
})
.room(0.);

/// How much higher than the first chime a step of the scale is.
fn step(step: usize) -> f32 {
    let semitones = SCALE[step % SCALE.len()] + step / SCALE.len() * 12;
    2f32.powf(semitones as f32 / 12.)
}

/// A gem; `streak` counts gems in a row, from 1. Each climbs the scale, up to two octaves, and
/// every fifth leads in with a quick run.
pub(crate) fn gem(streak: usize, cx: &mut App) {
    let fifth = streak.is_multiple_of(5);
    if fifth {
        for (nth, note) in LEAD_IN.iter().enumerate() {
            note.play_with(1., step((streak + nth).saturating_sub(3)), cx);
        }
    }
    let sound = match streak {
        _ if fifth => GEM_FIFTH,
        0..3 => GEM,
        _ => GEM_STREAK,
    };
    let pitch = step(streak.saturating_sub(1).min(SCALE.len() * 2));
    sound.play_with(1., pitch, cx);
}

pub(crate) fn mine(cx: &mut App) {
    MINE.play(cx);
}

pub(crate) fn cash_out(cx: &mut App) {
    CASH_OUT.play(cx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_streak_climbs_the_scale() {
        assert_eq!(step(0), 1.);
        assert!((step(5) - 2.).abs() < 1e-5);
        assert!((step(10) - 4.).abs() < 1e-5);
        assert!((step(1) * BASE - 880.).abs() < 0.1);
    }

    #[test]
    fn sounds_are_as_loud_as_beuis() {
        let peak = |sound: Sound| {
            let samples = sound.render(1., 1., 1);
            samples.iter().fold(0f32, |a, b| a.max(b.abs()))
        };
        // Its gains times 0.12, where the sine and the triangle don't quite meet.
        assert!((0.09..0.13).contains(&peak(GEM)), "{}", peak(GEM));
        assert!((0.12..0.25).contains(&peak(MINE)), "{}", peak(MINE));
        assert!((0.06..0.1).contains(&peak(CASH_OUT)), "{}", peak(CASH_OUT));
    }
}

//! The dry mechanical detent that wheels, reels and pegs make: `lib/tick-sound.ts`.

use crate::sound::{FilterKind, NoiseBurst, Sound, Tone, Voice};
use gpui::App;

/// Level that a mode of gain 1 has here, so that the whole tick peaks at beUI's 0.9 * 0.055.
const LEVEL: f32 = 0.55;
/// `ln(1 / 0.0001)`: the engine's decays end at that level, and beUI's are time constants.
const FALL: f32 = 9.21;

/// Inharmonic modes make it a tiny impact instead of a beep. beUI starts the upper two part way
/// through their wave; here the others start that much later.
///
/// beUI plays its tick slower to make it lower, which makes it longer as well: `PERCENT` of the speed.
const fn tick<const PERCENT: u8>() -> Sound {
    Sound::new("Tick", 0.016 * 100. / PERCENT as f32, ring::<PERCENT>).room(0.)
}

fn ring<const PERCENT: u8>(voice: &mut Voice) {
    let longer = 100. / f32::from(PERCENT);
    for (freq, constant, gain, at) in [
        (980., 0.0038, 0.5, 0.000_063_5),
        (1820., 0.0024, 0.3, 0.),
        (3160., 0.00115, 0.12, 0.),
    ] {
        let gain: f32 = gain * LEVEL;
        voice.tone(Tone {
            freq,
            at: at * longer,
            attack: 0.000_12 * longer,
            decay: constant * (FALL + gain.ln()) * longer,
            gain,
            ..Default::default()
        });
    }
    voice.noise(NoiseBurst {
        filter: FilterKind::Highpass,
        freq: 5000.,
        q: 0.7,
        attack: 0.000_12 * longer,
        decay: 0.0022 * longer,
        gain: 0.015,
        ..Default::default()
    });
}

/// Plays one tick. A `rate` below 1 is lower, above 1 higher.
pub(crate) fn play(rate: f32, cx: &mut App) {
    let sound = match rate {
        0.9.. => tick::<100>(),
        0.8.. => tick::<85>(),
        0.7.. => tick::<75>(),
        0.6.. => tick::<65>(),
        _ => tick::<55>(),
    };
    sound.play_with(1., rate, cx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tick_is_as_loud_and_as_short_as_beuis() {
        let samples = tick::<100>().render(1., 1., 1);
        let peak = |s: &[f32]| s.iter().fold(0f32, |a, b| a.max(b.abs()));
        assert!(
            (peak(&samples) - 0.0495).abs() < 0.005,
            "{}",
            peak(&samples)
        );
        // 16 ms of stereo at 48 kHz.
        assert!(peak(&samples[1536..]) < 0.001, "{}", peak(&samples[1536..]));
        // Played at half the speed it still sounds where that one is over.
        let slow = tick::<55>().render(1., 0.55, 1);
        assert!(peak(&slow[1536..]) > 0.001, "{}", peak(&slow[1536..]));
    }
}

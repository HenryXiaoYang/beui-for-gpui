//! The dry mechanical detent that wheels, reels and pegs make: `lib/tick-sound.ts`.

use crate::sound::{FilterKind, NoiseBurst, Sound, Tone, Voice};
use gpui::App;

/// Level that a mode of gain 1 has here, so that the whole tick peaks at beUI's 0.9 * 0.055.
const LEVEL: f32 = 0.55;
/// `ln(1 / 0.0001)`: the engine's decays end at that level, and beUI's are time constants.
const FALL: f32 = 9.21;

/// Inharmonic modes make it a tiny impact instead of a beep. beUI starts the upper two part way
/// through their wave; here the others start that much later.
const TICK: Sound = Sound::new("Tick", 0.016, |voice: &mut Voice| {
    for (freq, constant, gain, at) in [
        (980., 0.0038, 0.5, 0.000_063_5),
        (1820., 0.0024, 0.3, 0.),
        (3160., 0.00115, 0.12, 0.),
    ] {
        let gain: f32 = gain * LEVEL;
        voice.tone(Tone {
            freq,
            at,
            attack: 0.000_12,
            decay: constant * (FALL + gain.ln()),
            gain,
            ..Default::default()
        });
    }
    voice.noise(NoiseBurst {
        filter: FilterKind::Highpass,
        freq: 8000.,
        q: 0.7,
        attack: 0.000_12,
        decay: 0.0022,
        gain: 0.04,
        ..Default::default()
    });
})
.room(0.);

/// Plays one tick. A `rate` below 1 is lower, above 1 higher.
pub(crate) fn play(rate: f32, cx: &mut App) {
    TICK.play_with(1., rate, cx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tick_is_as_loud_and_as_short_as_beuis() {
        let samples = TICK.render(1., 1., 1);
        let peak = |s: &[f32]| s.iter().fold(0f32, |a, b| a.max(b.abs()));
        assert!(
            (peak(&samples) - 0.0495).abs() < 0.005,
            "{}",
            peak(&samples)
        );
        // 16 ms of stereo at 48 kHz.
        assert!(peak(&samples[1536..]) < 0.001, "{}", peak(&samples[1536..]));
    }
}

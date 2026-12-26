//! The sounds of a book: noise shaped by a filter, over a short low body.

use crate::sound::{FilterKind, NoiseBurst, Sound, Tone, Voice};

/// A finger catches the spine, the book drags out against its neighbours and lands face-on.
pub(super) const PULL: Sound = Sound::new("Book pull", 0.33, |voice| {
    burst(
        voice,
        FilterKind::Highpass,
        3200.,
        0.8,
        0.,
        0.001,
        0.012,
        0.3,
    );
    friction(voice, [850., 2000.], 0.7, 0.008, 0.05, 0.17, 0.75);
    // When the cover has come round.
    let land = 0.2;
    burst(
        voice,
        FilterKind::Lowpass,
        1100.,
        0.5,
        land,
        0.002,
        0.06,
        0.45,
    );
    body(voice, 190., land, 0.07, 0.22);
})
.room(0.);

/// The same friction going back in, and a woody tock as the book seats.
pub(super) const PUSH: Sound = Sound::new("Book push", 0.35, |voice| {
    friction(voice, [1800., 750.], 0.7, 0., 0.04, 0.17, 0.65);
    let seat = 0.22;
    burst(
        voice,
        FilterKind::Highpass,
        2200.,
        0.8,
        seat,
        0.001,
        0.01,
        0.35,
    );
    burst(
        voice,
        FilterKind::Lowpass,
        600.,
        0.6,
        seat,
        0.002,
        0.08,
        0.75,
    );
    body(voice, 115., seat, 0.09, 0.4);
})
.room(0.);

/// A finger running along the spines, a little different each time.
pub(super) const TAP: Sound = Sound::new("Book tap", 0.07, |voice| {
    friction(voice, [3050., 1800.], 0.8, 0., 0.004, 0.04, 0.3);
})
.vary(0.15)
.room(0.);

/// beUI plays books at a gain of 0.2, and the sound engine plays at 0.16.
const LOUDER: f32 = 0.2 / 0.16;
/// Where the sound engine's decays end.
const SILENT: f32 = 0.0001;

/// Web Audio's `setTargetAtTime(0, _, decay / 3)` falls at a rate that doesn't depend on the gain,
/// and the engine's decays reach the same end from any gain. This is how long the latter takes.
fn full_decay(decay: f32, gain: f32) -> f32 {
    decay / 3. * (gain / SILENT).ln()
}

#[expect(clippy::too_many_arguments)]
fn burst(
    voice: &mut Voice,
    filter: FilterKind,
    freq: f32,
    q: f32,
    at: f32,
    attack: f32,
    decay: f32,
    gain: f32,
) {
    let gain = gain * LOUDER;
    voice.noise(NoiseBurst {
        filter,
        freq,
        to: None,
        q,
        at,
        attack,
        decay: full_decay(decay, gain),
        gain,
    });
}

/// Length of a grain, over which cloth on wood sticks or slips.
const GRAIN: f32 = 0.003;

/// Noise whose loudness wanders from grain to grain, with the odd louder catch, through a band that
/// sweeps over `freq`. Smooth noise would sound like air.
fn friction(
    voice: &mut Voice,
    freq: [f32; 2],
    q: f32,
    at: f32,
    attack: f32,
    decay: f32,
    gain: f32,
) {
    for (n, (start, level)) in grains(attack, decay).enumerate() {
        // Neighbouring grains overlap, and add up to the power of one steady noise.
        let gain = level * catch(n) * gain * LOUDER * 2f32.sqrt();
        if gain <= SILENT {
            continue;
        }
        let swept = (start / (attack + decay)).min(1.);
        voice.noise(NoiseBurst {
            filter: FilterKind::Bandpass,
            freq: freq[0] * (freq[1] / freq[0]).powf(swept),
            to: None,
            q,
            at: at + start,
            attack: GRAIN / 3.,
            decay: full_decay(GRAIN * 3., gain),
            gain,
        });
    }
}

/// When each grain starts and how loud the whole is then.
fn grains(attack: f32, decay: f32) -> impl Iterator<Item = (f32, f32)> {
    let count = ((attack + decay * 1.6) / GRAIN).ceil() as usize;
    (0..count).map(move |n| {
        let start = n as f32 * GRAIN;
        let level = if start < attack {
            (start + GRAIN / 2.).min(attack) / attack
        } else {
            (-3. * (start - attack) / decay).exp()
        };
        (start, level)
    })
}

/// How loud grain `n` is next to the others.
fn catch(n: usize) -> f32 {
    // Any fixed sequence that looks like chance.
    let at = |salt: usize| ((n + salt) as f32 * 0.618_034).fract();
    if (at(7) * 100.) % 1. < 0.06 {
        1.5
    } else {
        0.3 + 0.7 * ((at(1) * 57.).fract())
    }
}

/// The hollow of a board or a shelf, which settles a touch flat.
fn body(voice: &mut Voice, freq: f32, at: f32, decay: f32, gain: f32) {
    voice.tone(Tone {
        freq,
        to: Some(freq * 0.88),
        glide: Some(decay),
        at,
        attack: 0.003,
        decay: decay - 0.003,
        gain: gain * LOUDER,
        ..Default::default()
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sounds_are_audible_and_don_t_clip() {
        for sound in [PULL, PUSH, TAP] {
            let samples = sound.render(1., 1., 7);
            let peak = samples.iter().fold(0f32, |peak, s| peak.max(s.abs()));
            assert!((0.005..0.9).contains(&peak), "{}: {peak}", sound.name);
            let end = samples.len() as f32 / 2. / 48_000.;
            assert!(end < 0.8, "{} lasts {end}s", sound.name);
        }
    }

    #[test]
    fn a_decay_is_down_by_26_decibels_at_its_length() {
        for gain in [0.3, 0.9] {
            let left = (SILENT / gain).powf(0.1 / full_decay(0.1, gain));
            assert!((left - (-3f32).exp()).abs() < 1e-4);
        }
    }
}

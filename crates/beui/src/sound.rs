//! beUI's sound engine: every sound is a short recipe, synthesized the moment it is asked for.
//!
//! A port of `lib/sounds/engine.ts`, whose Web Audio graph is rendered to a buffer here. Recipes
//! describe a tap the way it is made: a contact click, a body that rings at a few partials of a
//! material, and a little of a small room behind it.

use crate::env::random;
use gpui::{App, Global};
use std::{f32::consts::TAU, sync::OnceLock};

const RATE: f32 = 48_000.;
/// Keeps a sum of voices well under clipping at volume 1.
const MASTER_GAIN: f32 = 0.16;
const SILENT: f32 = 0.0001;
/// Time a strike or bend takes to settle onto its pitch.
const SETTLE: f32 = 0.015;

/// App-wide sound settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundSettings {
    /// `false` mutes every beUI sound.
    pub enabled: bool,
    /// 0 to 1, scales every beUI sound.
    pub volume: f32,
}

impl Default for SoundSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            volume: 1.,
        }
    }
}

impl Global for SoundSettings {}

impl SoundSettings {
    /// Applies to every sound from now on. Without it sounds are on, at full volume.
    pub fn set(self, cx: &mut App) {
        cx.set_global(self);
    }
}

/// A sound's recipe. Make your own as a constant and [`play`](Sound::play) it.
#[derive(Clone, Copy, Debug)]
pub struct Sound {
    /// Display name, like "Tap".
    pub name: &'static str,
    /// Length in seconds; the room tail rings a little past it.
    pub duration: f32,
    /// Random pitch spread per play (0.04 is ±4%), so repeats don't sound stamped.
    pub vary: f32,
    /// How much of the small room the sound is played in, from 0 (dry) to 1.
    pub room: f32,
    /// Adds the sound's layers to the voice on each play.
    pub build: fn(&mut Voice),
}

impl Sound {
    /// A sound of `duration` seconds that `build` puts together, with [`room`](Self::room) at 0.12
    /// and no [`vary`](Self::vary).
    pub const fn new(name: &'static str, duration: f32, build: fn(&mut Voice)) -> Self {
        Self {
            name,
            duration,
            vary: 0.,
            room: 0.12,
            build,
        }
    }

    /// Plays it a little higher or lower each time: 0.04 is up to 4% either way.
    pub const fn vary(mut self, spread: f32) -> Self {
        self.vary = spread;
        self
    }

    /// How much of a small room is heard around it, from 0 to 1.
    pub const fn room(mut self, amount: f32) -> Self {
        self.room = amount;
        self
    }

    /// Never waits: a thread of its own makes the sound and opens the audio device, which it lets
    /// go of after 10 seconds without one. Without a device nothing is heard.
    ///
    /// A task plays one through its context, and so follows the [`SoundSettings`] too:
    ///
    /// ```
    /// # use beui::sound::{Click, Sound};
    /// const DONE: Sound = Sound::new("Done", 0.05, |voice| voice.click(Click::default()));
    ///
    /// fn work(cx: &mut gpui::App) {
    ///     let work = cx.background_executor().spawn(async { /* .. */ });
    ///     cx.spawn(async move |cx| {
    ///         work.await;
    ///         cx.update(|cx| DONE.play(cx));
    ///     })
    ///     .detach();
    /// }
    /// ```
    pub fn play(&self, cx: &mut App) {
        self.play_with(1., 1., cx);
    }

    /// `volume` is 0 to 1 and `pitch` multiplies the designed pitch.
    pub fn play_with(&self, volume: f32, pitch: f32, cx: &mut App) {
        let settings = cx
            .try_global::<SoundSettings>()
            .copied()
            .unwrap_or_default();
        let volume = volume * settings.volume.clamp(0., 1.);
        if !settings.enabled || !(volume > 0. && pitch > 0.) {
            return;
        }
        let spread = 1. + (random(cx) * 2. - 1.) * self.vary;
        let seed = (random(cx) * u32::MAX as f32) as u32;
        output::play(*self, volume, pitch * spread, seed);
    }

    /// The sound as interleaved stereo samples at 48 kHz, for playing or drawing it.
    pub fn render(&self, volume: f32, pitch: f32, seed: u32) -> Vec<f32> {
        let mut voice = Voice {
            samples: Vec::new(),
            pitch,
            noise: Noise(seed | 1),
        };
        (self.build)(&mut voice);
        let gain = MASTER_GAIN * volume;
        let dry: Vec<f32> = voice.samples.iter().map(|s| s * gain).collect();
        if self.room <= 0. || dry.is_empty() {
            return dry.iter().flat_map(|s| [*s, *s]).collect();
        }
        room::apply(&dry, self.room)
            .into_iter()
            .enumerate()
            .flat_map(|(i, (l, r))| {
                let dry = dry.get(i).copied().unwrap_or(0.);
                [dry + l, dry + r]
            })
            .collect()
    }
}

/// How a material rings: partials as (frequency ratio, level), and how fast high ones die.
#[derive(Clone, Copy, Debug)]
pub struct Material {
    /// The tones it rings with, as (times the struck pitch, loudness).
    pub partials: &'static [(f32, f32)],
    /// Higher partials decay in `decay / ratio ^ damping`; wood is high, metal low.
    pub damping: f32,
}

impl Material {
    /// Dull and short.
    pub const WOOD: Self = Self::new(&[(1., 1.), (2.76, 0.3), (5.4, 0.08)], 1.3);
    /// Short, a little brighter than wood. What a [`Strike`] hits by default.
    pub const PLASTIC: Self = Self::new(&[(1., 1.), (2.43, 0.4), (4.86, 0.14)], 0.9);
    /// Bright, and rings on.
    pub const GLASS: Self = Self::new(&[(1., 1.), (2.32, 0.42), (4.25, 0.2), (6.63, 0.08)], 0.55);
    /// The brightest, which rings the longest.
    pub const METAL: Self = Self::new(&[(1., 1.), (2.76, 0.5), (5.4, 0.26), (8.93, 0.1)], 0.4);
    /// A soft mallet on a bar, as of a marimba.
    pub const MALLET: Self = Self::new(&[(1., 1.), (3.99, 0.2), (9.14, 0.05)], 0.8);
    /// A bell, with a clear octave above its pitch.
    pub const BELL: Self = Self::new(&[(1., 1.), (2., 0.34), (2.76, 0.2), (5.4, 0.07)], 0.5);

    /// A material of your own. Pairs are (times the struck pitch, loudness); see
    /// [`damping`](Self::damping).
    pub const fn new(partials: &'static [(f32, f32)], damping: f32) -> Self {
        Self { partials, damping }
    }
}

/// The shape of an oscillator's wave, from soft to harsh: sine, triangle, square, sawtooth.
#[allow(missing_docs)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Wave {
    #[default]
    Sine,
    Triangle,
    Square,
    Sawtooth,
}

/// A plain oscillator with an attack, a decay and an optional glide. Times are in seconds.
#[derive(Clone, Copy, Debug)]
pub struct Tone {
    /// A sine by default.
    pub wave: Wave,
    /// Its pitch in Hz. 440 by default.
    pub freq: f32,
    /// End frequency; glides from `freq` over `glide`.
    pub to: Option<f32>,
    /// Defaults to the attack plus decay.
    pub glide: Option<f32>,
    /// Starts this many times higher and settles in about 15 ms, like a struck object.
    pub bend: Option<f32>,
    /// When it starts, in seconds from the start of the sound.
    pub at: f32,
    /// How long it takes to get loud. 2 ms by default.
    pub attack: f32,
    /// How long it takes to fade after that. 0.1 seconds by default.
    pub decay: f32,
    /// How loud it gets. 1 by default.
    pub gain: f32,
}

impl Default for Tone {
    fn default() -> Self {
        Self {
            wave: Wave::Sine,
            freq: 440.,
            to: None,
            glide: None,
            bend: None,
            at: 0.,
            attack: 0.002,
            decay: 0.1,
            gain: 1.,
        }
    }
}

/// What a filter lets through of a [`NoiseBurst`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FilterKind {
    /// What is around its frequency.
    #[default]
    Bandpass,
    /// What is below it.
    Lowpass,
    /// What is above it.
    Highpass,
}

/// A burst of filtered white noise.
#[derive(Clone, Copy, Debug)]
pub struct NoiseBurst {
    /// A band pass by default.
    pub filter: FilterKind,
    /// The filter's frequency in Hz. 1000 by default.
    pub freq: f32,
    /// End filter frequency; sweeps from `freq` over the decay.
    pub to: Option<f32>,
    /// How narrow the filter is. 1 by default; higher sounds more like a tone.
    pub q: f32,
    /// When it starts, in seconds from the start of the sound.
    pub at: f32,
    /// How long it takes to get loud. 2 ms by default.
    pub attack: f32,
    /// How long it takes to fade after that. 0.1 seconds by default.
    pub decay: f32,
    /// How loud it gets. 1 by default.
    pub gain: f32,
}

impl Default for NoiseBurst {
    fn default() -> Self {
        Self {
            filter: FilterKind::Bandpass,
            freq: 1000.,
            to: None,
            q: 1.,
            at: 0.,
            attack: 0.002,
            decay: 0.1,
            gain: 1.,
        }
    }
}

/// The contact of a tap: a few milliseconds of band-passed noise with an instant attack.
#[derive(Clone, Copy, Debug)]
pub struct Click {
    /// 1 to 2 kHz is a soft knock, 3 to 5 kHz a crisp click.
    pub freq: f32,
    /// How narrow the band is. 2 by default.
    pub q: f32,
    /// When it starts, in seconds from the start of the sound.
    pub at: f32,
    /// How long it takes to fade. 5 ms by default.
    pub decay: f32,
    /// How loud it is. 1 by default.
    pub gain: f32,
}

impl Default for Click {
    fn default() -> Self {
        Self {
            freq: 2000.,
            q: 2.,
            at: 0.,
            decay: 0.005,
            gain: 1.,
        }
    }
}

/// A struck object: one partial per mode of its material, each with its own decay.
#[derive(Clone, Copy, Debug)]
pub struct Strike {
    /// Its pitch in Hz. 440 by default.
    pub freq: f32,
    /// What is struck. [`Material::PLASTIC`] by default.
    pub material: Material,
    /// How many times higher it starts, before it settles in about 15 ms. 1.01 by default.
    pub bend: f32,
    /// When it is struck, in seconds from the start of the sound.
    pub at: f32,
    /// How long its lowest tone takes to fade. 0.1 seconds by default.
    pub decay: f32,
    /// How loud it is. 1 by default.
    pub gain: f32,
}

impl Default for Strike {
    fn default() -> Self {
        Self {
            freq: 440.,
            material: Material::PLASTIC,
            bend: 1.01,
            at: 0.,
            decay: 0.1,
            gain: 1.,
        }
    }
}

struct Noise(u32);

impl Noise {
    /// From -1 to 1.
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2. - 1.
    }
}

/// One second of white noise, shared by every noise burst.
fn white_noise() -> &'static [f32] {
    static BUFFER: OnceLock<Vec<f32>> = OnceLock::new();
    BUFFER.get_or_init(|| {
        let mut noise = Noise(0x2545_f491);
        (0..RATE as usize).map(|_| noise.next()).collect()
    })
}

/// What a recipe adds its layers to.
pub struct Voice {
    samples: Vec<f32>,
    pitch: f32,
    noise: Noise,
}

/// A linear attack to `peak`, then an exponential fall to silence.
fn envelope(t: f32, attack: f32, decay: f32, peak: f32) -> f32 {
    let peak = peak.max(SILENT);
    if t < attack {
        peak * t / attack
    } else {
        peak * (SILENT / peak).powf(((t - attack) / decay).min(1.))
    }
}

/// Web Audio's `exponentialRampToValueAtTime`.
fn ramp(from: f32, to: f32, t: f32) -> f32 {
    from * (to / from).powf(t.clamp(0., 1.))
}

impl Voice {
    fn add(&mut self, at: f32, length: f32, mut sample: impl FnMut(f32) -> f32) {
        // Between two samples it starts at the later one, already a little way in, as Web Audio does.
        let exact = (at * RATE * 1024.).round() / 1024.;
        let start = exact.ceil() as usize;
        let late = start as f32 - exact;
        let count = (length * RATE - late).round() as usize;
        if self.samples.len() < start + count {
            self.samples.resize(start + count, 0.);
        }
        for i in 0..count {
            self.samples[start + i] += sample((i as f32 + late) / RATE);
        }
    }

    /// From 0 to 1, for a recipe that differs on every play.
    pub fn random(&mut self) -> f32 {
        self.noise.next() * 0.5 + 0.5
    }

    /// Adds an oscillator.
    pub fn tone(&mut self, tone: Tone) {
        let base = tone.freq * self.pitch;
        let bend = tone.bend.unwrap_or(1.);
        let to = tone.to.map(|to| to * self.pitch);
        let settle = if tone.bend.is_some() { SETTLE } else { 0. };
        let glide = tone.glide.unwrap_or(tone.attack + tone.decay).max(SETTLE);
        let mut phase = 0f32;
        self.add(tone.at, tone.attack + tone.decay + 0.02, |t| {
            let freq = if t < settle {
                ramp(base * bend, base, t / settle)
            } else {
                match to {
                    Some(to) => ramp(base, to, (t - settle) / (glide - settle).max(1e-4)),
                    None => base,
                }
            };
            let value = wave(tone.wave, phase, freq);
            phase = (phase + freq / RATE).fract();
            value * envelope(t, tone.attack, tone.decay, tone.gain)
        });
    }

    /// Adds a burst of noise.
    pub fn noise(&mut self, burst: NoiseBurst) {
        let freq = burst.freq * self.pitch;
        let to = burst.to.map(|to| to * self.pitch);
        let length = burst.attack + burst.decay;
        let mut filter = Biquad::default();
        let mut count = 0;
        // A random offset into the buffer keeps each burst a little different.
        let offset = (self.random() * 0.5 * RATE).round();
        let source = |i: usize| white_noise().get(i).copied().unwrap_or(0.);
        self.add(burst.at, length + 0.02, |t| {
            // The sweep is slow next to 16 samples, and coefficients are the costly part.
            if count % 16 == 0 && (count == 0 || to.is_some()) {
                filter.tune(
                    burst.filter,
                    to.map_or(freq, |to| ramp(freq, to, t / length)),
                    burst.q,
                );
            }
            count += 1;
            let at = offset + t * RATE;
            let (before, after) = (source(at as usize), source(at as usize + 1));
            let input = before + (after - before) * at.fract();
            filter.next(input) * envelope(t, burst.attack, burst.decay, burst.gain)
        });
    }

    /// Adds a contact, a little different each time.
    pub fn click(&mut self, click: Click) {
        // A little spread on the band, so no two contacts are identical.
        let spread = 1. + self.noise.next() * 0.06;
        self.noise(NoiseBurst {
            freq: click.freq * spread,
            q: click.q,
            at: click.at,
            attack: 0.0005,
            decay: click.decay,
            gain: click.gain,
            ..Default::default()
        });
    }

    /// Adds a struck object.
    pub fn strike(&mut self, strike: Strike) {
        for (ratio, level) in strike.material.partials {
            // Partials above this only add hiss on small speakers.
            if strike.freq * ratio * self.pitch * strike.bend > 12_000. {
                continue;
            }
            // Real objects are never perfectly tuned.
            let detune = 1. + self.noise.next() * 0.003;
            self.tone(Tone {
                freq: strike.freq * ratio * detune,
                bend: Some(strike.bend),
                at: strike.at,
                attack: 0.001,
                decay: strike.decay / ratio.powf(strike.material.damping),
                gain: strike.gain * level,
                ..Default::default()
            });
        }
    }
}

/// Built from the harmonics below the Nyquist frequency and scaled to peak at 1, as Web Audio's
/// oscillators are.
fn wave(wave: Wave, phase: f32, freq: f32) -> f32 {
    // How far the sum of a wave with a jump overshoots 1.
    const OVERSHOOT: f64 = 1.179;
    let pi = std::f64::consts::PI;
    let (sin, cos) = (phase as f64 * 2. * pi).sin_cos();
    if wave == Wave::Sine {
        return sin as f32;
    }
    let harmonics = ((RATE / 2. / freq) as usize).clamp(1, 2048);
    let (mut before, mut harmonic, mut sum) = (0., sin, 0.);
    for n in 1..=harmonics {
        let odd = n % 2 == 1;
        let level = match wave {
            Wave::Sawtooth => 2. / pi / OVERSHOOT * if odd { 1. } else { -1. },
            Wave::Square if odd => 4. / pi / OVERSHOOT,
            Wave::Triangle if odd => 8. / (pi * pi * n as f64) * if n % 4 == 1 { 1. } else { -1. },
            _ => 0.,
        };
        sum += level * harmonic / n as f64;
        // sin((n + 1)x) = 2 cos(x) sin(nx) - sin((n - 1)x)
        (before, harmonic) = (harmonic, 2. * cos * harmonic - before);
    }
    sum as f32
}

/// Web Audio's `BiquadFilterNode`.
#[derive(Default)]
struct Biquad {
    b: [f32; 3],
    a: [f32; 2],
    x: [f32; 2],
    y: [f32; 2],
}

impl Biquad {
    fn tune(&mut self, kind: FilterKind, freq: f32, q: f32) {
        let (sin, cos) = (TAU * (freq / RATE).clamp(1e-4, 0.499)).sin_cos();
        // Q is in decibels for these two.
        let q = match kind {
            FilterKind::Bandpass => q.max(1e-4),
            FilterKind::Lowpass | FilterKind::Highpass => 10f32.powf(q / 20.),
        };
        let alpha = sin / (2. * q);
        let b = match kind {
            FilterKind::Bandpass => [alpha, 0., -alpha],
            FilterKind::Lowpass => [(1. - cos) / 2., 1. - cos, (1. - cos) / 2.],
            FilterKind::Highpass => [(1. + cos) / 2., -(1. + cos), (1. + cos) / 2.],
        };
        let a0 = 1. + alpha;
        self.b = b.map(|v| v / a0);
        self.a = [-2. * cos / a0, (1. - alpha) / a0];
    }

    fn next(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.b[1] * self.x[0] + self.b[2] * self.x[1]
            - self.a[0] * self.y[0]
            - self.a[1] * self.y[1];
        self.x = [x, self.x[0]];
        self.y = [y, self.y[0]];
        y
    }
}

/// A small, soft room: 8 early reflections, then a diffuse tail that falls 60 dB in 0.3 s and
/// darkens as it fades.
mod room {
    use super::{Noise, RATE};
    use std::{
        collections::BTreeMap,
        sync::{Arc, Mutex, OnceLock},
    };

    /// A complex number. The left channel is the real part and the right one the imaginary part, so
    /// that one transform does for both.
    type Bin = (f32, f32);

    const LENGTH: usize = (0.3 * RATE) as usize;
    /// Brings a `room` of 0.12 to a tail heard only as space, after the normalization below.
    const GAIN: f32 = 6.;

    fn responses() -> &'static [Vec<f32>; 2] {
        static RESPONSES: OnceLock<[Vec<f32>; 2]> = OnceLock::new();
        RESPONSES.get_or_init(|| {
            let mut noise = Noise(0x9e37_79b9);
            let mut channels = [0, 1].map(|_| {
                let mut data = vec![0f32; LENGTH];
                let mut smooth = 0f32;
                for (i, sample) in data.iter_mut().enumerate().skip((0.004 * RATE) as usize) {
                    let t = i as f32 / RATE;
                    let brightness = 0.7 * (-t / 0.08).exp() + 0.08;
                    smooth += brightness * (noise.next() - smooth);
                    *sample = smooth * (-t / 0.043).exp();
                }
                for r in 0..8 {
                    let at = ((0.005 + (noise.next() * 0.5 + 0.5) * 0.022) * RATE) as usize;
                    let sign = if noise.next() < 0. { -1. } else { 1. };
                    data[at] += sign * (0.5 - r as f32 * 0.05);
                }
                data
            });
            // `ConvolverNode` normalizes to equal power with this calibration.
            let energy: f32 = channels.iter().flatten().map(|s| s * s).sum();
            let power = (energy / (2 * LENGTH) as f32).sqrt();
            let scale = 0.00125 / power * (44_100. / RATE);
            channels.iter_mut().flatten().for_each(|s| *s *= scale);
            channels
        })
    }

    /// The spectrum of the responses, padded to `size`. Sounds come in few sizes.
    fn spectrum(size: usize) -> Arc<[Bin]> {
        static SPECTRA: Mutex<BTreeMap<usize, Arc<[Bin]>>> = Mutex::new(BTreeMap::new());
        let mut spectra = SPECTRA.lock().unwrap_or_else(|error| error.into_inner());
        let spectrum = spectra.entry(size).or_insert_with(|| {
            let [left, right] = responses();
            let mut bins: Vec<Bin> = left.iter().copied().zip(right.iter().copied()).collect();
            bins.resize(size, (0., 0.));
            transform(&mut bins, false);
            bins.into()
        });
        spectrum.clone()
    }

    /// What the room adds to a sound, left and right.
    pub fn apply(dry: &[f32], amount: f32) -> Vec<Bin> {
        let length = dry.len() + LENGTH;
        let size = length.next_power_of_two();
        let mut bins: Vec<Bin> = dry.iter().map(|sample| (*sample, 0.)).collect();
        bins.resize(size, (0., 0.));
        transform(&mut bins, false);
        for (a, b) in bins.iter_mut().zip(spectrum(size).iter()) {
            *a = (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0);
        }
        transform(&mut bins, true);
        bins.truncate(length);
        let scale = GAIN * amount / size as f32;
        for bin in &mut bins {
            *bin = (bin.0 * scale, bin.1 * scale);
        }
        bins
    }

    /// An in-place radix-2 Fourier transform, unnormalized.
    fn transform(bins: &mut [Bin], inverse: bool) {
        let n = bins.len();
        let bits = n.trailing_zeros();
        for i in 0..n {
            let j = i.reverse_bits() >> (usize::BITS - bits);
            if i < j {
                bins.swap(i, j);
            }
        }
        let angle = std::f64::consts::TAU / n as f64 * if inverse { 1. } else { -1. };
        let turns: Vec<Bin> = (0..n / 2)
            .map(|k| {
                let (sin, cos) = (angle * k as f64).sin_cos();
                (cos as f32, sin as f32)
            })
            .collect();
        let mut width = 2;
        while width <= n {
            for block in bins.chunks_exact_mut(width) {
                let (low, high) = block.split_at_mut(width / 2);
                let turns = turns.iter().step_by(n / width);
                for ((a, b), &(cos, sin)) in low.iter_mut().zip(high).zip(turns) {
                    let turned = (b.0 * cos - b.1 * sin, b.0 * sin + b.1 * cos);
                    *b = (a.0 - turned.0, a.1 - turned.1);
                    *a = (a.0 + turned.0, a.1 + turned.1);
                }
            }
            width *= 2;
        }
    }
}

#[cfg(feature = "audio")]
mod output {
    use super::Sound;
    use std::{
        num::NonZero,
        sync::{Mutex, mpsc},
        time::Duration,
    };

    type Request = (Sound, f32, f32, u32);

    /// The device is released after this long without a sound.
    const IDLE: Duration = Duration::from_secs(10);

    pub fn play(sound: Sound, volume: f32, pitch: f32, seed: u32) {
        static PLAYER: Mutex<Option<mpsc::Sender<Request>>> = Mutex::new(None);
        let mut player = PLAYER.lock().unwrap_or_else(|error| error.into_inner());
        let request = (sound, volume, pitch, seed);
        if let Some(sender) = &*player
            && sender.send(request).is_ok()
        {
            return;
        }
        let (sender, requests) = mpsc::channel();
        sender.send(request).ok();
        *player = Some(sender);
        // Synthesis and opening the device both take milliseconds that a frame can't spare.
        std::thread::spawn(move || run(requests));
    }

    fn run(requests: mpsc::Receiver<Request>) {
        // Without a device sounds are silent, as in a browser.
        let Ok(mut device) = rodio::DeviceSinkBuilder::open_default_sink() else {
            return;
        };
        device.log_on_drop(false);
        const CHANNELS: NonZero<u16> = NonZero::new(2).unwrap();
        const RATE: NonZero<u32> = NonZero::new(super::RATE as u32).unwrap();
        while let Ok((sound, volume, pitch, seed)) = requests.recv_timeout(IDLE) {
            let samples = sound.render(volume, pitch, seed);
            device
                .mixer()
                .add(rodio::buffer::SamplesBuffer::new(CHANNELS, RATE, samples));
        }
        // Closing the device takes a while, and a sound asked for meanwhile would be lost.
        drop(requests);
    }
}

#[cfg(not(feature = "audio"))]
mod output {
    pub fn play(_: super::Sound, _: f32, _: f32, _: u32) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    const DRY: Sound = Sound::new("Dry", 0.1, |v| {
        v.tone(Tone {
            freq: 1000.,
            decay: 0.1,
            gain: 0.5,
            ..Default::default()
        });
    })
    .room(0.);

    fn crossings(samples: &[f32]) -> usize {
        let left: Vec<f32> = samples.iter().step_by(2).copied().collect();
        left.windows(2).filter(|w| w[0] < 0. && w[1] >= 0.).count()
    }

    #[test]
    fn a_tone_has_its_pitch_and_level() {
        let samples = DRY.render(1., 1., 1);
        // 1000 Hz for the first 50 ms.
        assert!(crossings(&samples[..4800]).abs_diff(50) <= 1);
        let peak = samples.iter().fold(0f32, |a, b| a.max(b.abs()));
        assert!((peak - 0.5 * MASTER_GAIN).abs() < 0.01, "peak {peak}");
        let octave = crossings(&DRY.render(1., 2., 1)[..4800]);
        assert!(octave.abs_diff(100) <= 1, "{octave}");
    }

    #[test]
    fn the_room_only_adds_a_quiet_tail() {
        let wet = Sound { room: 0.12, ..DRY }.render(1., 1., 1);
        let dry = DRY.render(1., 1., 1);
        assert!(wet.len() > dry.len());
        let level = |s: &[f32]| (s.iter().map(|v| v * v).sum::<f32>() / s.len() as f32).sqrt();
        let tail = level(&wet[dry.len()..dry.len() + 4800]);
        assert!(
            tail > 0. && tail < level(&dry) * 0.2,
            "{tail} next to {}",
            level(&dry)
        );
    }

    #[test]
    fn the_room_is_the_same_as_adding_up_every_echo() {
        let dry = [0.5, -0.25, 0.75];
        let wet = room::apply(&dry, 0.5);
        let response = room::apply(&[1.], 0.5);
        for at in (0..wet.len()).step_by(97) {
            let echo = |back: usize| at.checked_sub(back).and_then(|i| response.get(i));
            let slow = dry
                .iter()
                .enumerate()
                .filter_map(|(i, s)| Some((s, echo(i)?)));
            let slow = slow.fold((0., 0.), |sum, (s, e)| (sum.0 + s * e.0, sum.1 + s * e.1));
            assert!((wet[at].0 - slow.0).abs() < 1e-4 && (wet[at].1 - slow.1).abs() < 1e-4);
        }
        assert!(wet.iter().any(|(left, right)| (left - right).abs() > 1e-3));
    }

    #[test]
    fn waves_peak_at_one() {
        for kind in [Wave::Sine, Wave::Triangle, Wave::Square, Wave::Sawtooth] {
            let peak = (0..1000).fold(0f32, |peak, i| peak.max(wave(kind, i as f32 / 1000., 125.)));
            assert!((peak - 1.).abs() < 0.03, "{kind:?} {peak}");
        }
        assert!(wave(Wave::Square, 0.25, 0.).is_finite());
    }

    #[test]
    #[cfg(feature = "sounds")]
    fn a_random_recipe_differs_on_every_play() {
        let play = |seed| crate::sounds::DELETE.render(1., 1., seed);
        assert_eq!(play(1), play(1));
        assert_ne!(play(1), play(3));
    }

    /// Run by `parity/sounds.mjs`, which renders the same sounds with the same random numbers.
    #[test]
    #[cfg(feature = "sounds")]
    #[ignore = "needs Chrome's renders from parity/sounds.mjs"]
    fn sounds_match_chrome() {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/out/sounds");
        let mut failed = Vec::new();
        for sound in crate::sounds::ALL {
            for (take, (volume, pitch, seed)) in
                [(1., 1., 1), (0.5, 1.25, 12345)].iter().enumerate()
            {
                let bytes = std::fs::read(format!("{folder}/{}.{take}.f32", sound.name)).unwrap();
                let chrome: Vec<f32> = bytes
                    .as_chunks()
                    .0
                    .iter()
                    .map(|bytes| f32::from_le_bytes(*bytes))
                    .collect();
                let ours = sound.render(*volume, *pitch, *seed);
                assert!(ours.len() <= chrome.len());
                let ours = |i: usize| ours.get(i).copied().unwrap_or(0.);
                let energy =
                    |values: &mut dyn Iterator<Item = f32>| values.map(|v| v * v).sum::<f32>();
                let level = energy(&mut chrome.iter().copied());
                let error = energy(&mut chrome.iter().enumerate().map(|(i, v)| v - ours(i)));
                let decibels = 10. * (error / level).log10();
                println!("{:12} {take} {decibels:7.1} dB", sound.name);
                if decibels > -30. {
                    failed.push((sound.name, take));
                }
            }
        }
        assert!(failed.is_empty(), "{failed:?}");
    }
}

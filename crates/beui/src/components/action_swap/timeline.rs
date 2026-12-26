//! What is on screen during a swap, and how it looks at any time.

use super::{SwapAnimation, SwapContent};
use crate::{motion::SPRING_SWAP, prelude::*};

/// Opacity, vertical offset, scale and blur radius. The offset is a percentage of the height for
/// text and pixels for icons.
pub type Look = [f32; 4];

pub const SHOWN: Look = [1., 0., 1., 0.];
/// Between letters of a cascade. They leave at half of it, so the old label's tail lingers.
const STAGGER: f32 = 0.025;
/// By when [`SPRING_SWAP`] has come to rest.
const SETTLED: f32 = 0.45;
/// How far back `motion` looks to tell how fast a value moves: one frame.
const FRAME: f64 = 0.016;

/// More layers than a person makes by pressing something quickly.
const CROWD: usize = 6;

/// Where content comes from and goes to.
#[derive(Clone, Copy)]
pub struct Variant {
    from: Look,
    to: Look,
    /// Seconds.
    exit: f32,
    stagger: f32,
    percent: bool,
}

impl Variant {
    pub fn text(animation: SwapAnimation) -> Self {
        let (from, to, exit, stagger) = match animation {
            SwapAnimation::Blur => ([0., 0., 0.9, 2.], [0., 0., 0.96, 2.], 0.16, 0.),
            SwapAnimation::Roll => ([0., 90., 1., 3.], [0., -90., 1., 3.], 0.14, 0.),
            SwapAnimation::Cascade => ([0., 105., 1., 3.], [0., -105., 1., 3.], 0.16, STAGGER),
        };
        Self {
            from,
            to,
            exit,
            stagger,
            percent: true,
        }
    }

    pub fn icon(animation: SwapAnimation) -> Self {
        let (from, to, exit) = match animation {
            SwapAnimation::Blur => ([0., 0., 0.25, 2.], [0., 0., 0.25, 2.], 0.16),
            _ => ([0., 12., 1., 3.], [0., -12., 1., 3.], 0.14),
        };
        Self {
            from,
            to,
            exit,
            stagger: 0.,
            percent: false,
        }
    }
}

/// A trip of one piece of content: a spring on the way in, a tween on the way out.
///
/// `motion::animated` would do, but it starts a spring that interrupts a tween from rest. The
/// `motion` package keeps the speed of transforms, which shows when a swap is reversed halfway.
#[derive(Clone, Copy)]
struct Trip {
    from: Look,
    to: Look,
    velocity: Look,
    start: f64,
    delay: f32,
    /// How long it takes to leave; `None` on the way in.
    exit: Option<f32>,
}

impl Trip {
    const STILL: Self = Self {
        from: SHOWN,
        to: SHOWN,
        velocity: [0.; 4],
        start: f64::NEG_INFINITY,
        delay: 0.,
        exit: None,
    };

    fn enter(from: Look, velocity: Look, nth: usize, variant: &Variant, now: f64) -> Self {
        Self {
            from,
            to: SHOWN,
            velocity,
            start: now,
            delay: nth as f32 * variant.stagger,
            exit: None,
        }
    }

    fn turn_back(&self, nth: usize, variant: &Variant, now: f64) -> Self {
        let (at, before) = (self.at(now), self.at(now - FRAME));
        let mut velocity = std::array::from_fn(|i| (at[i] - before[i]) / FRAME as f32);
        if variant.percent {
            // `motion` takes a percentage's speed as if the trip were 100 long.
            velocity[1] *= (SHOWN[1] - at[1]) / 100.;
        }
        // The browser plays opacity and filters, and always from rest.
        (velocity[0], velocity[3]) = (0., 0.);
        Self::enter(at, velocity, nth, variant, now)
    }

    fn leave(&self, nth: usize, variant: &Variant, now: f64) -> Self {
        Self {
            from: self.at(now),
            to: variant.to,
            velocity: [0.; 4],
            start: now,
            delay: nth as f32 * variant.stagger / 2.,
            exit: Some(variant.exit),
        }
    }

    fn elapsed(&self, now: f64) -> f32 {
        (now - self.start) as f32 - self.delay
    }

    fn done(&self, now: f64) -> bool {
        self.elapsed(now) >= self.exit.unwrap_or(SETTLED)
    }

    fn at(&self, now: f64) -> Look {
        let t = self.elapsed(now);
        if t <= 0. {
            return self.from;
        }
        if self.done(now) {
            return self.to;
        }
        if let Some(duration) = self.exit {
            let progress = Ease::OUT.at(t / duration);
            return std::array::from_fn(|i| self.from[i] + (self.to[i] - self.from[i]) * progress);
        }
        let Transition::Spring {
            stiffness,
            damping,
            mass,
            ..
        } = SPRING_SWAP
        else {
            return self.to;
        };
        let decay = damping / (2. * mass);
        let angular = (stiffness / mass - decay * decay).sqrt();
        let (sin, cos) = (angular * t).sin_cos();
        std::array::from_fn(|i| {
            let away = self.from[i] - self.to[i];
            let push = (self.velocity[i] + decay * away) / angular;
            self.to[i] + (-decay * t).exp() * (away * cos + push * sin)
        })
    }
}

/// Content on screen, present or leaving.
struct Layer {
    serial: usize,
    key: (SwapAnimation, SharedString),
    content: SwapContent,
    variant: Variant,
    present: bool,
    /// One per letter in a cascade.
    parts: Vec<Trip>,
}

/// The layers of a swap, in the order `AnimatePresence` keeps them.
#[derive(Default)]
pub struct Swap {
    layers: Vec<Layer>,
    next: usize,
}

/// A layer as it looks now.
pub struct Shot {
    pub serial: usize,
    pub content: SwapContent,
    pub present: bool,
    pub cascade: bool,
    pub looks: Vec<Look>,
}

impl Swap {
    pub fn show(
        &mut self,
        key: (SwapAnimation, SharedString),
        content: SwapContent,
        variant: Variant,
        parts: usize,
        reduced: bool,
        now: f64,
    ) {
        let first = self.layers.is_empty();
        for layer in &mut self.layers {
            let present = layer.key == key;
            if present != layer.present {
                layer.present = present;
                for (nth, trip) in layer.parts.iter_mut().enumerate() {
                    *trip = if present {
                        trip.turn_back(nth, &layer.variant, now)
                    } else {
                        trip.leave(nth, &layer.variant, now)
                    };
                }
            }
        }
        if !self.layers.iter().any(|layer| layer.present) {
            self.layers.push(Layer {
                serial: self.next,
                key,
                content: content.clone(),
                variant,
                present: true,
                parts: Vec::new(),
            });
            self.next += 1;
        }
        for layer in self.layers.iter_mut().filter(|layer| layer.present) {
            layer.content = content.clone();
            layer.parts.truncate(parts);
            for nth in layer.parts.len()..parts {
                layer.parts.push(if first {
                    Trip::STILL
                } else {
                    Trip::enter(variant.from, [0.; 4], nth, &variant, now)
                });
            }
            if reduced {
                layer.parts.fill(Trip::STILL);
            }
        }
        // Like `AnimatePresence`, which drops what has left once nothing is leaving any more.
        let left = |layer: &Layer| layer.present || layer.parts.iter().all(|trip| trip.done(now));
        if reduced || self.layers.iter().all(left) {
            self.layers.retain(|layer| layer.present);
        }
        // Something that changes all the time, such as a counter, never gets that far.
        if self.layers.len() > CROWD {
            self.layers.retain(|layer| layer.present || !left(layer));
        }
    }

    pub fn shots(&self, now: f64) -> Vec<Shot> {
        self.layers
            .iter()
            .map(|layer| Shot {
                serial: layer.serial,
                content: layer.content.clone(),
                present: layer.present,
                cascade: layer.key.0 == SwapAnimation::Cascade,
                looks: layer.parts.iter().map(|trip| trip.at(now)).collect(),
            })
            .collect()
    }

    pub fn moving(&self, now: f64) -> bool {
        let still = |layer: &Layer| layer.parts.iter().all(|trip| trip.done(now));
        self.layers.len() > 1 || !self.layers.iter().all(still)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn show(swap: &mut Swap, value: &'static str, now: f64) {
        let variant = Variant::text(SwapAnimation::Cascade);
        let key = (SwapAnimation::Cascade, value.into());
        let parts = value.chars().count();
        swap.show(key, value.into(), variant, parts, false, now);
    }

    fn values(swap: &Swap) -> Vec<&str> {
        swap.layers.iter().map(|layer| &*layer.key.1).collect()
    }

    #[test]
    fn the_first_content_does_not_animate() {
        let mut swap = Swap::default();
        show(&mut swap, "ab", 0.);
        assert_eq!(swap.shots(0.)[0].looks, [SHOWN, SHOWN]);
        assert!(!swap.moving(0.));
    }

    #[test]
    fn letters_start_one_after_another_and_old_content_goes() {
        let mut swap = Swap::default();
        show(&mut swap, "ab", 0.);
        show(&mut swap, "cd", 1.);
        assert_eq!(values(&swap), ["ab", "cd"]);
        let looks = &swap.shots(1.02)[1].looks;
        assert!(looks[0][0] > 0. && looks[1][0] == 0.);
        show(&mut swap, "cd", 2.);
        assert_eq!(values(&swap), ["cd"]);
        assert!(!swap.moving(2.));
    }

    /// Reversing turns the same layer round without a jump, and the speed carries on.
    #[test]
    fn reversing_halfway_is_smooth() {
        let mut swap = Swap::default();
        show(&mut swap, "a", 0.);
        show(&mut swap, "b", 1.);
        let look = |swap: &Swap, now| swap.shots(now)[0].looks[0];
        let before = look(&swap, 1.03);
        show(&mut swap, "a", 1.03);
        assert_eq!(values(&swap), ["a", "b"]);
        assert_eq!(look(&swap, 1.03), before);
        assert!(look(&swap, 1.034)[1] < before[1], "kept moving away first");
        assert!(look(&swap, 1.034)[0] > before[0], "came back at once");
        show(&mut swap, "a", 2.);
        assert_eq!(values(&swap), ["a"]);
        assert_eq!(look(&swap, 2.), SHOWN);
    }

    #[test]
    fn a_counter_does_not_pile_up_layers() {
        let mut swap = Swap::default();
        for count in 0..1000 {
            let key = (SwapAnimation::Roll, SharedString::from(format!("{count}")));
            let variant = Variant::text(SwapAnimation::Roll);
            let now = f64::from(count) * 0.05;
            swap.show(key, "n".into(), variant, 1, false, now);
            assert!(swap.layers.len() <= CROWD + 1);
        }
    }

    #[test]
    fn content_under_the_same_value_changes_in_place() {
        let mut swap = Swap::default();
        let variant = Variant::text(SwapAnimation::Roll);
        let key = || (SwapAnimation::Roll, SharedString::from("same"));
        swap.show(key(), "one".into(), variant, 1, false, 0.);
        swap.show(key(), "two".into(), variant, 1, false, 1.);
        let shots = swap.shots(1.);
        assert_eq!(shots.len(), 1);
        assert_eq!(shots[0].content.as_text().map(|text| &**text), Some("two"));
    }
}

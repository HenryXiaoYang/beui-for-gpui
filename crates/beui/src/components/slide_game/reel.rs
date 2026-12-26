//! The strip of cards and how it slides, without any drawing.

use super::slide_result;

pub(super) const CARD_WIDTH: f32 = 80.;
const GAP: f32 = 10.;
/// From one card to the next.
pub(super) const PITCH: f32 = CARD_WIDTH + GAP;
/// Cards kept on each side of the centre when a new round starts, so that the strip on screen
/// never changes.
const CONTEXT: usize = 6;
/// Cards that race past before the result, and those after it.
const SPIN: usize = 48;
const TAIL: usize = 6;
/// The slide runs out anywhere inside this much of the result's card.
const LANDING_SPREAD: f32 = 0.7;

/// The curve `[0.12, 0.7, 0.16, 1]`: starts at full speed and spends most of its time creeping
/// through the last few cards. `motion` looks for the point on it in 12 steps, which leaves an
/// error of a pixel or two over a slide this long, so this does as it does.
fn slide_ease(t: f64) -> f64 {
    let curve = |u: f64, a: f64, b: f64| {
        (((1. - 3. * b + 3. * a) * u + (3. * b - 6. * a)) * u + 3. * a) * u
    };
    let (mut low, mut high, mut middle) = (0., 1., 0.);
    for _ in 0..12 {
        middle = low + (high - low) / 2.;
        let ahead = curve(middle, 0.12, 0.16) - t;
        if ahead > 0. {
            high = middle;
        } else {
            low = middle;
        }
        if ahead.abs() <= 1e-7 {
            break;
        }
    }
    curve(middle, 0.7, 1.)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Tile {
    /// Stays the same while the tile is on the strip.
    pub id: usize,
    pub multiplier: f64,
}

/// Decorative chance, seeded by the round.
struct Seeded(u32);

impl Seeded {
    fn new(seed: &str) -> Self {
        Self(seed.encode_utf16().fold(2_166_136_261, |state, unit| {
            (state ^ u32::from(unit)).wrapping_mul(16_777_619)
        }))
    }

    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let state = self.0;
        let t = (state ^ (state >> 15)).wrapping_mul(1 | state);
        let t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        f64::from(t ^ (t >> 14)) / 4_294_967_296.
    }

    /// A multiplier on the game's own curve, capped so that it fits a card.
    fn filler(&mut self) -> f64 {
        slide_result(self.next(), 0.01).min(1000.)
    }
}

/// The offset that puts card `index` at the centre.
fn position(index: usize) -> f32 {
    -(index as f32 * PITCH + CARD_WIDTH / 2.)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Leg {
    Still,
    /// Started at this time, by [`motion::now`](crate::motion::now).
    Sliding(f64),
    /// The card clicks into the centre on a short spring, like a detent.
    Settling(f64),
}

pub(super) struct Reel {
    pub tiles: Vec<Tile>,
    pub landed: usize,
    from: f32,
    /// Where the slide runs out, inside the result's card.
    pub to: f32,
    /// The result's card centred between the tabs.
    pub rest: f32,
    pub leg: Leg,
    /// Where it was drawn last.
    pub x: f32,
    /// The card at the centre then.
    under: usize,
    next_id: usize,
}

impl Reel {
    pub fn new() -> Self {
        let mut rand = Seeded::new("slide");
        // The centre starts on 1.00×, so that the stage reads as a fresh game, not a result.
        let tiles: Vec<_> = (0..=2 * CONTEXT)
            .map(|id| Tile {
                id,
                multiplier: if id == CONTEXT { 1. } else { rand.filler() },
            })
            .collect();
        let at = position(CONTEXT);
        Self {
            next_id: tiles.len(),
            tiles,
            landed: CONTEXT,
            from: at,
            to: at,
            rest: at,
            leg: Leg::Still,
            x: at,
            under: CONTEXT,
        }
    }

    fn center(&self, x: f32) -> usize {
        let nearest = ((-x - CARD_WIDTH / 2.) / PITCH + 0.5).floor().max(0.);
        (nearest as usize).min(self.tiles.len() - 1)
    }

    /// Keeps the cards on screen and adds others up to the result, which it slides to from `now` on.
    pub fn spin(&mut self, round: usize, result: f64, now: f64, reduce: bool) {
        let current = self.center(self.x);
        let start = current.saturating_sub(CONTEXT);
        let end = (current + CONTEXT + 1).min(self.tiles.len());
        let mut tiles = self.tiles[start..end].to_vec();
        let mut rand = Seeded::new(&format!("{round}:{result}"));
        self.landed = tiles.len() + SPIN;
        for index in tiles.len()..=self.landed + TAIL {
            tiles.push(Tile {
                id: self.next_id,
                multiplier: if index == self.landed {
                    result
                } else {
                    rand.filler()
                },
            });
            self.next_id += 1;
        }
        self.tiles = tiles;
        self.from = self.x + start as f32 * PITCH;
        self.rest = position(self.landed);
        self.to = self.rest - (rand.next() as f32 - 0.5) * CARD_WIDTH * LANDING_SPREAD;
        // The strip renumbers its cards, which isn't a new card at the centre.
        self.under = self.center(self.from);
        self.x = self.from;
        if reduce {
            self.x = self.rest;
            self.under = self.landed;
        }
        self.leg = Leg::Sliding(if reduce { f64::NEG_INFINITY } else { now });
    }

    /// Where the slide is, and whether it has run out.
    pub fn slide(&self, start: f64, now: f64, seconds: f32) -> (f32, bool) {
        let t = (now - start) / f64::from(seconds.max(1e-3));
        if t >= 1. {
            return (self.to, true);
        }
        (
            self.from + (self.to - self.from) * slide_ease(t) as f32,
            false,
        )
    }

    /// Moves the strip, and says whether that brought another card to the centre.
    pub fn move_to(&mut self, x: f32) -> bool {
        self.x = x;
        let under = self.center(x);
        std::mem::replace(&mut self.under, under) != under
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_strip_on_screen_stays_when_a_round_starts() {
        let mut reel = Reel::new();
        assert_eq!((reel.tiles.len(), reel.tiles[6].multiplier), (13, 1.));
        for (round, result) in [(1, 2.5), (2, 1.), (3, 1_000_000.)] {
            let before = reel.tiles[reel.landed];
            let off = reel.x - position(reel.landed);
            reel.spin(round, result, 0., false);
            assert_eq!(reel.tiles[6], before);
            assert!((reel.x - position(6) - off).abs() < 0.01);
            assert_eq!(reel.tiles[reel.landed].multiplier, result);
            assert_eq!(reel.tiles.len(), reel.landed + TAIL + 1);
            assert!((reel.to - reel.rest).abs() <= CARD_WIDTH * LANDING_SPREAD / 2.);
            let (x, done) = reel.slide(0., 4., 4.);
            assert!(done);
            assert!(reel.move_to(x));
            assert_eq!(reel.center(x), reel.landed);
            assert!(!reel.move_to(reel.rest));
        }
    }

    #[test]
    fn a_seed_always_deals_the_same_cards() {
        let deal = || {
            let mut rand = Seeded::new("1:2.5");
            [(); 5].map(|()| rand.filler())
        };
        assert_eq!(deal(), deal());
        assert!(deal().iter().all(|card| (1. ..=1000.).contains(card)));
    }
}

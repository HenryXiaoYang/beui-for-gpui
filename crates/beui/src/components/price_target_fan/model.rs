//! Prices, dates and where they are drawn.

use crate::shared::xy::drawable;
use gpui::{Hsla, SharedString};
use jiff::civil::Date;

/// The size of the drawing in its own units, which stretch to the width it gets.
pub(super) const WIDTH: f32 = 520.;
pub(super) const HEIGHT: f32 = 236.;
pub(super) const LEFT: f32 = 36.;
pub(super) const RIGHT: f32 = 108.;
pub(super) const TOP: f32 = 16.;
pub(super) const BOTTOM: f32 = 28.;

/// A price that analysts expect, one of the three of a [`PriceTargetFan`](super::PriceTargetFan).
#[derive(Clone, Debug, PartialEq)]
pub struct PriceTarget {
    /// Its name, such as "High", shown as "High target".
    pub key: SharedString,
    /// The price in dollars, written beside the target as it is, so round it first. One that isn't
    /// positive is drawn at the current price.
    pub price: f64,
    /// How many analysts expect it.
    pub analysts: usize,
    /// Color of the target, its curve and its percentage. `None` is the theme's success, accent or
    /// warning color, from high to low.
    pub color: Option<Hsla>,
}

impl PriceTarget {
    /// `key` is a name such as "High", which has to differ from the other two. `price` is in
    /// dollars, and `analysts` is how many expect it, shown in the tooltip.
    pub fn new(key: impl Into<SharedString>, price: f64, analysts: usize) -> Self {
        Self {
            key: key.into(),
            price,
            analysts,
            color: None,
        }
    }

    /// Colors the target, its curve and its percentage. By default the high one is the theme's
    /// success color, the mean one its accent and the low one its warning color.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }
}

/// What a price target fan's readouts are about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PriceTargetFanActive {
    /// The price on a day of the history.
    History(Date),
    /// The target with this key.
    Target(SharedString),
}

/// Where everything is, in the drawing's units.
#[derive(Debug)]
pub(super) struct Geometry {
    /// Horizontal places of the history's points.
    pub days: Vec<f32>,
    /// Vertical places of the history's points.
    pub prices: Vec<f32>,
    /// The last trade, where the fan starts.
    pub now: [f32; 2],
    pub end: f32,
    /// Heights of the targets at the end.
    pub targets: [f32; 3],
    /// Prices with a line across, their heights, and how many decimals they need.
    pub grid: Vec<(f64, f32)>,
    pub decimals: usize,
}

/// The prices that can be drawn, on days that follow each other.
pub(super) fn clean(history: Vec<(Date, f64)>) -> Vec<(Date, f64)> {
    let mut kept: Vec<(Date, f64)> = Vec::with_capacity(history.len());
    for (date, price) in history {
        if positive(price) && kept.last().is_none_or(|(last, _)| *last < date) {
            kept.push((date, price));
        }
    }
    kept
}

pub(super) fn positive(price: f64) -> bool {
    drawable(&price) && price > 0.
}

impl Geometry {
    pub fn new(history: &[(Date, f64)], current: f64, targets: [f64; 3]) -> Self {
        let prices = history.iter().map(|(_, price)| *price);
        let all = || prices.clone().chain(targets).chain([current]);
        let low = all().fold(f64::INFINITY, f64::min);
        let high = all().fold(f64::NEG_INFINITY, f64::max);
        // beUI adds at least 0.5, which would flatten what costs less than a few dollars.
        let least = if high > low { high - low } else { high } / 4.;
        let pad = ((high - low) * 0.06).max(least.min(0.5));
        // Next to a huge price half a dollar is nothing.
        let pad = pad.max(high * 1e-9);
        let (low, high) = (low - pad, high + pad);
        let y = |price: f64| {
            let above = 1. - (price - low) / (high - low);
            TOP + above as f32 * (HEIGHT - TOP - BOTTOM)
        };
        let past = (WIDTH - LEFT - RIGHT) * 0.56;
        let now = LEFT + past;
        let days = |date: Date| match history.first() {
            Some((first, _)) => (date.duration_since(*first)).as_secs_f64(),
            None => 0.,
        };
        let span = history.last().map_or(0., |(last, _)| days(*last));
        let x = |date: Date| {
            if span > 0. {
                LEFT + (days(date) / span) as f32 * (past - 12.)
            } else {
                now - 12.
            }
        };
        let step = step(high - low);
        let mut grid = Vec::new();
        let mut price = (low / step).ceil() * step;
        while price <= high && grid.len() < 8 {
            grid.push((price, y(price)));
            price += step;
        }
        Self {
            days: history.iter().map(|(date, _)| x(*date)).collect(),
            prices: history.iter().map(|(_, price)| y(*price)).collect(),
            now: [now, y(current)],
            end: WIDTH - RIGHT,
            targets: targets.map(y),
            grid,
            decimals: decimals(step),
        }
    }

    /// The point that a target's curve bends towards.
    pub fn bend(&self, target: usize) -> [f32; 2] {
        let [x, y] = self.now;
        [
            x + (self.end - x) * 0.5,
            y + (self.targets[target] - y) * 0.15,
        ]
    }

    /// What the pointer means at a point: a day of the history, a target, or neither.
    pub fn under(&self, [x, y]: [f32; 2]) -> Under {
        let now = self.now[0];
        if x > now + 6. {
            // In the fan the nearest curve has the pointer.
            let t = ((x - now) / (self.end - now)).min(1.);
            let heights = [0, 1, 2].map(|target| {
                let (from, bend, to) = (self.now[1], self.bend(target)[1], self.targets[target]);
                (1. - t) * (1. - t) * from + 2. * (1. - t) * t * bend + t * t * to
            });
            let high = heights.into_iter().fold(f32::INFINITY, f32::min);
            let low = heights.into_iter().fold(f32::NEG_INFINITY, f32::max);
            // Right after now the curves are so close that picking one would be a guess.
            if low - high < 24. {
                return Under::Nothing;
            }
            return nearest(&heights, y).map_or(Under::Nothing, Under::Target);
        }
        if x > now - 6. {
            return Under::Nothing;
        }
        nearest(&self.days, x).map_or(Under::Nothing, Under::Day)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Under {
    Day(usize),
    Target(usize),
    Nothing,
}

/// The first of the values that are closest to `to`.
fn nearest(values: &[f32], to: f32) -> Option<usize> {
    (0..values.len()).reduce(|best, index| {
        if (values[index] - to).abs() < (values[best] - to).abs() {
            index
        } else {
            best
        }
    })
}

/// A round step with which at most four lines, or five, fit in `span`.
fn step(span: f64) -> f64 {
    let magnitude = 10f64.powf((span / 3.2).log10().floor());
    [1., 2., 2.5, 5., 10.]
        .map(|round| round * magnitude)
        .into_iter()
        .find(|step| span / step <= 4.2)
        .unwrap_or(10. * magnitude)
}

/// Decimals that `step` needs, so that 2.5 reads as 152.5 and 0.25 as 0.25.
fn decimals(step: f64) -> usize {
    let whole = |decimals: &usize| {
        let scaled = step * 10f64.powi(*decimals as i32);
        scaled > 0.5 && (scaled - scaled.round()).abs() < 5e-7
    };
    (0..18).find(whole).unwrap_or(18)
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    fn fan() -> Geometry {
        let history = [
            (date(2026, 1, 1), 100.),
            (date(2026, 1, 11), 110.),
            (date(2026, 1, 21), 104.),
        ];
        Geometry::new(&history, 105., [150., 125., 90.])
    }

    #[test]
    fn history_ends_just_before_now() {
        let fan = fan();
        assert_eq!(fan.days, [36., 135.28, 234.56]);
        assert!((fan.now[0] - 246.56).abs() < 1e-3);
        // Six hundredths of the range above the highest price.
        assert!((fan.targets[0] - (16. + 192. * 3.6 / 67.2)).abs() < 1e-3);
        let single = Geometry::new(&[(date(2026, 1, 1), 5.)], 5., [5.; 3]);
        assert!((single.days[0] - single.now[0] + 12.).abs() < 1e-3);
        assert!(single.targets.iter().all(|y| y.is_finite()));
        // Half a dollar more would be the same number.
        let huge = Geometry::new(&[(date(2026, 1, 1), 1e18)], 1e18, [1e18; 3]);
        assert!(huge.targets.iter().all(|y| y.is_finite()));
    }

    #[test]
    fn lines_are_on_round_prices() {
        let fan = fan();
        let prices: Vec<_> = fan.grid.iter().map(|(price, _)| *price).collect();
        assert_eq!((prices, fan.decimals), (vec![100., 120., 140.], 0));
        assert_eq!((step(8.), decimals(2.5)), (2., 1));
        assert_eq!((step(0.9), decimals(0.25)), (0.25, 2));
    }

    #[test]
    fn any_price_fills_the_height() {
        for price in [0.00000123, 1., 1_000_000.] {
            let targets = [price * 1.5, price * 1.2, price * 0.9];
            let fan = Geometry::new(&[(date(2026, 1, 1), price)], price, targets);
            assert!(fan.targets[2] - fan.targets[0] > 120., "{price}: {fan:?}");
            assert!((3..=5).contains(&fan.grid.len()), "{price}: {fan:?}");
        }
        assert_eq!((decimals(2.5e-7), decimals(200_000.)), (8, 0));
    }

    #[test]
    fn the_pointer_finds_days_and_targets() {
        let fan = fan();
        assert_eq!(fan.under([0., 0.]), Under::Day(0));
        assert_eq!(fan.under([120., 200.]), Under::Day(1));
        assert_eq!(fan.under([243., 100.]), Under::Nothing);
        assert_eq!(fan.under([255., 100.]), Under::Nothing);
        assert_eq!(fan.under([500., 0.]), Under::Target(0));
        assert_eq!(fan.under([412., fan.targets[2] - 4.]), Under::Target(2));
    }

    #[test]
    fn odd_history_is_left_out() {
        let day = |day| date(2026, 3, day);
        let history = vec![
            (day(2), 5.),
            (day(2), 6.),
            (day(1), 7.),
            (day(3), f64::NAN),
            (day(4), -1.),
            (day(4), f64::MAX),
            (day(5), 8.),
        ];
        assert_eq!(clean(history), [(day(2), 5.), (day(5), 8.)]);
    }
}

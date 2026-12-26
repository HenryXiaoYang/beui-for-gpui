//! beUI's `model.ts`.

use crate::shared::xy::drawable;
use gpui::SharedString;
use std::collections::HashSet;

/// What was traded in one range of prices.
#[derive(Clone, Debug, PartialEq)]
pub struct VolumeProfileBin {
    /// Tells it apart from the others. Keep it when the volume changes, and the bar moves to it.
    pub id: SharedString,
    /// Where the range starts. A bin that starts below the end of the one before is left out.
    pub price_low: f64,
    /// Where the range ends. It has to be above `price_low`, or the bin is left out.
    pub price_high: f64,
    /// How much was traded in the range, in a unit of your choice. A bin with less than 0 is left
    /// out.
    pub volume: f64,
}

impl VolumeProfileBin {
    /// `id` is unique in the profile. `price_high` has to be above `price_low`, and `volume` can't
    /// be negative.
    pub fn new(id: impl Into<SharedString>, price_low: f64, price_high: f64, volume: f64) -> Self {
        Self {
            id: id.into(),
            price_low,
            price_high,
            volume,
        }
    }

    fn is_valid(&self) -> bool {
        let finite = [self.price_low, self.price_high, self.volume];
        finite.iter().all(drawable) && self.price_high > self.price_low && self.volume >= 0.
    }

    fn center(&self) -> f64 {
        self.price_low + (self.price_high - self.price_low) / 2.
    }
}

/// A bin and what the profile makes of it.
#[derive(Clone, Debug, PartialEq)]
pub struct VolumeProfileRow {
    /// The bin as it was given.
    pub bin: VolumeProfileBin,
    /// The middle of its prices.
    pub price: f64,
    /// Its part of the total volume, from 0 to 1.
    pub share: f64,
    /// Whether it has the most volume: the point of control.
    pub is_poc: bool,
    /// Whether it is one of the ranges around the point of control that hold most of the volume.
    pub in_value_area: bool,
    /// Where it is from the top of the plot, how high, and where its middle is.
    pub(super) top: f32,
    pub(super) height: f32,
    pub(super) center: f32,
    /// Its volume next to the largest.
    pub(super) proportion: f32,
}

/// The prices around the point of control where most of the volume was traded.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ValueArea {
    pub price_low: f64,
    pub price_high: f64,
    pub share: f64,
    pub target: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Profile {
    /// From the lowest price to the highest.
    pub rows: Vec<VolumeProfileRow>,
    pub poc: Option<usize>,
    pub value_area: Option<ValueArea>,
    pub total: f64,
    pub largest: f64,
    pub price_low: f64,
    pub price_high: f64,
}

impl Profile {
    /// `target` is the part of the volume that the value area should have.
    pub fn new(data: Vec<VolumeProfileBin>, target: Option<f64>) -> Self {
        let bins = usable(data);
        let (Some(first), Some(last)) = (bins.first(), bins.last()) else {
            return Self::default();
        };
        let (price_low, price_high) = (first.price_low, last.price_high);
        let span = price_high - price_low;
        let total: f64 = bins.iter().map(|bin| bin.volume).sum();
        let mut poc = None;
        let mut largest = 0.;
        for (index, bin) in bins.iter().enumerate() {
            // Of equal ones the lowest price wins.
            if bin.volume > largest {
                (largest, poc) = (bin.volume, Some(index));
            }
        }
        let target = target
            .filter(|target| !target.is_nan())
            .map(|target| target.clamp(0., 1.));
        let area =
            (poc.zip(target)).map(|(poc, target)| (value_area(&bins, poc, total, target), target));
        let rows = bins.iter().enumerate().map(|(index, bin)| {
            let price = bin.center();
            VolumeProfileRow {
                price,
                share: if total > 0. { bin.volume / total } else { 0. },
                is_poc: poc == Some(index),
                in_value_area: area
                    .is_some_and(|((low, high, _), _)| (low..=high).contains(&index)),
                top: ((price_high - bin.price_high) / span) as f32,
                height: ((bin.price_high - bin.price_low) / span) as f32,
                center: ((price_high - price) / span) as f32,
                proportion: if largest > 0. {
                    (bin.volume / largest) as f32
                } else {
                    0.
                },
                bin: bin.clone(),
            }
        });
        Self {
            rows: rows.collect(),
            poc,
            value_area: area.map(|((low, high, volume), target)| ValueArea {
                price_low: bins[low].price_low,
                price_high: bins[high].price_high,
                share: volume / total,
                target,
            }),
            total,
            largest,
            price_low,
            price_high,
        }
    }

    /// The row at `along`, a fraction from the top, or the nearest one in a gap between prices.
    pub fn row_at(&self, along: f32) -> usize {
        let inside = |row: &VolumeProfileRow| along >= row.top && along <= row.top + row.height;
        self.rows.iter().position(inside).unwrap_or_else(|| {
            let distance = |row: &VolumeProfileRow| (row.center - along).abs();
            let nearest = self.rows.iter().enumerate();
            nearest
                .min_by(|(_, a), (_, b)| distance(a).total_cmp(&distance(b)))
                .map_or(0, |(index, _)| index)
        })
    }
}

/// The bins from low to high prices, without those that make no sense: invalid ones, and ones
/// whose id or prices another one has already.
fn usable(mut data: Vec<VolumeProfileBin>) -> Vec<VolumeProfileBin> {
    data.retain(VolumeProfileBin::is_valid);
    data.sort_by(|a, b| a.price_low.total_cmp(&b.price_low));
    let mut seen = HashSet::new();
    let mut bins: Vec<VolumeProfileBin> = Vec::with_capacity(data.len());
    for bin in data {
        let overlaps = (bins.last()).is_some_and(|last| bin.price_low < last.price_high);
        if !overlaps && seen.insert(bin.id.clone()) {
            bins.push(bin);
        }
    }
    bins
}

/// Grows from the point of control by the larger neighbour: the first and the last bin, and the
/// volume. Of equal ones the nearer goes first, then the higher price. It stops before a bin that
/// would take it past the target.
fn value_area(
    bins: &[VolumeProfileBin],
    poc: usize,
    total: f64,
    target: f64,
) -> (usize, usize, f64) {
    if target >= 1. {
        return (0, bins.len() - 1, total);
    }
    let (mut low, mut high) = (poc, poc);
    let mut volume = bins[poc].volume;
    while volume < total * target {
        let below = low.checked_sub(1).map(|index| bins[index].volume);
        let above = bins.get(high + 1).map(|bin| bin.volume);
        let (next, up) = match (below, above) {
            (None, None) => break,
            (Some(below), None) => (below, false),
            (None, Some(above)) => (above, true),
            (Some(below), Some(above)) => {
                let up = above > below || above == below && high + 1 - poc <= poc - (low - 1);
                (if up { above } else { below }, up)
            }
        };
        if volume + next > total * target {
            break;
        }
        volume += next;
        if up {
            high += 1;
        } else {
            low -= 1;
        }
    }
    (low, high, volume)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bins(volumes: &[f64]) -> Vec<VolumeProfileBin> {
        let bin = |(i, volume): (usize, &f64)| {
            VolumeProfileBin::new(i.to_string(), i as f64, i as f64 + 1., *volume)
        };
        volumes.iter().enumerate().map(bin).collect()
    }

    fn area(volumes: &[f64], target: f64) -> (f64, f64) {
        let area = Profile::new(bins(volumes), Some(target))
            .value_area
            .unwrap();
        (area.price_low, area.price_high)
    }

    #[test]
    fn the_value_area_grows_by_the_larger_neighbour() {
        // 10 of 20 in the middle, then 4 above, then 3 below would be too much.
        assert_eq!(area(&[1., 3., 10., 4., 2.], 0.75), (2., 4.));
        assert_eq!(area(&[1., 3., 10., 4., 2.], 0.85), (1., 4.));
        // Equal neighbours: up first, then the nearer.
        assert_eq!(area(&[0., 2., 10., 2., 2.], 0.75), (2., 4.));
        assert_eq!(area(&[2., 2., 10., 2., 2.], 0.8), (1., 4.));
        // The point of control is always in it, and all of it is all of it.
        assert_eq!(area(&[1., 9.], 0.1), (1., 2.));
        assert_eq!(area(&[0., 9., 0.], 1.), (0., 3.));
        assert_eq!(area(&[0., 9., 0.], 7.), (0., 3.));
    }

    #[test]
    fn it_sorts_and_drops_what_makes_no_sense() {
        let mut data = bins(&[2., 5., 5.]);
        data.reverse();
        data.push(VolumeProfileBin::new("0", 9., 10., 1.));
        data.push(VolumeProfileBin::new("overlap", 1.5, 3., 1.));
        data.push(VolumeProfileBin::new("upside-down", 6., 5., 1.));
        data.push(VolumeProfileBin::new("nan", 6., 7., f64::NAN));
        let profile = Profile::new(data, None);
        let ids: Vec<_> = profile.rows.iter().map(|row| row.bin.id.as_ref()).collect();
        assert_eq!(ids, ["0", "1", "2"]);
        assert_eq!((profile.poc, profile.total), (Some(1), 12.));
        assert!(profile.value_area.is_none());
        assert_eq!(Profile::new(Vec::new(), Some(0.7)), Profile::default());
        let flat = Profile::new(bins(&[0., 0.]), Some(0.7));
        assert!(flat.poc.is_none() && flat.value_area.is_none());
    }

    #[test]
    fn a_gap_belongs_to_the_nearest_row() {
        let data = vec![
            VolumeProfileBin::new("low", 0., 1., 1.),
            VolumeProfileBin::new("high", 8., 10., 1.),
        ];
        let profile = Profile::new(data, None);
        let at = |along| profile.row_at(along);
        assert_eq!(
            (at(0.), at(0.2), at(0.45), at(0.6), at(1.)),
            (1, 1, 1, 0, 0)
        );
    }
}

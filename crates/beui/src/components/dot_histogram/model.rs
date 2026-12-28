//! Bins and dot positions, from beUI's `model.ts`.

use super::DotHistogramPoint;
use crate::shared::xy::{DomainOptions, drawable, nice_domain};
use jiff::civil::DateTime;

pub(super) struct Bin {
    pub low: f64,
    pub high: f64,
    pub count: usize,
}

pub(super) struct Dot {
    pub value: f64,
    date: DateTime,
    pub bin: usize,
    slot: usize,
}

impl Dot {
    pub fn year(&self) -> i32 {
        self.date.year().into()
    }
}

pub(super) struct Model {
    /// Oldest first.
    pub dots: Vec<Dot>,
    pub bins: Vec<Bin>,
    pub min: f64,
    pub max: f64,
    pub ticks: Vec<f64>,
    /// The first and the last.
    pub years: (i32, i32),
    pub max_count: usize,
}

fn quantile(sorted: &[f64], q: f64) -> f64 {
    let position = sorted.len().saturating_sub(1) as f64 * q;
    let base = position.floor() as usize;
    let Some(&at) = sorted.get(base) else {
        return 0.;
    };
    let next = sorted.get(base + 1).copied().unwrap_or(at);
    at + (next - at) * position.fract()
}

/// More columns than this can't be told apart, and a tiny `domain` could ask for any number.
const MAX_BINS: f64 = 2000.;

impl Model {
    /// Bins points by value. Points outside the domain fall into the edge bins.
    pub fn new(data: &[DotHistogramPoint], bin_count: usize, domain: Option<(f64, f64)>) -> Self {
        let mut points: Vec<_> = data.iter().filter(|p| drawable(&p.value)).collect();
        let mut sorted: Vec<f64> = points.iter().map(|point| point.value).collect();
        sorted.sort_by(f64::total_cmp);
        // Clips the far tails by default, so one crash day doesn't flatten the pile.
        let scale = nice_domain(
            &[quantile(&sorted, 0.005), quantile(&sorted, 0.995)],
            DomainOptions {
                count: 6,
                fixed: domain,
                ..Default::default()
            },
        );
        // A round step, so that the columns' edges read as clean values.
        let span = match scale.max - scale.min {
            0. => 1.,
            span => span,
        };
        let raw = span / bin_count.max(1) as f64;
        let power = 10f64.powf(raw.log10().floor());
        let step = [1., 2., 2.5, 5., 10.]
            .map(|m| m * power)
            .into_iter()
            .find(|step| *step >= raw * 0.8 && span / step >= 1.)
            .unwrap_or(raw);
        let count = (span / step).round().clamp(1., MAX_BINS) as usize;
        let width = span / count as f64;
        let bin_of = |value: f64| {
            // The cast stops at zero, and turns what isn't a number into it.
            (((value - scale.min) / width).floor() as usize).min(count - 1)
        };
        let mut counts = vec![0; count];
        points.sort_by_key(|point| point.date);
        let dots: Vec<Dot> = points
            .into_iter()
            .map(|point| {
                let bin = bin_of(point.value);
                let slot = counts[bin];
                counts[bin] += 1;
                Dot {
                    value: point.value,
                    date: point.date,
                    bin,
                    slot,
                }
            })
            .collect();
        let years = match (dots.first(), dots.last()) {
            (Some(first), Some(last)) => (first.year(), last.year()),
            _ => (0, 0),
        };
        let max_count = counts.iter().copied().max().unwrap_or(0).max(1);
        let bins = counts
            .into_iter()
            .enumerate()
            .map(|(index, count)| Bin {
                low: scale.min + index as f64 * width,
                high: scale.min + (index + 1) as f64 * width,
                count,
            })
            .collect();
        Self {
            dots,
            bins,
            min: scale.min,
            max: scale.max,
            ticks: scale.ticks,
            years,
            max_count,
        }
    }

    pub fn year_count(&self) -> usize {
        (self.years.1 - self.years.0) as usize + 1
    }
}

/// The spacing and row length of a grid of dots.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Grid {
    pub pitch: f32,
    pub per_row: usize,
}

impl Grid {
    /// Fits `count` dots in a column `width` by `height`.
    pub fn fit(width: f32, height: f32, count: usize, max_pitch: f32) -> Self {
        let ideal = (width * height / count.max(1) as f32).sqrt().min(max_pitch);
        let per_row = (width / ideal.max(0.5)).ceil().max(1.);
        Self {
            pitch: width / per_row,
            per_row: per_row as usize,
        }
    }

    fn radius(self) -> f32 {
        (self.pitch * 0.38).max(0.5)
    }

    fn at(self, slot: usize, left: f32, base: f32) -> [f32; 3] {
        let (row, col) = (slot / self.per_row, slot % self.per_row);
        [
            left + (col as f32 + 0.5) * self.pitch,
            base - (row as f32 + 0.5) * self.pitch,
            self.radius(),
        ]
    }
}

/// The centre and radius of each dot.
pub(super) type Layout = Vec<[f32; 3]>;

/// Every dot stacked in its value's column, up from `base`, using `height` of space.
pub(super) fn histogram_layout(model: &Model, width: f32, base: f32, height: f32) -> Layout {
    let column = width / model.bins.len() as f32;
    let grid = Grid::fit(column, height, model.max_count, f32::INFINITY);
    model
        .dots
        .iter()
        .map(|dot| grid.at(dot.slot, dot.bin as f32 * column, base))
        .collect()
}

/// Selected dots stacked by year on `timeline_base`, and every other dot in a short pile below.
pub(super) fn timeline_layout(
    model: &Model,
    selected: &[bool],
    width: f32,
    height: f32,
    timeline_base: f32,
    histogram_height: f32,
    max_pitch: f32,
) -> Layout {
    let mut layout = histogram_layout(model, width, height, histogram_height);
    let column = width / model.year_count() as f32;
    let year_of = |dot: &Dot| (dot.year() - model.years.0) as usize;
    let picked = || (model.dots.iter().enumerate()).filter(|(i, _)| selected[*i]);
    let mut filled = vec![0; model.year_count()];
    for (_, dot) in picked() {
        filled[year_of(dot)] += 1;
    }
    let most = filled.iter().copied().max().unwrap_or(0);
    let grid = Grid::fit(column * 0.84, timeline_base * 0.92, most, max_pitch);
    filled.fill(0);
    for (i, dot) in picked() {
        let year = year_of(dot);
        let left = year as f32 * column + (column - grid.per_row as f32 * grid.pitch) / 2.;
        layout[i] = grid.at(filled[year], left, timeline_base);
        filled[year] += 1;
    }
    layout
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    fn points(values: &[(f64, i16)]) -> Vec<DotHistogramPoint> {
        values
            .iter()
            .map(|(value, year)| DotHistogramPoint::new(*value, date(*year, 1, 1)))
            .collect()
    }

    #[test]
    fn columns_span_round_steps_and_catch_outliers() {
        let data = points(&[
            (-40., 2003),
            (0.1, 2001),
            (0.05, 2002),
            (9., 2000),
            (f64::NAN, 1990),
        ]);
        let model = Model::new(&data, 48, Some((-5., 5.)));
        assert_eq!(model.bins.len(), 50);
        assert_eq!(model.years, (2000, 2003));
        assert_eq!((model.bins[0].count, model.bins[49].count), (1, 1));
        // Oldest first in a column.
        assert_eq!((model.bins[25].count, model.max_count), (2, 2));
        let slots: Vec<_> = model.dots.iter().map(|dot| (dot.bin, dot.slot)).collect();
        assert_eq!(slots, [(49, 0), (25, 0), (25, 1), (0, 0)]);
    }

    #[test]
    fn odd_data_still_makes_a_model() {
        for (data, domain) in [
            (points(&[]), None),
            (points(&[(3., 2000)]), None),
            (points(&[(0., 2000), (0., 2001)]), Some((0., 0.))),
            (points(&[(1., 2000)]), Some((5., -5.))),
            (points(&[(1., 2000)]), Some((0., 1e-300))),
            (points(&[(1e300, 2000), (-1e300, 2001)]), None),
            (points(&[(f64::MAX, 2000)]), None),
        ] {
            let model = Model::new(&data, 48, domain);
            assert!(!model.bins.is_empty());
            let total: usize = model.bins.iter().map(|bin| bin.count).sum();
            let known = data.iter().filter(|point| drawable(&point.value));
            assert_eq!(total, known.count());
        }
    }

    #[test]
    fn quantiles_interpolate() {
        assert_eq!(quantile(&[1., 2., 4.], 0.25), 1.5);
        assert_eq!(quantile(&[7.], 0.995), 7.);
        assert_eq!(quantile(&[], 0.5), 0.);
    }

    #[test]
    fn only_selected_dots_move_to_the_timeline() {
        let data = points(&[(-1., 2000), (-1., 2001), (1., 2001)]);
        let model = Model::new(&data, 2, Some((-2., 2.)));
        let selected: Vec<bool> = model.dots.iter().map(|dot| dot.value < 0.).collect();
        let layout = timeline_layout(&model, &selected, 100., 99., 50., 34., 10.);
        // Two centred columns of 42, each with a row of five.
        assert_eq!((layout[0][0], layout[1][0]), (8.2, 58.2));
        assert!(layout[0][1] < 50. && layout[2][1] > 65.);
    }
}

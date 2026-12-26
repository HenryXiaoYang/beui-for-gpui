//! beUI's `model.ts`.

use crate::{prelude::*, vector::SvgPath};
use std::collections::HashSet;

/// One part of the whole.
#[derive(Clone, Debug, PartialEq)]
pub struct CompositionSeries {
    /// Tells the part from the others. Of parts with the same id only the first one shows.
    pub id: SharedString,
    /// Its name in the legend and the tooltip.
    pub name: SharedString,
    /// Fills its share of the plot, and marks it in the legend and the tooltip.
    pub color: Hsla,
    /// One for each period. A missing, negative or infinite one leaves a gap in the whole chart.
    pub values: Vec<Option<f64>>,
}

impl CompositionSeries {
    /// One part of the whole, with one of `values` for each period of the chart in the same order.
    /// They can be in any unit, since the chart turns them into shares. Values past the last period
    /// are ignored.
    pub fn new<V: Into<Option<f64>>>(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        color: impl Into<Hsla>,
        values: impl IntoIterator<Item = V>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            color: color.into(),
            values: values.into_iter().map(Into::into).collect(),
        }
    }
}

/// A series in one period. `share` and `offset` from the bottom are percentages.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Segment {
    pub value: Option<f64>,
    pub share: f64,
    pub offset: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Column {
    pub id: SharedString,
    pub valid: bool,
    /// In the order of the series.
    pub segments: Vec<Segment>,
}

pub(super) struct Composition {
    pub series: Vec<CompositionSeries>,
    pub columns: Vec<Column>,
}

impl Composition {
    pub fn new(mut series: Vec<CompositionSeries>, periods: Vec<SharedString>) -> Self {
        let mut seen = HashSet::new();
        series.retain(|series| seen.insert(series.id.clone()));
        let mut seen = HashSet::new();
        let columns = periods
            .into_iter()
            .enumerate()
            .filter(|(_, id)| seen.insert(id.clone()))
            .map(|(index, id)| {
                let values = series
                    .iter()
                    .map(|series| series.values.get(index).copied().flatten());
                column(id, values.collect())
            })
            .collect();
        Self { series, columns }
    }

    pub fn position(&self, id: &SharedString) -> Option<usize> {
        self.columns.iter().position(|column| column.id == *id)
    }

    /// The band of one series. `scale` is a hundredth of the plot's size. Each run of complete periods is a shape of
    /// its own, so that nothing is made up for the others.
    pub fn area(&self, series: usize, [across, down]: [f32; 2]) -> SvgPath {
        let count = self.columns.len() as f32;
        let edges = |index: usize| {
            let segment = &self.columns[index].segments[series];
            let bottom = 100. - segment.offset as f32;
            (bottom - segment.share as f32, bottom)
        };
        let middle = |index: usize| (index as f32 + 0.5) / count * 100.;
        let mut path = SvgPath::builder();
        let mut start = 0;
        for run in self.columns.chunk_by(|a, b| a.valid == b.valid) {
            let end = start + run.len();
            if run[0].valid {
                let points: Vec<_> = if run.len() == 1 {
                    // As wide as its column, because a line would be invisible.
                    let (top, bottom) = edges(start);
                    let left = start as f32 / count * 100.;
                    let right = end as f32 / count * 100.;
                    vec![[left, bottom], [left, top], [right, top], [right, bottom]]
                } else {
                    let top = (start..end).map(|index| [middle(index), edges(index).0]);
                    let bottom = (start..end).rev().map(|i| [middle(i), edges(i).1]);
                    top.chain(bottom).collect()
                };
                path = path.move_to(points[0][0] * across, points[0][1] * down);
                for [x, y] in &points[1..] {
                    path = path.line_to(x * across, y * down);
                }
                path = path.close();
            }
            start = end;
        }
        path.build()
    }
}

fn column(id: SharedString, values: Vec<Option<f64>>) -> Column {
    let complete = values
        .iter()
        .all(|value| value.is_some_and(|value| value.is_finite() && value >= 0.));
    // Scaled before it is summed, so that huge values can't overflow.
    let max = values.iter().flatten().copied().fold(0., f64::max);
    let total: f64 = if complete && max > 0. {
        values.iter().flatten().map(|value| value / max).sum()
    } else {
        0.
    };
    let mut offset = 0.;
    let segments = values
        .into_iter()
        .map(|value| {
            let share = if total > 0. {
                value.unwrap_or(0.) / max / total * 100.
            } else {
                0.
            };
            let segment = Segment {
                value,
                share,
                offset,
            };
            offset += share;
            segment
        })
        .collect();
    Column {
        id,
        valid: total > 0.,
        segments,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn composition(series: &[&[Option<f64>]]) -> Composition {
        let count = series.first().map_or(0, |values| values.len());
        let series = series.iter().enumerate().map(|(index, values)| {
            CompositionSeries::new(index.to_string(), "", gpui::black(), values.iter().copied())
        });
        let periods = (0..count).map(|index| index.to_string().into());
        Composition::new(series.collect(), periods.collect())
    }

    #[test]
    fn shares_stack_to_the_whole() {
        let data = composition(&[&[Some(1.), Some(f64::MAX)], &[Some(3.), Some(f64::MAX)]]);
        let shares = |index: usize| {
            let segments = data.columns[index].segments.iter();
            segments.map(|s| (s.offset, s.share)).collect::<Vec<_>>()
        };
        assert_eq!(shares(0), [(0., 25.), (25., 75.)]);
        assert_eq!(shares(1), [(0., 50.), (50., 50.)]);
    }

    #[test]
    fn incomplete_periods_are_gaps() {
        let data = composition(&[
            &[Some(1.), None, Some(0.), Some(-1.), Some(f64::NAN)],
            &[Some(0.), Some(1.), Some(0.), Some(2.), Some(1.)],
        ]);
        let valid: Vec<_> = data.columns.iter().map(|column| column.valid).collect();
        assert_eq!(valid, [true, false, false, false, false]);
    }

    #[test]
    fn repeated_names_are_dropped_with_their_values() {
        let series = CompositionSeries::new("a", "A", gpui::black(), [1., 2., 3.]);
        let twice = vec![series.clone(), series];
        let data = Composition::new(twice, ["x", "x", "y"].map(Into::into).to_vec());
        assert_eq!(data.series.len(), 1);
        let values: Vec<_> = data.columns.iter().map(|c| c.segments[0].value).collect();
        assert_eq!(values, [Some(1.), Some(3.)]);
        assert!(composition(&[]).columns.is_empty());
    }

    #[test]
    fn areas_break_at_gaps() {
        let data = composition(&[&[Some(1.), Some(1.), None, Some(1.)]]);
        let area = data.area(0, [1., 1.]);
        let expected = SvgPath::builder()
            .move_to(12.5, 0.)
            .line_to(37.5, 0.)
            .line_to(37.5, 100.)
            .line_to(12.5, 100.)
            .close()
            .move_to(75., 100.)
            .line_to(75., 0.)
            .line_to(100., 0.)
            .line_to(100., 100.)
            .close()
            .build();
        assert_eq!(area, expected);
    }
}

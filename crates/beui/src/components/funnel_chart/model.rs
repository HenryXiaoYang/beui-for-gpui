//! beUI's `model.ts`.

use super::FunnelChartDirection;
use crate::prelude::*;
use std::collections::HashSet;

/// One step of the funnel.
#[derive(Clone, Debug, PartialEq)]
pub struct FunnelStage {
    /// Unique, and the same whenever the count changes.
    pub id: SharedString,
    /// Its name in the tooltip and in the line below the plot.
    pub label: SharedString,
    /// How many reached it. A stage with a negative or infinite count is left out.
    pub value: f64,
    /// Color of its part of the funnel. Without it, one of five from blue to teal by its place.
    pub color: Option<Hsla>,
}

impl FunnelStage {
    /// `id` is unique in the chart, `label` is shown, and `value` is how many reached the stage.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, value: f64) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value,
            color: None,
        }
    }

    /// Color of its part of the funnel, one of five from blue to teal by default.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }
}

/// A stage and how it compares. The conversions are percentages, and missing after a stage that
/// nobody reached.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Row {
    pub stage: FunnelStage,
    /// Of the largest stage, from 0 to 1.
    pub proportion: f32,
    /// From the first stage.
    pub conversion: Option<f64>,
    /// From the stage before.
    pub step: Option<f64>,
    /// The difference to the stage before.
    pub change: f64,
}

pub(super) struct Funnel {
    pub rows: Vec<Row>,
}

/// The points of a stage's outline, across and down.
pub(super) type Outline = [f32; 28];

impl Funnel {
    pub fn new(mut stages: Vec<FunnelStage>) -> Self {
        let mut seen = HashSet::new();
        stages.retain(|stage| {
            stage.value.is_finite() && stage.value >= 0. && seen.insert(stage.id.clone())
        });
        let first = stages.first().map_or(0., |stage| stage.value);
        let most = stages.iter().map(|stage| stage.value).fold(0., f64::max);
        let of = |value: f64, whole: f64| (whole > 0.).then_some(value / whole * 100.);
        let mut previous = None;
        let rows = stages
            .into_iter()
            .map(|stage| {
                let value = stage.value;
                let before = previous.replace(value);
                Row {
                    stage,
                    proportion: if most > 0. { (value / most) as f32 } else { 0. },
                    conversion: of(value, first),
                    step: before.and_then(|before| of(value, before)),
                    change: before.map_or(0., |before| value - before),
                }
            })
            .collect();
        Self { rows }
    }

    /// The outline of one stage, as fractions of the whole plot: a point to start at, a line, two
    /// curves down the right side, a line and two curves up the left. It is as wide as its value in
    /// the middle, and as wide as its neighbour where they meet.
    pub fn outline(&self, index: usize, direction: FunnelChartDirection) -> Outline {
        let count = self.rows.len();
        let width = |index: usize| self.rows[index].proportion;
        let value = width(index);
        let top = index
            .checked_sub(1)
            .map_or(value, |before| (width(before) + value) / 2.);
        let bottom = if index + 1 == count {
            value
        } else {
            (value + width(index + 1)) / 2.
        };
        let start = index as f32 / count as f32;
        let end = (index + 1) as f32 / count as f32;
        let middle = (start + end) / 2.;
        let quarter = (end - start) / 4.;
        // The widths down the right side, and where they are.
        let side = [
            (top, start),
            (top, start + quarter),
            (value, middle - quarter),
            (value, middle),
            (value, middle + quarter),
            (bottom, end - quarter),
            (bottom, end),
        ];
        let right = side.map(|(width, along)| (0.5 + width * 0.46, along));
        let mut left = side.map(|(width, along)| (0.5 - width * 0.46, along));
        left.reverse();
        let mut outline = [0.; 28];
        for (at, (across, along)) in right.into_iter().chain(left).enumerate() {
            let point = match direction {
                FunnelChartDirection::Vertical => [across, along],
                FunnelChartDirection::Horizontal => [along, across],
            };
            outline[at * 2..at * 2 + 2].copy_from_slice(&point);
        }
        outline
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn funnel(values: &[f64]) -> Funnel {
        let stages = values
            .iter()
            .enumerate()
            .map(|(index, value)| FunnelStage::new(index.to_string(), "", *value));
        Funnel::new(stages.collect())
    }

    #[test]
    fn compares_with_the_first_and_the_previous() {
        let rows = funnel(&[200., -1., 100., f64::NAN, 150.]).rows;
        let of = |row: &Row| (row.proportion, row.conversion, row.step, row.change);
        assert_eq!(rows.len(), 3);
        assert_eq!(of(&rows[0]), (1., Some(100.), None, 0.));
        assert_eq!(of(&rows[1]), (0.5, Some(50.), Some(50.), -100.));
        assert_eq!(of(&rows[2]), (0.75, Some(75.), Some(150.), 50.));
    }

    #[test]
    fn nothing_to_compare_with() {
        let rows = funnel(&[0., 5.]).rows;
        assert_eq!((rows[1].conversion, rows[1].step), (None, None));
        assert_eq!(funnel(&[0.]).rows[0].proportion, 0.);
        assert!(funnel(&[]).rows.is_empty());
        let same = FunnelStage::new("a", "", 1.);
        assert_eq!(Funnel::new(vec![same.clone(), same]).rows.len(), 1);
    }

    #[test]
    fn neighbours_meet() {
        for direction in [
            FunnelChartDirection::Vertical,
            FunnelChartDirection::Horizontal,
        ] {
            let funnel = funnel(&[100., 60., 20.]);
            let (first, second) = (funnel.outline(0, direction), funnel.outline(1, direction));
            // The end of the right side and the start of the left are the next one's start.
            assert_eq!(first[12..14], second[0..2]);
            assert_eq!(first[14..16], second[26..28]);
        }
    }
}

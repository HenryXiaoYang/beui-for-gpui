//! Which day each cell is and what a selection covers.

use crate::format::round;
use jiff::{ToSpan as _, civil::Date};

/// A day in the grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeatCalendarCell {
    /// The column, 0 for the oldest week.
    pub week: usize,
    /// The row, 0 for Monday.
    pub day: usize,
}

impl HeatCalendarCell {
    /// `week` is the column, 0 for the oldest one, and `day` the row, 0 for Monday.
    pub const fn new(week: usize, day: usize) -> Self {
        Self { week, day }
    }

    pub(super) fn index(self) -> usize {
        self.week * 7 + self.day
    }

    pub(super) fn at(index: usize) -> Self {
        Self::new(index / 7, index % 7)
    }

    /// How many cells away the farther of both directions is.
    pub(super) fn distance(self, other: Self) -> usize {
        self.week
            .abs_diff(other.week)
            .max(self.day.abs_diff(other.day))
    }
}

/// A selected day, or the days between two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeatCalendarSelection {
    /// The day that was clicked first.
    pub start: HeatCalendarCell,
    /// The day that was clicked second, before or after `start`.
    pub end: Option<HeatCalendarCell>,
}

impl HeatCalendarSelection {
    /// A range that starts at `start` and is still open: it follows the pointer until a click ends
    /// it.
    pub const fn new(start: HeatCalendarCell) -> Self {
        Self { start, end: None }
    }

    /// Ends the range at this day, which may be before its start.
    pub const fn end(mut self, end: HeatCalendarCell) -> Self {
        self.end = Some(end);
        self
    }

    /// `selection` after a click on `cell`: the first click anchors a range, the second one ends
    /// it and the third one clears it.
    pub(super) fn clicked(selection: Option<Self>, cell: HeatCalendarCell) -> Option<Self> {
        match selection {
            None => Some(Self {
                start: cell,
                end: None,
            }),
            Some(Self { start, end: None }) if start != cell => Some(Self {
                start,
                end: Some(cell),
            }),
            Some(_) => None,
        }
    }
}

/// The dates and values of the grid.
pub(super) struct Days {
    pub weeks: usize,
    pub values: Vec<Vec<f32>>,
    pub max_count: f64,
    pub start: Date,
    pub end: Date,
}

impl Days {
    pub fn new(weeks: usize, values: Vec<Vec<f32>>, max_count: f64, end: Date) -> Self {
        let since_monday = i64::from(end.weekday().to_monday_zero_offset());
        let back = since_monday + (weeks as i64 - 1) * 7;
        Self {
            weeks,
            values,
            max_count,
            start: end.saturating_sub(back.days()),
            end,
        }
    }

    /// The strength of a day from 0 to 1.
    pub fn level(&self, cell: HeatCalendarCell) -> f32 {
        let week = self.values.get(cell.week);
        let level = week.and_then(|week| week.get(cell.day)).copied();
        // `max` makes 0 of NaN, which `clamp` keeps.
        level.unwrap_or(0.).max(0.).clamp(0., 1.)
    }

    pub fn count(&self, cell: HeatCalendarCell) -> f64 {
        round(f64::from(self.level(cell)) * self.max_count)
    }

    pub fn date(&self, index: usize) -> Date {
        self.start.saturating_add((index as i64).days())
    }

    /// How many cells there are, up to the last day.
    pub fn len(&self) -> usize {
        (0..self.weeks * 7)
            .rev()
            .find(|index| self.date(*index) <= self.end)
            .map_or(0, |index| index + 1)
    }

    pub fn holds(&self, selection: &HeatCalendarSelection) -> bool {
        let cells = [Some(selection.start), selection.end];
        cells.into_iter().flatten().all(|cell| self.has(cell))
    }

    pub fn has(&self, cell: HeatCalendarCell) -> bool {
        cell.week < self.weeks && cell.day < 7 && self.date(cell.index()) <= self.end
    }

    /// The sum of the days from `first` to `last`.
    pub fn total(&self, first: usize, last: usize) -> f64 {
        (first..=last)
            .map(|index| self.count(HeatCalendarCell::at(index)))
            .sum()
    }

    /// The weeks whose column names its month. The first one yields if the next follows within two
    /// columns, so that names never overlap.
    pub fn month_starts(&self) -> Vec<usize> {
        let month = |week: usize| self.date(week * 7).month();
        let mut starts: Vec<_> = (0..self.weeks)
            .filter(|week| *week == 0 || month(week - 1) != month(*week))
            .collect();
        if starts.get(1).is_some_and(|week| *week <= 2) {
            starts.remove(0);
        }
        starts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    fn days(weeks: usize, end: Date) -> Days {
        Days::new(weeks, vec![vec![0.5, 2., f32::NAN]], 14., end)
    }

    #[test]
    fn weeks_start_on_mondays_and_end_today() {
        // A Thursday.
        let days = days(16, date(2026, 10, 8));
        assert_eq!(days.start, date(2026, 6, 22));
        assert_eq!(days.len(), 15 * 7 + 4);
        assert!(days.has(HeatCalendarCell::new(15, 3)));
        assert!(!days.has(HeatCalendarCell::new(15, 4)));
        assert!(!days.has(HeatCalendarCell::new(3, 7)));
        // June's last days leave no room for its name.
        assert_eq!(days.month_starts(), [2, 6, 11, 15]);
    }

    #[test]
    fn counts_come_from_levels() {
        let days = days(1, date(2026, 10, 11));
        let count = |day| days.count(HeatCalendarCell::new(0, day));
        assert_eq!([0, 1, 2, 3].map(count), [7., 14., 0., 0.]);
        assert_eq!(days.total(0, 6), 21.);
    }

    #[test]
    fn three_clicks_make_and_clear_a_range() {
        let [a, b] = [HeatCalendarCell::new(4, 1), HeatCalendarCell::new(2, 6)];
        let click = HeatCalendarSelection::clicked;
        let first = click(None, a);
        let second = click(first, b);
        assert_eq!(
            second.map(|range| (range.start, range.end)),
            Some((a, Some(b)))
        );
        assert_eq!((click(first, a), click(second, a)), (None, None));
    }
}

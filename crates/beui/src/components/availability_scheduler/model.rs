//! Hours of a week, and which times can be chosen for them.

use jiff::civil::{Time, Weekday, time};
use std::ops::{Index, IndexMut};

/// Hours of one day, from `start` until `end`. The last minute there is to end at is 23:59, which
/// stands for midnight.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TimeRange {
    /// When it begins.
    pub start: Time,
    /// When it ends, on the same day.
    pub end: Time,
}

impl TimeRange {
    /// Doesn't check the times. [`DayAvailability::hours`] skips a range that doesn't end after it
    /// starts.
    pub const fn new(start: Time, end: Time) -> Self {
        Self { start, end }
    }

    pub(super) const WORKDAY: Self = Self::new(time(9, 0, 0, 0), time(17, 0, 0, 0));
}

/// The hours of a day. They are kept while it is not `enabled`, for when it is again.
///
/// The `ranges` are as they were entered: in any order, and they may overlap. Use
/// [`hours`](Self::hours) to find out when someone is available.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DayAvailability {
    /// Whether the day is switched on. While it is off, its ranges are kept but don't count.
    pub enabled: bool,
    /// The times as they were entered, in any order, also while the day is off.
    pub ranges: Vec<TimeRange>,
}

impl DayAvailability {
    /// A day with these hours.
    pub fn open(ranges: impl IntoIterator<Item = TimeRange>) -> Self {
        Self {
            enabled: true,
            ranges: ranges.into_iter().collect(),
        }
    }

    /// A day without hours.
    pub fn closed() -> Self {
        Self::default()
    }

    /// The times this comes down to: in order, with ranges that overlap or touch as one. None while
    /// the day is not `enabled`.
    pub fn hours(&self) -> Vec<TimeRange> {
        let ranges = self.ranges.iter().copied().filter(|_| self.enabled);
        let mut ranges: Vec<_> = ranges.filter(|range| range.start < range.end).collect();
        ranges.sort_by_key(|range| range.start);
        ranges.dedup_by(|next, last| {
            let one = next.start <= last.end;
            if one {
                last.end = last.end.max(next.end);
            }
            one
        });
        ranges
    }

    pub(super) fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if enabled && self.ranges.is_empty() {
            self.ranges.push(TimeRange::WORKDAY);
        }
    }

    /// Adds an hour, one hour after the last range.
    pub(super) fn add(&mut self) {
        let start = match self.ranges.last() {
            Some(last) => (minutes(last.end) + 60).min(DAY - 60),
            None => 9 * 60,
        };
        self.enabled = true;
        self.ranges.push(TimeRange::new(at(start), at(start + 60)));
    }

    /// Without its last hours the day is closed.
    pub(super) fn remove(&mut self, nth: usize) {
        if nth < self.ranges.len() {
            self.ranges.remove(nth);
        }
        self.enabled = !self.ranges.is_empty();
    }

    pub(super) fn set(&mut self, nth: usize, edge: Edge, to: Time, slots: &[i32]) {
        if let Some(range) = self.ranges.get_mut(nth) {
            match edge {
                Edge::Start => range.start = to,
                Edge::End => range.end = to,
            }
            *range = clamp(*range, slots, edge);
        }
    }
}

/// The hours of every day of a week: `week[Weekday::Monday]`. By default Monday to Friday from 9
/// to 5.
///
/// ```
/// # use beui::availability_scheduler::{DayAvailability, TimeRange, WeekAvailability};
/// use jiff::civil::{Weekday, time};
///
/// let mut week = WeekAvailability::default();
/// let morning = TimeRange::new(time(10, 0, 0, 0), time(12, 30, 0, 0));
/// week[Weekday::Saturday] = DayAvailability::open([morning]);
/// assert!(!week[Weekday::Sunday].enabled);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeekAvailability([DayAvailability; 7]);

impl WeekAvailability {
    /// A week without hours.
    pub fn closed() -> Self {
        Self(Default::default())
    }

    /// The days from Monday on.
    pub fn days(&self) -> impl Iterator<Item = (Weekday, &DayAvailability)> {
        WEEKDAYS.into_iter().zip(&self.0)
    }
}

impl Default for WeekAvailability {
    fn default() -> Self {
        Self(WEEKDAYS.map(|day| DayAvailability {
            enabled: !matches!(day, Weekday::Saturday | Weekday::Sunday),
            ranges: vec![TimeRange::WORKDAY],
        }))
    }
}

impl Index<Weekday> for WeekAvailability {
    type Output = DayAvailability;

    fn index(&self, day: Weekday) -> &DayAvailability {
        &self.0[index(day)]
    }
}

impl IndexMut<Weekday> for WeekAvailability {
    fn index_mut(&mut self, day: Weekday) -> &mut DayAvailability {
        &mut self.0[index(day)]
    }
}

pub(super) const WEEKDAYS: [Weekday; 7] = [
    Weekday::Monday,
    Weekday::Tuesday,
    Weekday::Wednesday,
    Weekday::Thursday,
    Weekday::Friday,
    Weekday::Saturday,
    Weekday::Sunday,
];

pub(super) fn index(day: Weekday) -> usize {
    day.to_monday_zero_offset() as usize
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Edge {
    Start,
    End,
}

/// Minutes in a day.
const DAY: i32 = 24 * 60;

pub(super) fn minutes(time: Time) -> i32 {
    i32::from(time.hour()) * 60 + i32::from(time.minute())
}

/// The time so many minutes into the day, which ends at 23:59.
pub(super) fn at(minutes: i32) -> Time {
    let minutes = minutes.clamp(0, DAY - 1);
    time((minutes / 60) as i8, (minutes % 60) as i8, 0, 0)
}

/// The times to choose from, in minutes.
pub(super) fn slots(step: u32) -> Vec<i32> {
    let step = step.clamp(1, DAY as u32) as usize;
    (0..DAY).step_by(step).collect()
}

/// Same-day ranges only. A valid pair is left alone, so that saved hours between two slots stay.
/// Otherwise the end that was just chosen stays, and the other one goes to the slot beside it.
fn clamp(range: TimeRange, slots: &[i32], changed: Edge) -> TimeRange {
    let (start, end) = (minutes(range.start), minutes(range.end));
    let (Some(&first), Some(&last)) = (slots.first(), slots.last()) else {
        return range;
    };
    if end > start {
        return range;
    }
    let snap = |to: i32| {
        let near = |slot: &&i32| (**slot - to).abs();
        slots.iter().min_by_key(near).copied().unwrap_or(first)
    };
    let (start, end) = match changed {
        Edge::End => {
            let end = snap(end);
            match slots.iter().rev().find(|slot| **slot < end) {
                Some(earlier) => (*earlier, end),
                // Nothing ends at midnight, so this takes the first pair.
                None if slots.len() > 1 => (first, slots[1]),
                None => (snap(start), end),
            }
        }
        Edge::Start => {
            let start = snap(start);
            match slots.iter().find(|slot| **slot > start) {
                Some(later) => (start, *later),
                None if slots.len() > 1 => (slots[slots.len() - 2], last),
                None => (start, snap(end)),
            }
        }
    };
    TimeRange::new(at(start), at(end))
}

/// The times that `edge` of `range` can be, with the one it is, which may be between slots.
pub(super) fn choices(slots: &[i32], range: TimeRange, edge: Edge) -> Vec<Time> {
    let (start, end) = (minutes(range.start), minutes(range.end));
    let fits = |slot: &i32| match edge {
        Edge::Start => *slot < end,
        Edge::End => *slot > start,
    };
    let mut choices: Vec<_> = slots.iter().copied().filter(fits).collect();
    if choices.is_empty() {
        // Saved hours can be impossible. This leaves a way out, with the other end's help.
        choices.extend(match edge {
            Edge::Start => slots.first(),
            Edge::End => slots.last(),
        });
    }
    let current = match edge {
        Edge::Start => start,
        Edge::End => end,
    };
    if let Err(place) = choices.binary_search(&current) {
        choices.insert(place, current);
    }
    choices.into_iter().map(at).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range(start: (i8, i8), end: (i8, i8)) -> TimeRange {
        TimeRange::new(time(start.0, start.1, 0, 0), time(end.0, end.1, 0, 0))
    }

    #[test]
    fn a_range_that_would_be_empty_moves_its_other_end() {
        let slots = slots(30);
        let set = |edge, to: (i8, i8)| {
            let mut day = DayAvailability::open([range((9, 0), (17, 0))]);
            day.set(0, edge, time(to.0, to.1, 0, 0), &slots);
            day.ranges[0]
        };
        assert_eq!(set(Edge::Start, (18, 0)), range((18, 0), (18, 30)));
        assert_eq!(set(Edge::Start, (23, 30)), range((23, 0), (23, 30)));
        assert_eq!(set(Edge::End, (8, 0)), range((7, 30), (8, 0)));
        assert_eq!(set(Edge::End, (0, 0)), range((0, 0), (0, 30)));
        assert_eq!(set(Edge::End, (18, 0)), range((9, 0), (18, 0)));
    }

    #[test]
    fn saved_times_between_slots_stay() {
        let half_days = slots(720);
        let mut day = DayAvailability::open([range((9, 0), (17, 0))]);
        day.set(0, Edge::Start, time(12, 0, 0, 0), &half_days);
        assert_eq!(day.ranges, [range((12, 0), (17, 0))]);
        let ends = choices(&half_days, day.ranges[0], Edge::End);
        assert_eq!(ends, [12, 17].map(|hour| time(hour, 0, 0, 0)));
        let starts = choices(&slots(30), range((9, 10), (10, 0)), Edge::Start);
        assert_eq!(
            starts[18..],
            [(9, 0), (9, 10), (9, 30)].map(|(h, m)| time(h, m, 0, 0))
        );
    }

    #[test]
    fn impossible_hours_leave_a_way_out() {
        let slots = slots(30);
        let midnight = range((0, 0), (0, 0));
        assert_eq!(choices(&slots, midnight, Edge::Start), [time(0, 0, 0, 0)]);
        assert_eq!(choices(&slots, midnight, Edge::End).len(), 48);
        let last = range((23, 30), (23, 30));
        assert_eq!(choices(&slots, last, Edge::End), [time(23, 30, 0, 0)]);
    }

    #[test]
    fn hours_are_added_after_the_last_and_within_the_day() {
        let mut day = DayAvailability::closed();
        day.set_enabled(true);
        assert_eq!(day.ranges, [TimeRange::WORKDAY]);
        day.add();
        assert_eq!(day.ranges[1], range((18, 0), (19, 0)));
        for _ in 0..4 {
            day.add();
        }
        assert_eq!(day.ranges[5], range((23, 0), (23, 59)));
        for _ in 0..6 {
            day.remove(0);
        }
        assert!(!day.enabled && day.ranges.is_empty());
        day.remove(0);
        day.add();
        assert_eq!(day.ranges, [range((9, 0), (10, 0))]);
    }

    #[test]
    fn hours_that_overlap_or_touch_are_one() {
        let mut day = DayAvailability::open([
            range((13, 0), (17, 0)),
            range((9, 0), (12, 0)),
            range((10, 0), (11, 0)),
            range((12, 0), (12, 30)),
            range((22, 0), (0, 0)),
            range((16, 0), (18, 0)),
        ]);
        assert_eq!(
            day.hours(),
            [range((9, 0), (12, 30)), range((13, 0), (18, 0))]
        );
        day.set_enabled(false);
        assert!(day.hours().is_empty());
    }

    #[test]
    fn any_step_gives_times() {
        assert_eq!(slots(0).len(), 1440);
        assert_eq!(slots(u32::MAX), [0]);
        assert_eq!(slots(45).last(), Some(&(23 * 60 + 15)));
    }
}

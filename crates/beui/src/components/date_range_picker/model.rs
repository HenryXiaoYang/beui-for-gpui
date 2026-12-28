//! Which dates a calendar shows and which of them can be picked.

use jiff::{
    ToSpan as _,
    civil::{Date, Weekday},
};
use std::rc::Rc;

/// The days from one date to another, both included, or only the first of them.
///
/// Dates belong to no time zone: 7 March is 7 March wherever the app runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DateRange {
    /// The first day.
    pub from: Date,
    /// The last day. `None` while only the first one has been picked.
    pub to: Option<Date>,
}

impl DateRange {
    /// The days between two dates, whichever comes first.
    pub fn new(a: Date, b: Date) -> Self {
        Self {
            from: a.min(b),
            to: Some(a.max(b)),
        }
    }

    /// A range whose last day hasn't been picked yet.
    pub fn starting(from: Date) -> Self {
        Self { from, to: None }
    }

    /// A single day.
    pub fn day(date: Date) -> Self {
        Self::new(date, date)
    }

    /// Whether `date` is one of the days, the first and the last included. Without a last day only
    /// the first one counts.
    pub fn contains(&self, date: Date) -> bool {
        self.from <= date && date <= self.to.unwrap_or(self.from)
    }

    /// How many days it covers, or `None` without a last day.
    pub fn days(&self) -> Option<usize> {
        let Self { from, to } = self.ordered();
        Some(days_between(from, to?) as usize + 1)
    }

    fn ordered(self) -> Self {
        match self.to {
            Some(to) => Self::new(self.from, to),
            None => self,
        }
    }
}

fn days_between(from: Date, to: Date) -> i64 {
    from.duration_until(to).as_hours() / 24
}

fn plus_days(date: Date, days: i64) -> Option<Date> {
    date.checked_add(days.days()).ok()
}

pub(super) fn shift_month(date: Date, months: i32) -> Option<Date> {
    // The last day of the month if it has no such day.
    let date = date.checked_add(months.months()).ok()?;
    (date.year() >= 0).then_some(date)
}

/// What to show instead of days, to jump to a month or a year.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DateRangePickerView {
    /// The dates of one month.
    #[default]
    Days,
    /// The twelve months of a year.
    Months,
    /// Twelve years at a time.
    Years,
}

/// How far a key moves among the dates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    Days(i64),
    WeekStart,
    WeekEnd,
}

/// How many years are shown to choose from.
const YEARS: i16 = 12;

/// What can be picked.
#[derive(Clone, Default)]
pub(super) struct Rules {
    pub min: Option<Date>,
    pub max: Option<Date>,
    pub is_disabled: Option<Rc<dyn Fn(Date) -> bool>>,
    pub disabled: bool,
    pub single: bool,
    /// Days from Sunday to the first day of a week.
    pub first_day: i8,
}

impl Rules {
    /// The selection as this mode has it.
    pub fn normal(&self, range: DateRange) -> DateRange {
        if self.single {
            DateRange::day(range.from)
        } else {
            range.ordered()
        }
    }

    pub fn clamp(&self, date: Date) -> Date {
        match (self.min, self.max) {
            (Some(min), _) if date < min => min,
            (_, Some(max)) if date > max => max,
            _ => date,
        }
    }

    pub fn clamp_month(&self, month: Date) -> Date {
        let month = month.first_of_month();
        let first = |limit: Option<Date>| limit.map(|date| date.first_of_month());
        let month = first(self.max).map_or(month, |max| month.min(max));
        // Last, so that it always ends up in the same month when `min` is after `max`.
        first(self.min).map_or(month, |min| month.max(min))
    }

    pub fn unavailable(&self, date: Date) -> bool {
        self.disabled
            || self.min.is_some_and(|min| date < min)
            || self.max.is_some_and(|max| date > max)
            || self.is_disabled.as_ref().is_some_and(|off| off(date))
    }

    pub fn range_available(&self, range: DateRange) -> bool {
        if self.single {
            return !self.unavailable(range.from);
        }
        let (from, last) = (range.from, range.to.unwrap_or(range.from));
        if last < from || self.unavailable(from) || self.unavailable(last) {
            return false;
        }
        // Only the app's own rule can close days in the middle.
        self.is_disabled.is_none()
            || std::iter::successors(plus_days(from, 1), |date| plus_days(*date, 1))
                .take_while(|date| *date < last)
                .all(|date| !self.unavailable(date))
    }

    /// The date Tab reaches in `month`: the one it was on, or the first that can be picked.
    pub fn active(&self, month: Date, cursor: Option<Date>) -> Option<Date> {
        cursor
            .filter(|date| date.first_of_month() == month && !self.unavailable(*date))
            .or_else(|| days_of(month).find(|date| !self.unavailable(*date)))
    }

    /// Days from the start of the week to `date`.
    fn weekday(&self, date: Date) -> i8 {
        (date.weekday().to_sunday_zero_offset() - self.first_day).rem_euclid(7)
    }

    /// The date that a key goes to. Arrows skip what can't be picked.
    pub fn step(&self, base: Date, step: Step) -> Option<Date> {
        let days = match step {
            Step::Days(days) => days,
            Step::WeekStart => -i64::from(self.weekday(base)),
            Step::WeekEnd => 6 - i64::from(self.weekday(base)),
        };
        let mut next = plus_days(base, days)?;
        if matches!(step, Step::Days(_)) {
            for _ in 0..366 {
                if !self.unavailable(next) {
                    break;
                }
                if next != self.clamp(next) {
                    return None;
                }
                next = plus_days(next, days.signum())?;
            }
        }
        (next.year() >= 0 && !self.unavailable(next)).then_some(next)
    }

    /// The weekdays in the order of the columns.
    pub fn weekdays(&self) -> [Weekday; 7] {
        std::array::from_fn(|column| {
            let offset = (column as i8 + self.first_day) % 7;
            Weekday::from_sunday_zero_offset(offset).unwrap_or(Weekday::Sunday)
        })
    }

    /// Always six weeks, so that the calendar keeps its height from month to month.
    pub fn weeks(&self, month: Date) -> [[Option<Date>; 7]; 6] {
        let leading = self.weekday(month) as usize;
        let mut weeks = [[None; 7]; 6];
        for (day, date) in days_of(month).enumerate() {
            let cell = leading + day;
            weeks[cell / 7][cell % 7] = Some(date);
        }
        weeks
    }

    /// The first and the last year there is.
    pub fn years(&self) -> (i16, i16) {
        (
            self.min.map_or(0, Date::year),
            self.max.map_or(9999, Date::year),
        )
    }

    /// The first years of the first page of years and of the last, which has twelve years too if
    /// there are as many.
    pub fn year_pages(&self) -> (i16, i16) {
        let (first, last) = self.years();
        (first, first.max(last - (YEARS - 1)))
    }

    pub fn clamp_year_page(&self, page: i16) -> i16 {
        let (first, last) = self.year_pages();
        page.max(first).min(last)
    }

    /// The page that `year` is on.
    pub fn year_page(&self, year: i16) -> i16 {
        let (first, _) = self.years();
        self.clamp_year_page(first + (year - first).div_euclid(YEARS) * YEARS)
    }

    pub fn page_years(&self, page: i16) -> std::ops::RangeInclusive<i16> {
        page..=(page + YEARS - 1).min(self.years().1)
    }

    /// Whether some of `month` is within the limits.
    pub fn has_month(&self, month: Date) -> bool {
        !self.disabled && self.clamp_month(month) == month
    }
}

fn days_of(month: Date) -> impl Iterator<Item = Date> {
    let last = month.days_in_month();
    (0..last).filter_map(move |day| plus_days(month.first_of_month(), day.into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    fn weekends_off() -> Rules {
        Rules {
            is_disabled: Some(Rc::new(|date| {
                matches!(date.weekday(), Weekday::Saturday | Weekday::Sunday)
            })),
            ..Rules::default()
        }
    }

    #[test]
    fn months_are_shifted_to_a_day_they_have() {
        let shift = |from, months| shift_month(from, months).unwrap();
        assert_eq!(shift(date(2026, 1, 31), 1), date(2026, 2, 28));
        assert_eq!(shift(date(2028, 1, 31), 1), date(2028, 2, 29));
        assert_eq!(shift(date(2028, 2, 29), 12), date(2029, 2, 28));
        assert_eq!(shift(date(2026, 12, 31), 1), date(2027, 1, 31));
        assert_eq!(shift(date(2027, 1, 15), -1), date(2026, 12, 15));
        assert_eq!(shift_month(date(9999, 12, 1), 1), None);
        assert_eq!(shift_month(date(0, 1, 1), -1), None);
    }

    #[test]
    fn a_month_fills_its_weeks_from_any_first_day() {
        let february = |year, first_day| {
            let rules = Rules {
                first_day,
                ..Rules::default()
            };
            let weeks = rules.weeks(date(year, 2, 1));
            let first = weeks[0].iter().position(Option::is_some).unwrap();
            (first, weeks.iter().flatten().flatten().count())
        };
        // 1 February 2026 was a Sunday, in 2028 it is a Tuesday.
        assert_eq!(february(2026, 0), (0, 28));
        assert_eq!(february(2026, 1), (6, 28));
        assert_eq!(february(2028, 0), (2, 29));
        assert_eq!(february(2028, 6), (3, 29));
        // The longest way through a grid: 31 days that start in the last column.
        for first_day in 0..7 {
            for month in 1..=12 {
                let rules = Rules {
                    first_day,
                    ..Rules::default()
                };
                let month = date(2027, month, 1);
                let days = rules.weeks(month).iter().flatten().flatten().count();
                assert_eq!(days, month.days_in_month() as usize);
            }
        }
        let monday = Rules {
            first_day: 1,
            ..Rules::default()
        };
        assert_eq!(monday.weekdays()[0], Weekday::Monday);
        assert_eq!(monday.weekdays()[6], Weekday::Sunday);
    }

    #[test]
    fn ranges_count_calendar_days() {
        let days = |a, b| DateRange::new(a, b).days();
        assert_eq!(days(date(2026, 12, 30), date(2027, 1, 2)), Some(4));
        assert_eq!(days(date(2028, 2, 28), date(2028, 3, 1)), Some(3));
        // Clocks change on 29 March and on 25 October 2026 in Berlin.
        assert_eq!(days(date(2026, 3, 28), date(2026, 3, 30)), Some(3));
        assert_eq!(days(date(2026, 10, 24), date(2026, 10, 26)), Some(3));
        assert_eq!(DateRange::starting(date(2026, 1, 1)).days(), None);
        let backwards = DateRange::new(date(2027, 1, 2), date(2026, 12, 30));
        assert_eq!(backwards.from, date(2026, 12, 30));
        assert!(backwards.contains(date(2027, 1, 1)));
        // Put together by the app, the last day first.
        let backwards = DateRange {
            from: date(2027, 1, 2),
            to: Some(date(2026, 12, 30)),
        };
        assert_eq!(backwards.days(), Some(4));
    }

    #[test]
    fn arrows_skip_closed_days_and_home_does_not() {
        let rules = weekends_off();
        let friday = date(2027, 1, 1);
        assert_eq!(rules.step(friday, Step::Days(1)), Some(date(2027, 1, 4)));
        assert_eq!(rules.step(date(2027, 1, 4), Step::Days(-1)), Some(friday));
        assert_eq!(rules.step(friday, Step::Days(-7)), Some(date(2026, 12, 25)));
        assert_eq!(rules.step(friday, Step::WeekStart), None);
        let open = Rules::default();
        assert_eq!(open.step(friday, Step::WeekStart), Some(date(2026, 12, 27)));
        assert_eq!(open.step(friday, Step::WeekEnd), Some(date(2027, 1, 2)));
        let monday = Rules {
            first_day: 1,
            ..Rules::default()
        };
        assert_eq!(monday.step(friday, Step::WeekEnd), Some(date(2027, 1, 3)));
    }

    #[test]
    fn arrows_stop_at_the_limits() {
        let rules = Rules {
            min: Some(date(2026, 12, 5)),
            max: Some(date(2026, 12, 25)),
            ..Rules::default()
        };
        assert_eq!(rules.step(date(2026, 12, 25), Step::Days(1)), None);
        assert_eq!(rules.step(date(2026, 12, 6), Step::Days(-7)), None);
        assert_eq!(Rules::default().step(Date::MAX, Step::Days(1)), None);
        assert_eq!(Rules::default().step(date(0, 1, 1), Step::Days(-1)), None);
        // Nothing can be picked at all: it has to give up.
        let none = Rules {
            is_disabled: Some(Rc::new(|_| true)),
            ..Rules::default()
        };
        assert_eq!(none.step(date(2026, 1, 1), Step::Days(1)), None);
        assert_eq!(none.active(date(2026, 1, 1), None), None);
    }

    #[test]
    fn a_range_cannot_span_a_closed_day() {
        let rules = weekends_off();
        let range =
            |a, b| rules.range_available(DateRange::new(date(2027, 1, a), date(2027, 1, b)));
        assert!(range(4, 8));
        assert!(!range(4, 11));
        assert!(!range(2, 4));
    }

    #[test]
    fn limits_the_wrong_way_round_leave_nothing_to_pick() {
        let rules = Rules {
            min: Some(date(2030, 1, 1)),
            max: Some(date(2020, 1, 1)),
            ..Rules::default()
        };
        let month = rules.clamp_month(date(2026, 1, 1));
        assert_eq!(rules.active(month, None), None);
        assert_eq!(rules.page_years(rules.year_page(2026)).count(), 0);
    }

    #[test]
    fn years_come_in_dozens_within_the_limits() {
        let rules = Rules {
            max: Some(date(2026, 12, 25)),
            ..Rules::default()
        };
        // The last page is filled up from the one before.
        assert_eq!(rules.page_years(rules.year_page(2026)), 2015..=2026);
        assert_eq!(rules.page_years(rules.year_page(2010)), 2004..=2015);
        let few = Rules {
            min: Some(date(2024, 6, 1)),
            ..rules
        };
        assert_eq!(few.page_years(few.year_page(2025)), 2024..=2026);
        assert_eq!(few.year_pages(), (2024, 2024));
        assert!(few.has_month(date(2024, 6, 1)) && !few.has_month(date(2024, 5, 1)));
    }
}

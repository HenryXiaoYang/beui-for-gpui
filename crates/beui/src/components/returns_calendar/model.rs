//! What a selection covers and what it adds up to.

/// A month in the grid, or a year's total.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReturnsCalendarCell {
    /// The row, 0 for the first year.
    pub year: usize,
    /// The column: 0 for January to 11 for December, or [`TOTAL`](Self::TOTAL).
    pub month: usize,
}

impl ReturnsCalendarCell {
    /// The column of a year's total, in place of a month.
    pub const TOTAL: usize = 12;

    /// `year` is the row, 0 for the first one, and not a year such as 2026. `month` is 0 for
    /// January to 11 for December.
    pub const fn new(year: usize, month: usize) -> Self {
        Self { year, month }
    }

    /// The total of the year in this row, 0 for the first one.
    pub const fn total(year: usize) -> Self {
        Self::new(year, Self::TOTAL)
    }

    pub(super) fn is_total(self) -> bool {
        self.month == Self::TOTAL
    }

    /// Counts the months and totals row by row.
    pub(super) fn index(self) -> usize {
        self.year * 13 + self.month
    }

    pub(super) fn at(index: usize) -> Self {
        Self::new(index / 13, index % 13)
    }
}

/// A selected cell, or the months or years between two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReturnsCalendarSelection {
    /// The cell that was clicked first.
    pub start: ReturnsCalendarCell,
    /// The cell that was clicked second, before or after `start`. Like that one, it is a month or a
    /// total.
    pub end: Option<ReturnsCalendarCell>,
}

impl ReturnsCalendarSelection {
    /// Selects one cell, as the first click does. [`end`](Self::end) makes it a range.
    pub const fn new(start: ReturnsCalendarCell) -> Self {
        Self { start, end: None }
    }

    /// Makes it the range from the start to this cell, which may come before it. Both have to be
    /// months or both totals, or nothing is selected.
    pub const fn end(mut self, end: ReturnsCalendarCell) -> Self {
        self.end = Some(end);
        self
    }

    /// `selection` after a click on `cell`: the first click anchors a range, the second one ends it
    /// and the third one clears it. A click on the other kind of cell anchors anew.
    pub(super) fn clicked(selection: Option<Self>, cell: ReturnsCalendarCell) -> Option<Self> {
        match selection {
            Some(Self { end: Some(_), .. }) => None,
            Some(Self { start, .. }) if start == cell => None,
            Some(Self { start, .. }) if start.is_total() == cell.is_total() => Some(Self {
                start,
                end: Some(cell),
            }),
            _ => Some(Self {
                start: cell,
                end: None,
            }),
        }
    }
}

/// The months or the years that are selected, first and last.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Span {
    /// Counted from the first year's January.
    Months(usize, usize),
    Years(usize, usize),
}

impl Span {
    /// The range from a selection's start to its end, or to the cell under the pointer.
    pub fn new(selection: ReturnsCalendarSelection, hover: Option<ReturnsCalendarCell>) -> Self {
        let start = selection.start;
        let hover = hover.filter(|hover| hover.is_total() == start.is_total());
        let end = selection.end.or(hover).unwrap_or(start);
        let ends = |[a, b]: [usize; 2]| (a.min(b), a.max(b));
        if start.is_total() {
            let (first, last) = ends([start.year, end.year]);
            Self::Years(first, last)
        } else {
            let (first, last) = ends([start, end].map(|cell| cell.year * 12 + cell.month));
            Self::Months(first, last)
        }
    }

    /// The cells at both ends, which can be the same.
    pub fn ends(self) -> [ReturnsCalendarCell; 2] {
        match self {
            Self::Months(first, last) => {
                [first, last].map(|month| ReturnsCalendarCell::new(month / 12, month % 12))
            }
            Self::Years(first, last) => [first, last].map(ReturnsCalendarCell::total),
        }
    }

    /// Whether `cell` stays lit. A year does with any of its months, and a month with its year.
    pub fn lights(self, cell: ReturnsCalendarCell) -> bool {
        match self {
            Self::Months(first, last) if !cell.is_total() => {
                (first..=last).contains(&(cell.year * 12 + cell.month))
            }
            Self::Months(first, last) => (first / 12..=last / 12).contains(&cell.year),
            Self::Years(first, last) => (first..=last).contains(&cell.year),
        }
    }

    /// How many months or years there are.
    pub fn len(self) -> usize {
        let (Self::Months(first, last) | Self::Years(first, last)) = self;
        last - first + 1
    }
}

/// The years with their returns, each filled up to twelve months.
pub(super) struct Returns {
    pub years: Vec<i32>,
    months: Vec<f64>,
}

impl Returns {
    pub fn new(rows: impl IntoIterator<Item = (i32, Vec<f64>)>) -> Self {
        let (mut years, mut months) = (Vec::new(), Vec::new());
        for (year, returns) in rows {
            years.push(year);
            months.extend((0..12).map(|month| {
                let value = returns.get(month).copied();
                value.filter(|value| value.is_finite()).unwrap_or(0.)
            }));
        }
        Self { years, months }
    }

    pub fn has(&self, cell: ReturnsCalendarCell) -> bool {
        cell.year < self.years.len() && cell.month <= ReturnsCalendarCell::TOTAL
    }

    pub fn holds(&self, selection: &ReturnsCalendarSelection) -> bool {
        let same = |end: ReturnsCalendarCell| end.is_total() == selection.start.is_total();
        self.has(selection.start) && selection.end.is_none_or(|end| self.has(end) && same(end))
    }

    /// The return of a month or a whole year, in percent.
    pub fn value(&self, cell: ReturnsCalendarCell) -> f64 {
        if cell.is_total() {
            self.over(Span::Years(cell.year, cell.year))
        } else {
            self.over(Span::Months(
                cell.year * 12 + cell.month,
                cell.year * 12 + cell.month,
            ))
        }
    }

    /// The compounded return of a range, in percent.
    pub fn over(&self, span: Span) -> f64 {
        let run = match span {
            // Compounding one month would only add rounding errors.
            Span::Months(first, last) if first == last => return self.months[first],
            Span::Months(first, last) => first..last + 1,
            Span::Years(first, last) => first * 12..(last + 1) * 12,
        };
        let months = self.months[run].iter();
        (months.fold(1., |grown, percent| grown * (1. + percent / 100.)) - 1.) * 100.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn cell(year: usize, month: usize) -> ReturnsCalendarCell {
        ReturnsCalendarCell::new(year, month)
    }

    #[test]
    fn missing_months_dont_shift_the_next_year() {
        let returns = Returns::new([(2024, vec![10., 10.]), (2025, vec![-50.])]);
        assert_eq!(returns.value(cell(1, 0)), -50.);
        assert!((returns.value(ReturnsCalendarCell::total(0)) - 21.).abs() < 1e-9);
        assert!((returns.over(Span::Years(0, 1)) + 39.5).abs() < 1e-9);
        assert!((returns.over(Span::Months(1, 12)) + 45.).abs() < 1e-9);
        assert!(!returns.has(cell(2, 0)) && !returns.has(cell(0, 13)));
    }

    #[test]
    fn months_and_years_dont_mix_in_a_range() {
        let click = ReturnsCalendarSelection::clicked;
        let [march, june, year] = [cell(1, 2), cell(0, 5), ReturnsCalendarCell::total(1)];
        let month = click(None, march);
        let anew = click(month, year);
        assert_eq!(
            anew.map(|range| (range.start, range.end)),
            Some((year, None))
        );
        let range = click(month, june).unwrap();
        assert_eq!(Span::new(range, Some(year)), Span::Months(5, 14));
        assert_eq!(Span::new(range, None).ends(), [june, march]);
        assert_eq!(
            (click(Some(range), june), click(month, march)),
            (None, None)
        );
        // The pointer extends an open range only within its own kind.
        let open = month.unwrap();
        assert_eq!(Span::new(open, Some(year)), Span::Months(14, 14));
        assert_eq!(Span::new(open, Some(june)).len(), 10);
    }

    #[test]
    fn a_year_lights_with_any_of_its_months() {
        let span = Span::Months(11, 12);
        let lit = |cell| span.lights(cell);
        assert!(lit(cell(0, 11)) && lit(cell(1, 0)) && !lit(cell(1, 1)));
        assert!(lit(ReturnsCalendarCell::total(1)) && !lit(ReturnsCalendarCell::total(2)));
        assert!(Span::Years(1, 2).lights(cell(2, 7)));
    }
}

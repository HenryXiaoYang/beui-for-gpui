use gpui::SharedString;
use jiff::civil::Date;

/// Everything a [`DateRangePicker`](super::DateRangePicker) says by itself, in single words in
/// braces where it puts something in. The dates and names in it come from
/// [`format`](super::DateRangePicker::format).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DateRangePickerLabels {
    /// Names the calendar and the trigger.
    pub label: SharedString,
    pub placeholder: SharedString,
    pub trigger_label: SharedString,
    pub select_end: SharedString,
    pub start_date: SharedString,
    pub end_date: SharedString,
    pub select_date: SharedString,
    pub choose_month: SharedString,
    pub choose_year: SharedString,
    pub previous_month: SharedString,
    pub next_month: SharedString,
    pub previous_year: SharedString,
    pub next_year: SharedString,
    pub previous_years: SharedString,
    pub next_years: SharedString,
    pub month_choices: SharedString,
    pub year_choices: SharedString,
    pub help: SharedString,
    pub day_selected: SharedString,
    pub days_selected: SharedString,
    pub choose_start_date: SharedString,
    pub choose_end_date: SharedString,
    pub clear: SharedString,
    pub clear_label: SharedString,
    pub start_selected: SharedString,
    pub range_unavailable: SharedString,
    pub range_selected: SharedString,
    pub cleared: SharedString,
    pub preset_selected: SharedString,
    /// These take the place of the others when it picks a single date.
    pub single_label: SharedString,
    pub single_summary_label: SharedString,
    pub single_placeholder: SharedString,
    pub single_selected: SharedString,
    pub single_clear_label: SharedString,
    pub single_cleared: SharedString,
}

impl Default for DateRangePickerLabels {
    fn default() -> Self {
        Self {
            label: "Choose a date range".into(),
            placeholder: "Select dates".into(),
            trigger_label: "{label}: {summary}".into(),
            select_end: "Select end".into(),
            start_date: "Start date".into(),
            end_date: "End date".into(),
            select_date: "Select date".into(),
            choose_month: "Choose month".into(),
            choose_year: "Choose year".into(),
            previous_month: "Previous month".into(),
            next_month: "Next month".into(),
            previous_year: "Previous year".into(),
            next_year: "Next year".into(),
            previous_years: "Previous years".into(),
            next_years: "Next years".into(),
            month_choices: "Choose a month in {year}".into(),
            year_choices: "Choose a year from {start} to {end}".into(),
            help: "Use arrow keys to navigate dates, Home and End for the week, Page Up and Page \
                   Down for months, Shift with Page Up or Page Down for years. Enter or Space \
                   selects a date. Use the month and year buttons to jump directly. In the month \
                   or year choices, use arrow keys to move and Escape to return."
                .into(),
            day_selected: "{count} day selected".into(),
            days_selected: "{count} days selected".into(),
            choose_start_date: "Choose a start date".into(),
            choose_end_date: "Choose an end date".into(),
            clear: "Clear".into(),
            clear_label: "Clear date range".into(),
            start_selected: "Start date {date}. Choose an end date.".into(),
            range_unavailable: "This range includes unavailable dates. Choose another end date."
                .into(),
            range_selected: "{from} to {to} selected.".into(),
            cleared: "Date range cleared.".into(),
            preset_selected: "{name} selected.".into(),
            single_label: "Choose a date".into(),
            single_summary_label: "Date".into(),
            single_placeholder: "Select a date".into(),
            single_selected: "{date} selected.".into(),
            single_clear_label: "Clear date".into(),
            single_cleared: "Date cleared.".into(),
        }
    }
}

/// Puts `values` in the places of `label` that have their names.
pub(super) fn fill(label: &SharedString, values: &[(&str, &str)]) -> SharedString {
    let mut filled = String::with_capacity(label.len());
    let mut rest = label.as_ref();
    while let Some((before, after)) = rest.split_once('{') {
        filled.push_str(before);
        let known = after.split_once('}').and_then(|(name, after)| {
            let (_, value) = values.iter().find(|(known, _)| *known == name)?;
            Some((value, after))
        });
        rest = match known {
            Some((value, after)) => {
                filled.push_str(value);
                after
            }
            None => {
                filled.push('{');
                after
            }
        };
    }
    filled.push_str(rest);
    filled.into()
}

/// What of a date a [`DateRangePicker`](super::DateRangePicker) writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateStyle {
    /// "March 2026"
    MonthYear,
    /// "March"
    Month,
    /// "Mar"
    ShortMonth,
    /// "Tuesday, March 3, 2026", for assistive technology.
    Full,
    /// "Mar 3, 2026"
    Short,
    /// "Mar 3", for the start of a range that ends in the same year.
    ShortNoYear,
    /// "Tuesday", for assistive technology.
    Weekday,
    /// "Tue"
    ShortWeekday,
}

impl DateStyle {
    /// `date` in American English.
    pub fn format(self, date: Date) -> SharedString {
        let format = match self {
            Self::MonthYear => "%B %-Y",
            Self::Month => "%B",
            Self::ShortMonth => "%b",
            Self::Full => "%A, %B %-d, %-Y",
            Self::Short => "%b %-d, %-Y",
            Self::ShortNoYear => "%b %-d",
            Self::Weekday => "%A",
            Self::ShortWeekday => "%a",
        };
        date.strftime(format).to_string().into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn dates_are_written_as_in_american_english() {
        let day = date(2026, 3, 3);
        let written = |style: DateStyle| style.format(day).to_string();
        assert_eq!(written(DateStyle::MonthYear), "March 2026");
        assert_eq!(written(DateStyle::Full), "Tuesday, March 3, 2026");
        assert_eq!(written(DateStyle::Short), "Mar 3, 2026");
        assert_eq!(written(DateStyle::ShortNoYear), "Mar 3");
        assert_eq!(written(DateStyle::ShortWeekday), "Tue");
    }

    #[test]
    fn labels_are_filled_once() {
        let filled = fill(
            &"{name} to {to} {x} {".into(),
            &[("name", "{to}"), ("to", "B")],
        );
        assert_eq!(filled, "{to} to B {x} {");
    }
}

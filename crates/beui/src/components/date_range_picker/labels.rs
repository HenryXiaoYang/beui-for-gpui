use gpui::SharedString;
use jiff::civil::Date;

/// Everything a [`DateRangePicker`](super::DateRangePicker) says by itself, in single words in
/// braces where it puts something in. The dates and names in it come from
/// [`format`](super::DateRangePicker::format).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DateRangePickerLabels {
    /// Names the calendar and the trigger. "Choose a date range" by default.
    pub label: SharedString,
    /// In the trigger while no range is selected, "Select dates" by default.
    /// [`DateRangePickerTrigger::placeholder`](super::DateRangePickerTrigger::placeholder) wins
    /// over it.
    pub placeholder: SharedString,
    /// Name of the trigger for screen readers, "{label}: {summary}" by default. The summary is what
    /// the trigger shows.
    pub trigger_label: SharedString,
    /// In the trigger in place of the last date while only the first one is picked, "Select end" by
    /// default.
    pub select_end: SharedString,
    /// Heading of the first date in the summary above the calendar, "Start date" by default. It is
    /// written in capitals.
    pub start_date: SharedString,
    /// Heading of the last date in the summary above the calendar, "End date" by default. It is
    /// written in capitals.
    pub end_date: SharedString,
    /// In the summary in place of a date that isn't picked yet, "Select date" by default.
    pub select_date: SharedString,
    /// Name of the month above the dates for screen readers, which opens a list of months, "Choose
    /// month" by default.
    pub choose_month: SharedString,
    /// Name of the year above the dates for screen readers, which opens a list of years, "Choose
    /// year" by default.
    pub choose_year: SharedString,
    /// Name and tooltip of the left arrow while days show, "Previous month" by default.
    pub previous_month: SharedString,
    /// Name and tooltip of the right arrow while days show, "Next month" by default.
    pub next_month: SharedString,
    /// Name and tooltip of the left arrow while months show, "Previous year" by default.
    pub previous_year: SharedString,
    /// Name and tooltip of the right arrow while months show, "Next year" by default.
    pub next_year: SharedString,
    /// Name and tooltip of the left arrow while years show, "Previous years" by default.
    pub previous_years: SharedString,
    /// Name and tooltip of the right arrow while years show, "Next years" by default.
    pub next_years: SharedString,
    /// Name of the list of months for screen readers, "Choose a month in {year}" by default.
    pub month_choices: SharedString,
    /// Name of the list of years for screen readers, "Choose a year from {start} to {end}" by
    /// default.
    pub year_choices: SharedString,
    /// Read by screen readers with the dates, to explain the keys. The default goes through the
    /// arrow keys, Home, End, Page Up and Page Down.
    pub help: SharedString,
    /// Below the dates once the range is a single day, "{count} day selected" by default.
    pub day_selected: SharedString,
    /// Below the dates once the range has more days, "{count} days selected" by default.
    pub days_selected: SharedString,
    /// Below the dates while nothing is picked, "Choose a start date" by default.
    pub choose_start_date: SharedString,
    /// Below the dates while only the first date is picked, "Choose an end date" by default.
    pub choose_end_date: SharedString,
    /// On the button below the dates that selects nothing, "Clear" by default. Also used when it
    /// picks a single date.
    pub clear: SharedString,
    /// Name of the clear button for screen readers, "Clear date range" by default.
    pub clear_label: SharedString,
    /// Read out by screen readers when a first date is picked, "Start date {date}. Choose an end
    /// date." by default.
    pub start_selected: SharedString,
    /// Read out by screen readers when the range would contain a disabled date, "This range
    /// includes unavailable dates. Choose another end date." by default. It isn't shown.
    pub range_unavailable: SharedString,
    /// Read out by screen readers when the last date is picked, "{from} to {to} selected." by
    /// default.
    pub range_selected: SharedString,
    /// Read out by screen readers when the selection is cleared, "Date range cleared." by default.
    pub cleared: SharedString,
    /// Read out by screen readers when a preset is picked, "{name} selected." by default. Also used
    /// when it picks a single date.
    pub preset_selected: SharedString,
    /// Names the calendar and the trigger when it picks a single date, "Choose a date" by default.
    /// The `single_` texts take the place of the others then.
    pub single_label: SharedString,
    /// Heading in the summary when it picks a single date, "Date" by default. It is written in
    /// capitals.
    pub single_summary_label: SharedString,
    /// In the trigger while no single date is picked, "Select a date" by default.
    pub single_placeholder: SharedString,
    /// Read out by screen readers when a single date is picked, "{date} selected." by default.
    pub single_selected: SharedString,
    /// Name of the clear button for screen readers when it picks a single date, "Clear date" by
    /// default.
    pub single_clear_label: SharedString,
    /// Read out by screen readers when a single date is cleared, "Date cleared." by default.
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

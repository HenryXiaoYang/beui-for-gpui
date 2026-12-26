use beui::{date_range_picker::*, prelude::*};
use jiff::{
    ToSpan as _,
    civil::{Weekday, date},
};

pub fn story(_: &mut Window, cx: &mut App) -> AnyElement {
    let today = beui::env::now(cx).date();
    let week = DateRange::new(today.saturating_sub(6.days()), today);
    let day = DateRangePicker::dropdown("day")
        .single(true)
        .default_value(DateRange::day(today))
        .max(today)
        .close_on_select(true);
    let period = DateRangePicker::new("period")
        .aria_label("Reporting period")
        .default_month(today)
        .default_value(week)
        .max(today)
        .trigger(|picker, _, _| DateRangePickerTrigger::new(picker))
        .content(|picker, _, _| {
            DateRangePickerCalendar::new(picker)
                .w_full()
                .rounded_none()
                .border_0()
                .child(DateRangePickerHeader::new(picker))
                .child(DateRangePickerGrid::new(picker))
                .child(
                    DateRangePickerFooter::new(picker).child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(DateRangePickerSelection::new(picker))
                            .child(DateRangePickerClear::new(picker)),
                    ),
                )
        });
    let preview = div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_center()
        .gap_3()
        .child(day)
        .child(period);
    let leap = DateRange::new(date(2028, 2, 28), date(2028, 3, 1));
    let new_year = DateRange::new(date(2026, 12, 31), date(2027, 1, 1));
    let inline = DateRangePicker::new("inline")
        .default_value(DateRange::new(date(2028, 2, 28), date(2028, 3, 2)))
        .date_disabled(|date| matches!(date.weekday(), Weekday::Saturday | Weekday::Sunday))
        .preset("Leap days", leap)
        .preset("New year", new_year)
        .preset("Closed", DateRange::new(date(2027, 1, 1), date(2027, 1, 4)));
    let disabled = DateRangePicker::new("disabled")
        .single(true)
        .disabled(true)
        .default_value(DateRange::day(date(2026, 12, 9)));
    div()
        .flex()
        .size_full()
        .child(
            div()
                .flex()
                .flex_none()
                .h_full()
                .w(px(800.))
                .items_center()
                .justify_center()
                .child(preview),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_4()
                .pt_2()
                .child(inline)
                .child(disabled),
        )
        .into_any_element()
}

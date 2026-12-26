use beui::{
    Transform,
    prelude::*,
    switch::Switch,
    wheel_picker::{WheelPicker, WheelPickerOption},
};
use gpui::{Entity, FontWeight};

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

fn days_in(month: usize, year: i32) -> usize {
    match month {
        1 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        1 => 28,
        3 | 5 | 8 | 10 => 30,
        _ => 31,
    }
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let mut state = |name: &'static str, value: &'static str| {
        window.use_keyed_state(name, cx, |_, _| SharedString::from(value))
    };
    let (month, year, day) = (
        state("month", "June"),
        state("year", "2004"),
        state("day", "9"),
    );
    let sound = window.use_keyed_state("sound", cx, |_, _| false);

    let month_index = MONTHS.iter().position(|m| *m == month.read(cx).as_ref());
    let day_count = days_in(
        month_index.unwrap_or(0),
        year.read(cx).parse().unwrap_or(2004),
    );
    // A short month can strand the day past the end; pull it back to the last valid one.
    if day
        .read(cx)
        .parse::<usize>()
        .is_ok_and(|day| day > day_count)
    {
        day.update(cx, |day, _| *day = day_count.to_string().into());
    }

    let sounding = *sound.read(cx);
    let wheel = |name: &'static str,
                 options: Vec<SharedString>,
                 value: &Entity<SharedString>,
                 width: f32,
                 cx: &App| {
        let picked = value.clone();
        WheelPicker::new(name, options)
            .value(value.read(cx).clone())
            .on_change(move |value, _, cx| {
                picked.update(cx, |picked, cx| {
                    *picked = value.clone();
                    cx.notify();
                })
            })
            .visible_count(7)
            .item_height(42.)
            .sound(sounding)
            .aria_label(name)
            .w(px(width))
            .border_0()
            .bg(gpui::transparent_black())
    };
    let numbers = |range: std::ops::Range<usize>| range.map(|n| n.to_string().into()).collect();
    let preview = div()
        .flex()
        .flex_col()
        .items_center()
        .gap_4()
        .child(
            div()
                .w_full()
                .text_center()
                .type_sm()
                .text_color(theme.muted_foreground)
                .child(
                    rich_text([
                        span("Born "),
                        span(format!(
                            "{} {}, {}",
                            month.read(cx),
                            day.read(cx),
                            year.read(cx)
                        ))
                        .weight(FontWeight::MEDIUM)
                        .color(theme.foreground),
                    ])
                    .tabular(),
                ),
        )
        .child(
            div()
                .flex()
                .gap_1()
                .rounded_3xl()
                .border_1()
                .border_color(theme.border)
                .bg(theme.background)
                .p_2()
                .child(wheel(
                    "Month",
                    MONTHS.map(Into::into).into(),
                    &month,
                    128.,
                    cx,
                ))
                .child(wheel("Day", numbers(1..day_count + 1), &day, 56., cx))
                .child(wheel("Year", numbers(1980..2040), &year, 80., cx)),
        )
        .child(
            effect(
                Switch::new("sound")
                    .checked(sounding)
                    .label("Tick sound")
                    .on_change(move |on, _, cx| sound.write(cx, on)),
            )
            .transform(Transform::new().scale(0.85))
            .origin(0., 0.5),
        );
    let cell = |width: f32| div().w(px(width)).flex().justify_center();
    let sizes: [WheelPickerOption; 3] = [
        "Small".into(),
        WheelPickerOption::new("m", "Medium"),
        "Large".into(),
    ];
    div()
        .flex()
        .items_center()
        .child(cell(420.).child(preview))
        .child(
            cell(120.).child(
                WheelPicker::new("size", sizes.clone())
                    .default_value("m")
                    .w_24(),
            ),
        )
        .child(
            cell(120.).child(
                WheelPicker::new("disabled", sizes)
                    .visible_count(3)
                    .item_height(30.)
                    .disabled(true)
                    .w_24(),
            ),
        )
        .into_any_element()
}

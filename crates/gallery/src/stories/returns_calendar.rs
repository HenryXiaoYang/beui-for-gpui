use beui::{
    prelude::*,
    returns_calendar::{ReturnsCalendar, ReturnsCalendarGrid, ReturnsCalendarTooltip},
};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    ReturnsCalendar::new("returns", returns())
        .child(ReturnsCalendarGrid::new().child(ReturnsCalendarTooltip::new()))
        .into_any_element()
}

/// Made-up figures, in which 2022 reads as a down year.
fn returns() -> Vec<(i32, Vec<f64>)> {
    let mut seed = 2021.;
    let mut random = move || {
        // As JavaScript has it, whose product of two numbers is a double.
        seed = ((seed * 1_103_515_245. + 12345.) as i64 & 0x7fff_ffff) as f64;
        seed / f64::from(0x7fff_ffff)
    };
    (2021..=2025)
        .map(|year| {
            let base = if year == 2022 { -1.6 } else { 0.9 };
            let month = |_| ((base + (random() - 0.5) * 12.) * 10. + 0.5).floor() / 10.;
            (year, (0..12).map(month).collect())
        })
        .collect()
}

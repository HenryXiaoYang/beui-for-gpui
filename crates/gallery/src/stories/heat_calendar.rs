use beui::{
    heat_calendar::{HeatCalendar, HeatCalendarGrid, HeatCalendarLegend, HeatCalendarTooltip},
    prelude::*,
};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    let values = (0..16).map(|week| (0..7).map(|day| demo_level(week, day)).collect());
    HeatCalendar::new("activity", values)
        .unit("commits")
        .weeks(16)
        .max_count(14.)
        .child(HeatCalendarGrid::new().child(HeatCalendarTooltip::new()))
        .child(HeatCalendarLegend::new())
        .into_any_element()
}

/// Weekends run quieter.
fn demo_level(week: u8, day: u8) -> f32 {
    let s = (f64::from(week) * 12.9898 + f64::from(day) * 78.233).sin() * 43758.5453;
    let r = s - s.floor();
    let level = if day >= 5 {
        (r - 0.55).max(0.) * 1.4
    } else {
        r
    };
    level as f32
}

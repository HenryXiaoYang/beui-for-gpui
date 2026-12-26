use beui::{
    dot_histogram::{DotHistogram, DotHistogramPoint},
    format::NumberFormat,
    prelude::*,
};
use jiff::civil::{Weekday, date};
use std::{cell::OnceCell, f64::consts::PI, rc::Rc};

pub fn story(window: &mut Window, _: &mut App) -> AnyElement {
    thread_local! {
        static DAYS: OnceCell<Rc<[DotHistogramPoint]>> = const { OnceCell::new() };
    }
    let days = DAYS.with(|days| days.get_or_init(demo_days).clone());
    let wide = window.viewport_size().width >= px(640.);
    div()
        .w_full()
        .max_w(px(576.))
        .min_w_0()
        .pt_2()
        // In beUI the hidden table's margin adds 16px here.
        .pb_6()
        .child(
            DotHistogram::new("moves", days)
                .title("A stock index, day by day")
                .aria_label("Daily index moves")
                .unit("days")
                .format_value(percent)
                .domain(-5., 5.)
                .plot_height(px(if wide { 288. } else { 256. })),
        )
        .into_any_element()
}

fn percent(value: f64) -> String {
    let format = NumberFormat::new().max_decimals(2).signed();
    format!("{}%", format.format(value))
}

/// One made-up daily move per weekday from 2000 to 2026, with calm and stormy years.
fn demo_days() -> Rc<[DotHistogramPoint]> {
    let mut random = seeded(7);
    let mut days = Vec::new();
    for day in date(2000, 1, 3).series(jiff::Span::new().days(1)) {
        if day > date(2026, 12, 18) {
            break;
        }
        if matches!(day.weekday(), Weekday::Saturday | Weekday::Sunday) {
            continue;
        }
        let first = match random() {
            0. => 1e-9,
            first => first,
        };
        let normal = (-2. * first.ln()).sqrt() * (2. * PI * random()).cos();
        let shock = if random() < 0.04 { 2.4 } else { 1. };
        let sigma = match day.year() {
            2000 => 1.3,
            2001 | 2011 => 1.4,
            2002 => 1.6,
            2003 | 2010 | 2018 => 1.1,
            2008 => 2.6,
            2009 => 1.7,
            2015 => 1.,
            2020 => 2.1,
            2022 => 1.5,
            _ => 0.8,
        };
        days.push(DotHistogramPoint::new(0.04 + normal * sigma * shock, day));
    }
    days.into()
}

fn seeded(seed: i32) -> impl FnMut() -> f64 {
    let mut state = seed;
    let shift = |value: i32, by: u32| ((value as u32) >> by) as i32;
    move || {
        state = state.wrapping_add(0x6d2b_79f5);
        let mut mix = (state ^ shift(state, 15)).wrapping_mul(1 | state);
        mix = mix.wrapping_add((mix ^ shift(mix, 7)).wrapping_mul(61 | mix)) ^ mix;
        f64::from((mix ^ shift(mix, 14)) as u32) / 4_294_967_296.
    }
}

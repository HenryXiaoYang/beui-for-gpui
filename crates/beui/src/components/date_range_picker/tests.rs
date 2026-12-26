use super::*;
use gpui::{
    Context, Global, KeyUpEvent, Keystroke, Modifiers, MouseButton, Render, TestAppContext,
    VisualTestContext,
};
use jiff::civil::date;
use std::time::Duration;

type Draw = fn(&mut Window, &mut App) -> AnyElement;

struct Stage(Draw);

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = (self.0)(window, cx);
        let page = div().size_full().items_start().flex().child(page);
        crate::interaction::browser_focus(page, window, cx)
    }
}

#[derive(Default)]
struct Log {
    lines: Vec<String>,
    picker: Option<DateRangePickerHandle>,
}

impl Global for Log {}

/// At `now`, with the calendar's corner in the window's: dates are 41px apart from 35 and rows
/// 36px from 109, or 44px below that in a dropdown.
fn stage<'a>(now: &str, draw: Draw, cx: &'a mut TestAppContext) -> &'a mut VisualTestContext {
    let now: jiff::Zoned = now.parse().expect("a time");
    cx.update(|cx| {
        crate::init(cx);
        crate::env::pin(1, now, cx);
        cx.set_global(Log::default());
    });
    let (_, cx) = cx.add_window_view(move |_, _| Stage(draw));
    cx.simulate_resize(size(px(640.), px(640.)));
    frames(cx, 2);
    cx
}

fn frames(cx: &mut VisualTestContext, count: usize) {
    for _ in 0..count {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn click(cx: &mut VisualTestContext, x: f32, y: f32) {
    let at = point(px(x), px(y));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    frames(cx, 1);
}

/// A date of the inline calendar without a summary.
fn click_day(cx: &mut VisualTestContext, week: usize, column: usize) {
    let (x, y) = (35.7 + 41.43 * column as f32, 107. + 36. * week as f32);
    click(cx, x, y);
}

fn keys(cx: &mut VisualTestContext, keys: &'static str) {
    for key in keys.split(' ') {
        cx.simulate_keystrokes(key);
        let keystroke = Keystroke::parse(key).expect("a key");
        cx.simulate_event(KeyUpEvent { keystroke });
        frames(cx, 1);
    }
}

fn lines(cx: &mut VisualTestContext) -> String {
    cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Log>().lines).join(" "))
}

fn picker(cx: &mut VisualTestContext) -> DateRangePickerHandle {
    cx.update(|_, cx| cx.global::<Log>().picker.clone().expect("a picker"))
}

fn log(range: Option<DateRange>, _: &mut Window, cx: &mut App) {
    let line = match range {
        Some(DateRange { from, to: Some(to) }) => format!("{from}..{to}"),
        Some(DateRange { from, to: None }) => format!("{from}.."),
        None => "none".into(),
    };
    cx.global_mut::<Log>().lines.push(line);
}

fn calendar(
    picker: &DateRangePickerHandle,
    _: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    cx.global_mut::<Log>().picker = Some(picker.clone());
    DateRangePickerCalendar::new(picker).show_summary(false)
}

fn inline() -> DateRangePicker {
    DateRangePicker::new("picker")
        .content(calendar)
        .on_change(log)
}

const DECEMBER: &str = "2026-12-25T09:41:00[UTC]";

#[gpui::test]
fn two_clicks_make_a_range_in_either_order(cx: &mut TestAppContext) {
    let cx = stage(DECEMBER, |_, _| inline().into_any_element(), cx);
    click_day(cx, 2, 1);
    click_day(cx, 1, 0);
    assert_eq!(lines(cx), "2026-12-14.. 2026-12-06..2026-12-14");
    // The next one starts afresh, and one day is a range too.
    click_day(cx, 1, 0);
    click_day(cx, 1, 0);
    assert_eq!(lines(cx), "2026-12-06.. 2026-12-06..2026-12-06");
    assert_eq!(picker(cx).value().and_then(|range| range.days()), Some(1));
}

#[gpui::test]
fn a_range_goes_over_the_end_of_the_year_by_keyboard(cx: &mut TestAppContext) {
    let cx = stage(
        "2026-12-31T23:59:00[UTC]",
        |_, _| inline().auto_focus(true).into_any_element(),
        cx,
    );
    keys(cx, "enter right right");
    assert_eq!(picker(cx).month(), date(2027, 1, 1));
    keys(cx, "enter");
    assert_eq!(lines(cx), "2026-12-31.. 2026-12-31..2027-01-02");
    // 30 January goes to the leap day.
    keys(cx, "shift-pagedown down down down down pagedown");
    keys(cx, "enter");
    assert_eq!(lines(cx), "2028-02-29..");
}

#[gpui::test]
fn the_calendar_starts_on_the_day_it_is_here(cx: &mut TestAppContext) {
    // It is still the day before in New York, on the night its clocks change.
    for (now, today) in [
        (
            "2026-03-08T00:30:00-05:00[America/New_York]",
            date(2026, 3, 8),
        ),
        (
            "2026-03-08T03:00:00-04:00[America/New_York]",
            date(2026, 3, 8),
        ),
        (
            "2026-11-01T01:30:00-05:00[America/New_York]",
            date(2026, 11, 1),
        ),
        (
            "2026-10-24T23:30:00-03:00[America/Sao_Paulo]",
            date(2026, 10, 24),
        ),
    ] {
        let cx = stage(now, |_, _| inline().auto_focus(true).into_any_element(), cx);
        assert_eq!(picker(cx).picker.today, today);
        keys(cx, "enter right enter");
        let next = today.tomorrow().expect("a day");
        assert_eq!(lines(cx), format!("{today}.. {today}..{next}"));
    }
}

#[gpui::test]
fn today_changes_at_midnight_while_it_is_open(cx: &mut TestAppContext) {
    // The clocks change in this night, so the day has 25 hours.
    let now = "2026-10-31T23:58:30-04:00[America/New_York]";
    let cx = stage(now, |_, _| inline().into_any_element(), cx);
    assert_eq!(picker(cx).picker.today, date(2026, 10, 31));
    cx.executor().advance_clock(Duration::from_secs(120));
    frames(cx, 1);
    assert_eq!(picker(cx).picker.today, date(2026, 11, 1));
    // What is shown stays.
    assert_eq!(picker(cx).month(), date(2026, 10, 1));
}

#[gpui::test]
fn a_range_can_be_longer_than_a_year(cx: &mut TestAppContext) {
    let draw: Draw = |_, _| {
        inline()
            .date_disabled(|date| date == jiff::civil::date(2029, 1, 1))
            .into_any_element()
    };
    let cx = stage(DECEMBER, draw, cx);
    let handle = picker(cx);
    let select = |cx: &mut VisualTestContext, day: Date| {
        cx.update(|window, cx| handle.select(day, window, cx));
        frames(cx, 1);
    };
    select(cx, date(2026, 2, 28));
    select(cx, date(2029, 1, 2));
    assert_eq!(lines(cx), "2026-02-28..", "New Year 2029 is closed");
    select(cx, date(2028, 12, 31));
    assert_eq!(lines(cx), "2026-02-28..2028-12-31");
    assert_eq!(
        picker(cx).value().and_then(|range| range.days()),
        Some(1038)
    );
}

#[gpui::test]
fn with_every_day_closed_it_can_still_be_browsed(cx: &mut TestAppContext) {
    let draw: Draw = |_, _| {
        inline()
            .date_disabled(|_| true)
            .auto_focus(true)
            .into_any_element()
    };
    let cx = stage(DECEMBER, draw, cx);
    click_day(cx, 2, 1);
    keys(cx, "enter down right home");
    assert_eq!(lines(cx), "");
    let handle = picker(cx);
    cx.update(|window, cx| handle.next(window, cx));
    frames(cx, 1);
    assert_eq!(picker(cx).month(), date(2027, 1, 1));
}

#[gpui::test]
fn a_disabled_trigger_does_not_open_it(cx: &mut TestAppContext) {
    let draw: Draw = |_, _| {
        DateRangePicker::new("picker")
            .trigger(|picker, _, _| DateRangePickerTrigger::new(picker).disabled(true))
            .on_open_change(|_, _, cx| cx.global_mut::<Log>().lines.push("open".into()))
            .into_any_element()
    };
    let cx = stage(DECEMBER, draw, cx);
    click(cx, 40., 20.);
    keys(cx, "enter space");
    assert_eq!(lines(cx), "");
}

#[gpui::test]
fn it_speaks_another_language(cx: &mut TestAppContext) {
    let draw: Draw = |_, _| {
        inline()
            .format(|date, style| match style {
                DateStyle::Month | DateStyle::ShortMonth => format!("{}月", date.month()).into(),
                DateStyle::MonthYear => format!("{}年{}月", date.year(), date.month()).into(),
                _ => format!("{date}").into(),
            })
            .into_any_element()
    };
    let cx = stage(DECEMBER, draw, cx);
    cx.simulate_accessibility_activation();
    cx.update(|window, _| window.refresh());
    frames(cx, 1);
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("a tree");
    for seen in ["2026年12月", "2026-12-25"] {
        assert!(tree.contains(seen), "{seen}");
    }
    assert!(!tree.contains("December"));
}

#[gpui::test]
fn closed_days_cannot_be_picked_or_spanned(cx: &mut TestAppContext) {
    let draw: Draw = |_, _| {
        inline()
            .max(date(2026, 12, 25))
            .date_disabled(|date| date.day() == 9)
            .into_any_element()
    };
    let cx = stage(DECEMBER, draw, cx);
    click_day(cx, 1, 3);
    click_day(cx, 3, 6);
    assert_eq!(lines(cx), "");
    click_day(cx, 1, 1);
    click_day(cx, 1, 5);
    assert_eq!(lines(cx), "2026-12-07..", "the 9th is in between");
    click_day(cx, 1, 2);
    assert_eq!(lines(cx), "2026-12-07..2026-12-08");
    assert!(!picker(cx).has_next() && picker(cx).has_previous());
}

#[gpui::test]
fn the_week_can_start_on_monday(cx: &mut TestAppContext) {
    let draw: Draw = |_, _| {
        inline()
            .single(true)
            .first_day_of_week(Weekday::Monday)
            .into_any_element()
    };
    let cx = stage(DECEMBER, draw, cx);
    // 1 December 2026 is a Tuesday.
    click_day(cx, 0, 1);
    keys(cx, "end enter home enter");
    let picked = "2026-12-01..2026-12-01 2026-12-06..2026-12-06 2026-11-30..2026-11-30";
    assert_eq!(lines(cx), picked);
}

#[gpui::test]
fn a_controlled_value_only_changes_with_its_owner(cx: &mut TestAppContext) {
    let draw: Draw = |_, _| {
        inline()
            // The wrong way round, as an app might have stored it.
            .value(Some(DateRange {
                from: date(2026, 12, 4),
                to: Some(date(2026, 12, 2)),
            }))
            .into_any_element()
    };
    let cx = stage(DECEMBER, draw, cx);
    let value = Some(DateRange::new(date(2026, 12, 2), date(2026, 12, 4)));
    assert_eq!(picker(cx).value(), value);
    click_day(cx, 2, 1);
    assert_eq!(lines(cx), "2026-12-14..");
    assert_eq!(picker(cx).value(), value);
}

#[gpui::test]
fn choices_take_the_focus_and_give_it_back(cx: &mut TestAppContext) {
    let draw: Draw = |_, _| inline().auto_focus(true).into_any_element();
    let cx = stage(DECEMBER, draw, cx);
    let choose = |cx: &mut VisualTestContext, year: bool| {
        let picker = picker(cx);
        cx.update(|window, cx| match year {
            true => picker.choose_year(window, cx),
            false => picker.choose_month(window, cx),
        });
        frames(cx, 2);
    };
    choose(cx, false);
    keys(cx, "left left enter");
    assert_eq!(picker(cx).month(), date(2026, 10, 1));
    choose(cx, true);
    assert_eq!(picker(cx).view(), DateRangePickerView::Years);
    keys(cx, "escape");
    assert_eq!(picker(cx).view(), DateRangePickerView::Days);
    let year = picker(cx).picker.focus.year.clone();
    assert!(cx.update(|window, _| year.is_focused(window)));
}

fn dropdown(_: &mut Window, _: &mut App) -> AnyElement {
    DateRangePicker::dropdown("picker")
        .content(calendar)
        .on_change(log)
        .on_open_change(|open, _, cx| {
            let line = if open { "open" } else { "close" };
            cx.global_mut::<Log>().lines.push(line.into());
        })
        .close_on_select(true)
        .into_any_element()
}

#[gpui::test]
fn a_dropdown_closes_when_the_range_is_whole(cx: &mut TestAppContext) {
    let cx = stage(DECEMBER, dropdown, cx);
    keys(cx, "tab enter");
    frames(cx, 30);
    keys(cx, "enter left enter");
    assert_eq!(lines(cx), "open 2026-12-25.. 2026-12-24..2026-12-25 close");
    frames(cx, 30);
    // Focus is back on the trigger. Months are left before the popover is.
    keys(cx, "enter");
    frames(cx, 30);
    let handle = picker(cx);
    cx.update(|window, cx| handle.choose_month(window, cx));
    frames(cx, 2);
    keys(cx, "escape");
    assert_eq!(lines(cx), "open");
    assert_eq!(picker(cx).view(), DateRangePickerView::Days);
    keys(cx, "escape");
    assert_eq!(lines(cx), "close");
}

#[gpui::test]
fn it_survives_the_ends_of_the_calendar(cx: &mut TestAppContext) {
    for month in [date(0, 1, 1), date(9999, 12, 31)] {
        let draw: Draw = if month.year() == 0 {
            |_, _| {
                let first = inline().default_month(date(0, 1, 1));
                first.auto_focus(true).into_any_element()
            }
        } else {
            |_, _| {
                let last = inline().default_month(date(9999, 12, 31));
                last.auto_focus(true).into_any_element()
            }
        };
        let cx = stage(DECEMBER, draw, cx);
        keys(
            cx,
            "up left pageup shift-pageup down right end pagedown shift-pagedown home",
        );
        let picker = picker(cx);
        cx.update(|window, cx| {
            for _ in 0..3 {
                picker.previous(window, cx);
                picker.next(window, cx);
                picker.choose_year(window, cx);
            }
        });
        frames(cx, 2);
    }
}

use super::*;
use gpui::{Context, Global, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext};
use jiff::civil::time;
use std::time::Duration;

fn range(start: i8, end: i8) -> TimeRange {
    TimeRange::new(time(start, 0, 0, 0), time(end, 0, 0, 0))
}

fn week(monday: impl IntoIterator<Item = TimeRange>) -> WeekAvailability {
    let mut week = WeekAvailability::closed();
    week[Weekday::Monday] = DayAvailability::open(monday);
    week
}

#[test]
fn ranges_keep_their_keys_when_the_app_changes_the_week() {
    let (a, b, c, d) = (range(1, 2), range(3, 4), range(5, 6), range(7, 8));
    let mut drawn = Week::new(&week([a, b, c]));
    assert_eq!(drawn.days[0].keys, [0, 1, 2]);
    drawn.follow(&week([a, c]));
    assert_eq!(drawn.days[0].keys, [0, 2]);
    drawn.follow(&week([d, a, c]));
    assert_eq!(drawn.days[0].keys, [3, 0, 2]);
    // An edit and one more at the end.
    drawn.follow(&week([d, b, c, a]));
    assert_eq!(drawn.days[0].keys, [3, 0, 2, 4]);
    drawn.follow(&week([]));
    assert!(drawn.days[0].keys.is_empty());
    drawn.follow(&week([a, a, a]));
    assert_eq!(drawn.days[0].keys, [5, 6, 7]);
}

#[test]
fn the_range_that_was_removed_goes_even_among_equal_ones() {
    let same = range(9, 10);
    let mut drawn = Week::new(&week([same, same, same]));
    drawn.change(Weekday::Monday, &Change::Remove(1), &[]);
    assert_eq!(drawn.days[0].keys, [0, 2]);
    // The app agrees.
    let value = drawn.value();
    drawn.follow(&value);
    assert_eq!(drawn.days[0].keys, [0, 2]);
}

#[test]
fn copied_hours_are_new_ranges() {
    let mut drawn = Week::new(&week([range(9, 10), range(11, 12)]));
    let targets = vec![Weekday::Sunday, Weekday::Tuesday];
    drawn.change(Weekday::Monday, &Change::Copy(targets), &[]);
    let value = drawn.value();
    assert_eq!(value[Weekday::Sunday], value[Weekday::Monday]);
    assert_eq!(value[Weekday::Tuesday], value[Weekday::Monday]);
    assert!(!value[Weekday::Wednesday].enabled);
    assert_eq!(drawn.days[6].keys, [2, 3]);
    assert_eq!(drawn.days[1].keys, [4, 5]);
}

#[derive(Default)]
struct Log(Vec<WeekAvailability>);

impl Global for Log {}

struct Stage(fn(AvailabilityScheduler) -> AvailabilityScheduler);

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let scheduler = AvailabilityScheduler::new("hours")
            .on_change(|week, _, cx| cx.global_mut::<Log>().0.push(week.clone()));
        let page = div().size_full().child((self.0)(scheduler));
        crate::interaction::browser_focus(page, window, cx)
    }
}

fn stage(
    change: fn(AvailabilityScheduler) -> AvailabilityScheduler,
    cx: &mut TestAppContext,
) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Log::default());
    });
    let (_, cx) = cx.add_window_view(move |_, _| Stage(change));
    cx.simulate_resize(size(px(700.), px(700.)));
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
    frames(cx, 2);
}

fn last(cx: &mut VisualTestContext) -> Option<WeekAvailability> {
    cx.update(|_, cx| cx.global::<Log>().0.last().cloned())
}

/// Monday's buttons.
const ADD: (f32, f32) = (524., 34.);
const REMOVE: (f32, f32) = (472., 36.);

#[gpui::test]
fn hours_are_added_and_removed(cx: &mut TestAppContext) {
    let cx = stage(|scheduler| scheduler, cx);
    // Also faster than the rows get out of the way.
    for _ in 0..3 {
        click(cx, ADD.0, ADD.1);
    }
    let monday = last(cx).expect("a change")[Weekday::Monday].clone();
    let expected = [range(9, 17), range(18, 19), range(20, 21), range(22, 23)];
    assert_eq!(monday, DayAvailability::open(expected));
    frames(cx, 40);
    for _ in 0..4 {
        click(cx, REMOVE.0, REMOVE.1);
        frames(cx, 40);
    }
    let monday = last(cx).expect("a change")[Weekday::Monday].clone();
    assert_eq!(monday, DayAvailability::closed());
    // The switch brings it back with hours.
    click(cx, 24., 34.);
    let monday = last(cx).expect("a change")[Weekday::Monday].clone();
    assert_eq!(monday, DayAvailability::open([range(9, 17)]));
}

#[gpui::test]
fn a_controlled_week_stays_as_its_owner_has_it(cx: &mut TestAppContext) {
    let cx = stage(|scheduler| scheduler.value(WeekAvailability::default()), cx);
    click(cx, REMOVE.0, REMOVE.1);
    assert!(!last(cx).expect("a change")[Weekday::Monday].enabled);
    click(cx, ADD.0, ADD.1);
    let monday = last(cx).expect("a change")[Weekday::Monday].clone();
    assert_eq!(monday.ranges, [range(9, 17), range(18, 19)]);
}

#[gpui::test]
fn one_list_of_times_is_open_at_a_time(cx: &mut TestAppContext) {
    let cx = stage(|scheduler| scheduler, cx);
    click(cx, 226., 36.);
    frames(cx, 40);
    // 8:30 AM is above 9:00 AM, which the list opens at.
    cx.simulate_keystrokes("up enter");
    frames(cx, 40);
    let monday = last(cx).expect("a change")[Weekday::Monday].clone();
    let early = TimeRange::new(time(8, 30, 0, 0), time(17, 0, 0, 0));
    assert_eq!(monday, DayAvailability::open([early]));
}

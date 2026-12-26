use super::*;
use gpui::{Context, Global, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext};
use std::time::Duration;

#[test]
fn limits_leave_room_to_pull() {
    let limits = Limits::new(10., 0., 500.);
    assert_eq!((limits.threshold, limits.max, limits.hold), (24., 48., 24.));
    let limits = Limits::new(76., 132., 68.);
    assert_eq!(limits.resist(-5.), 0.);
    assert!(limits.resist(1e6) <= 132.);
    // What a browser shows for a pull of 40 pixels.
    assert!((limits.resist(40.) - 34.5079).abs() < 1e-3);
}

#[test]
fn interpolation_stops_at_its_ends() {
    let points = [(0., 0.68), (0.55, 1.1), (1., 0.92)];
    let at = |x| interpolate(&points, x);
    assert_eq!((at(-1.), at(0.), at(0.55), at(2.)), (0.68, 0.68, 1.1, 0.92));
    assert!((at(0.775) - 1.01).abs() < 1e-5);
}

/// Values that `motion` 12 gave the character's orbit in Chrome, when a refresh ended just after
/// the loop had started over.
#[test]
fn springs_start_at_the_speed_of_what_they_follow() {
    let mut orbit = Value::new(0.);
    orbit.set(359.997, 0.);
    orbit.set(0.0339, 0.016);
    orbit.go(-35., motion::SPRING_SWAP, 0.016);
    for (frame, expected) in [(1, -234.536), (4, -255.759), (8, -98.987)] {
        assert!(orbit.step(0.016 * f64::from(frame + 1)));
        assert!((orbit.now - expected).abs() < 0.1, "{}", orbit.now);
    }
    assert!(!orbit.step(3.));
    assert_eq!(orbit.now, -35.);

    // At rest for a while.
    orbit.set(0., 4.);
    orbit.go(100., motion::SPRING_PANEL, 4.1);
    assert_eq!(orbit.velocity(4.1), 0.);
}

#[derive(Default)]
struct Log {
    refreshes: usize,
    refreshing: bool,
    disabled: bool,
    gone: bool,
    /// How long a refresh takes.
    ms: u64,
    finished: usize,
    /// The top of the content.
    top: f32,
}

impl Global for Log {}

struct Page;

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let log = cx.global::<Log>();
        let feed = PullToRefresh::new("feed")
            .h(px(200.))
            .refreshing(log.refreshing)
            .disabled(log.disabled)
            .on_refresh(|_, cx| {
                let log = cx.global_mut::<Log>();
                log.refreshes += 1;
                let time = Duration::from_millis(log.ms);
                if time.is_zero() {
                    return Task::ready(());
                }
                cx.spawn(async move |cx| {
                    cx.background_executor().timer(time).await;
                    cx.update(|cx| cx.global_mut::<Log>().finished += 1);
                })
            })
            .child(
                gpui::canvas(
                    |bounds, _, cx| cx.global_mut::<Log>().top = bounds.origin.y.into(),
                    |_, _, _, _| {},
                )
                .h(px(1000.)),
            );
        div().size_full().when(!log.gone, |this| this.child(feed))
    }
}

fn open(ms: u64, cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Log {
            ms,
            ..Log::default()
        });
    });
    let (_, cx) = cx.add_window_view(|_, _| Page);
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

fn log<R>(cx: &mut VisualTestContext, read: impl FnOnce(&mut Log) -> R) -> R {
    cx.update(|_, cx| {
        let result = read(cx.global_mut::<Log>());
        cx.refresh_windows();
        result
    })
}

fn pull(cx: &mut VisualTestContext, dx: f32, dy: f32) {
    let start = point(px(50.), px(20.));
    cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::default());
    let to = start + point(px(dx), px(dy));
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
    frames(cx, 5);
}

fn let_go(cx: &mut VisualTestContext) {
    // Far outside of the element and the window.
    let at = point(px(-500.), px(5000.));
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
}

#[gpui::test]
fn a_long_pull_refreshes_once(cx: &mut TestAppContext) {
    let cx = open(500, cx);
    pull(cx, 0., 130.);
    let limits = Limits::new(76., 132., 68.);
    assert_eq!(log(cx, |log| log.top), px_round(limits.resist(130.)));
    let_go(cx);
    frames(cx, 25);
    assert_eq!(log(cx, |log| (log.refreshes, log.top)), (1, 68.));
    // Pulling again changes nothing until it is done.
    pull(cx, 0., 130.);
    assert_eq!(log(cx, |log| log.top), 68.);
    let_go(cx);
    frames(cx, 60);
    assert_eq!(log(cx, |log| (log.refreshes, log.finished)), (1, 1));
    assert_eq!(log(cx, |log| log.top), 0.);
}

/// GPUI places boxes on device pixels, of which there are two to a pixel in tests.
fn px_round(y: f32) -> f32 {
    (y * 2.).round() / 2.
}

#[gpui::test]
fn other_presses_do_not(cx: &mut TestAppContext) {
    let cx = open(500, cx);
    pull(cx, 0., 100.);
    assert!(log(cx, |log| log.top) > 50.);
    let_go(cx);
    frames(cx, 60);
    // Mostly sideways, and upwards.
    for (dx, dy) in [(300., 200.), (0., -100.)] {
        pull(cx, dx, dy);
        assert_eq!(log(cx, |log| log.top), 0.);
        let_go(cx);
    }
    log(cx, |log| log.disabled = true);
    pull(cx, 0., 300.);
    assert_eq!(log(cx, |log| log.top), 0.);
    let_go(cx);
    log(cx, |log| log.disabled = false);
    // Away from the top it only scrolls.
    let at = point(px(50.), px(20.));
    let delta = gpui::ScrollDelta::Pixels(point(px(0.), px(-40.)));
    cx.simulate_event(gpui::ScrollEvent {
        position: at,
        delta,
        ..Default::default()
    });
    frames(cx, 2);
    pull(cx, 0., 300.);
    assert_eq!(log(cx, |log| log.top), -40.);
    let_go(cx);
    frames(cx, 60);
    assert_eq!(log(cx, |log| log.refreshes), 0);
}

#[gpui::test]
fn a_refresh_can_be_over_at_once(cx: &mut TestAppContext) {
    let cx = open(0, cx);
    for count in 1..3 {
        pull(cx, 0., 200.);
        let_go(cx);
        frames(cx, 60);
        assert_eq!(log(cx, |log| (log.refreshes, log.top)), (count, 0.));
    }
}

#[gpui::test]
fn shows_a_refresh_from_elsewhere(cx: &mut TestAppContext) {
    let cx = open(500, cx);
    log(cx, |log| log.refreshing = true);
    frames(cx, 60);
    assert_eq!(log(cx, |log| log.top), 68.);
    log(cx, |log| log.refreshing = false);
    frames(cx, 60);
    assert_eq!(log(cx, |log| log.top), 0.);
    // One that starts while the content is held, and goes on after it.
    pull(cx, 0., 130.);
    log(cx, |log| log.refreshing = true);
    frames(cx, 60);
    let_go(cx);
    frames(cx, 60);
    assert_eq!(log(cx, |log| (log.refreshes, log.top)), (0, 68.));
}

#[gpui::test]
fn goes_away_with_its_refresh(cx: &mut TestAppContext) {
    let cx = open(500, cx);
    pull(cx, 0., 130.);
    let_go(cx);
    frames(cx, 5);
    log(cx, |log| log.gone = true);
    frames(cx, 60);
    assert_eq!(log(cx, |log| (log.refreshes, log.finished)), (1, 0));
}

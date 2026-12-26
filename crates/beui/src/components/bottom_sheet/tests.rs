use super::*;
use gpui::{Context, Global, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext};
use std::time::Duration;

#[derive(Default)]
struct Log {
    open: bool,
    closes: usize,
    auto: bool,
    /// Where the content starts, which is a fixed distance below the sheet's top edge.
    top: f32,
}

impl Global for Log {}

struct Page;

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(
            BottomSheet::new("sheet")
                .open(cx.global::<Log>().open)
                .on_open_change(|open, _, cx| {
                    let log = cx.global_mut::<Log>();
                    log.open = open;
                    log.closes += 1;
                    cx.refresh_windows();
                })
                .snap_points(if cx.global::<Log>().auto {
                    vec![SnapPoint::Auto]
                } else {
                    [0.25, 0.5, 0.75].map(SnapPoint::Fraction).to_vec()
                })
                .child(
                    gpui::canvas(
                        |bounds, _, cx| {
                            cx.global_mut::<Log>().top = bounds.origin.y.into();
                        },
                        |_, _, _, _| {},
                    )
                    .size_4(),
                ),
        )
    }
}

/// An open sheet, the middle of its handle, and the height of the window.
fn open(cx: &mut TestAppContext) -> (&mut VisualTestContext, f32, f32) {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Log {
            open: true,
            ..Log::default()
        });
    });
    let (_, cx) = cx.add_window_view(|_, _| Page);
    frames(cx, 60);
    let view = cx.update(|window, _| window.viewport_size());
    (cx, f32::from(view.width) / 2., view.height.into())
}

fn frames(cx: &mut VisualTestContext, count: usize) {
    for _ in 0..count {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn top(cx: &mut VisualTestContext) -> f32 {
    cx.update(|_, cx| cx.global::<Log>().top)
}

fn is_open(cx: &mut VisualTestContext) -> bool {
    cx.update(|_, cx| cx.global::<Log>().open)
}

/// Drags the handle by `distance` in `steps` frames, rests for `hold` more, and lets go.
fn drag(cx: &mut VisualTestContext, x: f32, distance: f32, steps: usize, hold: usize) {
    // The content starts 8 pixels under the handle's box, which is 14 tall.
    let y = top(cx) - 15.;
    let none = Modifiers::default();
    cx.simulate_mouse_down(point(px(x), px(y)), MouseButton::Left, none);
    let mut at = y;
    for _ in 0..steps {
        at += distance / steps as f32;
        cx.simulate_mouse_move(point(px(x), px(at)), MouseButton::Left, none);
        frames(cx, 1);
    }
    frames(cx, hold);
    cx.simulate_mouse_up(point(px(x), px(at)), MouseButton::Left, none);
}

/// A sheet that keeps itself whether it is open.
struct OnItsOwn;

impl Render for OnItsOwn {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sheet = BottomSheet::new("sheet")
            .snap_points([0.25])
            .on_open_change(|open, _, cx| cx.global_mut::<Log>().open = open)
            .trigger(|sheet, _, _| {
                let sheet = sheet.clone();
                let trigger = div().id("trigger").size_10();
                trigger.on_click(move |_, window, cx| sheet.toggle(window, cx))
            })
            .content(|_, _, _| {
                let place = |bounds: gpui::Bounds<Pixels>, _: &mut Window, cx: &mut App| {
                    cx.global_mut::<Log>().top = bounds.origin.y.into();
                };
                gpui::canvas(place, |_, _, _, _| {}).size_4()
            });
        div().size_full().child(sheet)
    }
}

#[gpui::test]
fn it_needs_no_state_in_the_app(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Log::default());
    });
    let (_, cx) = cx.add_window_view(|_, _| OnItsOwn);
    let x = cx.update(|window, _| f32::from(window.viewport_size().width) / 2.);
    for _ in 0..2 {
        cx.simulate_click(point(px(5.), px(5.)), Modifiers::default());
        frames(cx, 60);
        assert!(is_open(cx));
        drag(cx, x, 300., 3, 0);
        frames(cx, 60);
        assert!(!is_open(cx));
    }
}

#[gpui::test]
fn drags_move_between_snap_points(cx: &mut TestAppContext) {
    let (cx, x, height) = open(cx);
    let low = top(cx);
    drag(cx, x, -100., 30, 10);
    frames(cx, 90);
    assert!((low - top(cx) - height / 4.).abs() < 1., "one step up");
    // A drag that leaves the window still ends where it is let go.
    drag(cx, x, -5000., 30, 10);
    frames(cx, 90);
    assert!((low - top(cx) - height / 2.).abs() < 1., "to the top");
    drag(cx, x, 100., 30, 10);
    frames(cx, 90);
    assert!((low - top(cx) - height / 4.).abs() < 1., "one step down");
    assert!(is_open(cx));
}

#[gpui::test]
fn follows_with_resistance_and_springs_back(cx: &mut TestAppContext) {
    let (cx, x, _) = open(cx);
    let rest = top(cx);
    let none = Modifiers::default();
    let at = |dy: f32| point(px(x), px(rest - 15. + dy));
    cx.simulate_mouse_down(at(0.), MouseButton::Left, none);
    cx.simulate_mouse_move(at(2.), MouseButton::Left, none);
    frames(cx, 1);
    assert_eq!(top(cx), rest, "too short to be a drag");
    cx.simulate_mouse_move(at(50.), MouseButton::Left, none);
    frames(cx, 1);
    assert_eq!(top(cx), rest + 20.);
    cx.simulate_mouse_move(at(-50.), MouseButton::Left, none);
    frames(cx, 10);
    assert_eq!(top(cx), rest - 1.);
    cx.simulate_mouse_move(at(50.), MouseButton::Left, none);
    frames(cx, 10);
    cx.simulate_mouse_up(at(50.), MouseButton::Left, none);
    frames(cx, 5);
    let halfway = top(cx);
    assert!(rest < halfway && halfway < rest + 20.);
    frames(cx, 90);
    assert_eq!(top(cx), rest);
}

#[gpui::test]
fn a_fling_dismisses_once(cx: &mut TestAppContext) {
    let (cx, x, _) = open(cx);
    drag(cx, x, 90., 5, 0);
    frames(cx, 2);
    assert!(!is_open(cx));
    // The sheet is still leaving, and no longer to be grabbed.
    drag(cx, x, 90., 5, 0);
    frames(cx, 60);
    assert_eq!(cx.update(|_, cx| cx.global::<Log>().closes), 1);
    // The same distance at rest is not a fling.
    cx.update(|_, cx| {
        cx.global_mut::<Log>().open = true;
        cx.refresh_windows();
    });
    frames(cx, 60);
    drag(cx, x, 90., 5, 10);
    frames(cx, 60);
    assert!(is_open(cx));
}

#[gpui::test]
fn grabbed_on_its_way_in(cx: &mut TestAppContext) {
    let (cx, x, _) = open(cx);
    let rest = top(cx);
    cx.simulate_keystrokes("escape");
    frames(cx, 60);
    cx.update(|_, cx| {
        cx.global_mut::<Log>().open = true;
        cx.refresh_windows();
    });
    frames(cx, 12);
    let (y, none) = (top(cx), Modifiers::default());
    assert!(y > rest + 5.);
    let at = point(px(x), px(y - 15.));
    cx.simulate_mouse_down(at, MouseButton::Left, none);
    frames(cx, 10);
    assert_eq!(top(cx), y, "held still");
    cx.simulate_mouse_up(at, MouseButton::Left, none);
    frames(cx, 90);
    assert_eq!(top(cx), rest, "goes on when let go");
}

#[gpui::test]
fn as_tall_as_its_content(cx: &mut TestAppContext) {
    let (cx, _, height) = open(cx);
    cx.simulate_keystrokes("escape");
    frames(cx, 60);
    cx.update(|_, cx| {
        let log = cx.global_mut::<Log>();
        (log.auto, log.open) = (true, true);
        cx.refresh_windows();
    });
    frames(cx, 1);
    assert!(top(cx) >= height, "starts below the window");
    frames(cx, 60);
    // The content, the padding under it, and the border.
    assert_eq!(top(cx), height - 16. - 24. - 1.);
}

#[test]
fn slow_drags_go_to_the_nearest_snap_point() {
    let slow = |snap, offset| release(snap, 2, offset, 0., 120.);
    assert_eq!(slow(1, 80.), Some(1));
    assert_eq!(slow(1, 81.), Some(0));
    assert_eq!(slow(1, -81.), Some(2));
    assert_eq!(slow(2, -300.), Some(2));
    assert_eq!(slow(0, 81.), Some(0));
    assert_eq!(slow(0, 121.), None);
    // Past the threshold a higher sheet steps down first, until the drag is long enough.
    assert_eq!(slow(1, 121.), Some(0));
    assert_eq!(slow(1, 192.), None);
}

#[test]
fn flings_decide_by_speed() {
    let fling = |snap, velocity| release(snap, 2, 0., velocity, 120.);
    assert_eq!(fling(1, -501.), Some(2));
    assert_eq!(fling(2, -501.), Some(2));
    assert_eq!(fling(0, 600.), Some(0));
    assert_eq!(fling(0, 601.), None);
    assert_eq!(fling(2, 601.), Some(1));
    assert_eq!(fling(2, 800.), None);
}

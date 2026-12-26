use super::{row::Settle, *};
use gpui::{Context, Global, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext};
use std::time::Duration;

const REACH: Reach = Reach {
    left: 112.,
    right: 112.,
    threshold: 34.,
};
const LEFT: Option<SwipeSide> = Some(SwipeSide::Left);
const RIGHT: Option<SwipeSide> = Some(SwipeSide::Right);

#[test]
fn a_closed_row_opens_by_distance_or_speed() {
    for (sign, side) in [(1., LEFT), (-1., RIGHT)] {
        let release = |x: f32, velocity: f32| REACH.release(None, x * sign, velocity * sign);
        assert_eq!(release(51., 0.), None);
        assert_eq!(release(52., 0.), side);
        assert_eq!(release(14., 721.), None);
        assert_eq!(release(15., 720.), None);
        assert_eq!(release(15., 721.), side);
        assert_eq!(release(52., -5000.), side);
    }
    let narrow = Reach {
        left: 56.,
        right: 0.,
        ..REACH
    };
    assert_eq!(narrow.release(None, 34., 0.), None);
    assert_eq!(narrow.release(None, 35., 0.), LEFT);
    assert_eq!(narrow.release(None, -35., -5000.), None);
}

#[test]
fn an_open_row_closes_by_distance_or_speed() {
    for (sign, side) in [(1., LEFT), (-1., RIGHT)] {
        let release = |x: f32, velocity: f32| REACH.release(side, x * sign, velocity * sign);
        assert_eq!(release(81., 0.), side);
        assert_eq!(release(80., 0.), None);
        assert_eq!(release(112., -320.), side);
        assert_eq!(release(112., -321.), None);
    }
}

#[test]
fn settling_starts_at_the_given_speed_and_ends_at_rest() {
    let settle = Settle {
        from: 60.,
        to: 112.,
        velocity: 900.,
        since: 1.,
    };
    assert_eq!(settle.at(1.), Some(60.));
    let speed = (settle.at(1.001).unwrap() - 60.) / 0.001;
    assert!((speed - 900.).abs() < 20., "started at {speed}");
    assert!(settle.at(1.05).unwrap() < 112.);
    assert_eq!(settle.at(1.5), None);
    // Fast and close to the end, it passes it before it comes back.
    let flick = Settle {
        from: 104.,
        velocity: 1500.,
        ..settle
    };
    let path = (0..).map_while(|ms| flick.at(1. + f64::from(ms) * 0.001));
    assert!(path.fold(0., f32::max) > 114.);
}

#[derive(Default)]
struct Log {
    value: Option<Option<SwipeOpen>>,
    changes: Vec<Option<SwipeOpen>>,
    actions: Vec<SwipeActionEvent>,
    disabled: bool,
    /// The left edges of the rows' contents.
    x: [f32; 2],
}

impl Global for Log {}

struct Page;

impl Render for Page {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let log = cx.global::<Log>();
        let action = |id: &'static str| SwipeAction::new(id, id, lucide::CHECK);
        let list = SwipeableList::new("list")
            .items((0..2).map(|nth| {
                SwipeItem::new(format!("{nth}"))
                    .title("Title")
                    .content(
                        gpui::canvas(
                            move |bounds, _, cx| {
                                cx.global_mut::<Log>().x[nth] = f32::from(bounds.origin.x) - 17.;
                            },
                            |_, _, _, _| {},
                        )
                        .size_4(),
                    )
                    .left_actions([action("a"), action("b")])
                    .right_actions([action("c"), action("d")])
                    .disabled(log.disabled)
            }))
            .on_change(|value, _, cx| cx.global_mut::<Log>().changes.push(value.clone()))
            .on_action(|event, _, cx| cx.global_mut::<Log>().actions.push(event.clone()));
        let list = match &log.value {
            Some(value) => list.value(value.clone()),
            None => list,
        };
        let root = div().size_full().child(div().w(px(400.)).child(list));
        crate::interaction::browser_focus(root, window, cx)
    }
}

/// Two rows, 400 wide and 72 tall, at 0 and at 80.
fn open(cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Log::default());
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

fn press(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_mouse_move(point(px(x), px(y)), None, Modifiers::default());
    cx.simulate_mouse_down(point(px(x), px(y)), MouseButton::Left, Modifiers::default());
}

fn release(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_mouse_up(point(px(x), px(y)), MouseButton::Left, Modifiers::default());
}

/// Drags the row at `y` by `distance`, and rests before letting go.
fn swipe(cx: &mut VisualTestContext, y: f32, distance: f32) {
    press(cx, 200., y);
    let to = point(px(200. + distance), px(y));
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
    frames(cx, 10);
    release(cx, 200. + distance, y);
    frames(cx, 60);
}

fn log<R>(cx: &mut VisualTestContext, read: impl FnOnce(&mut Log) -> R) -> R {
    cx.update(|_, cx| {
        let result = read(cx.global_mut::<Log>());
        cx.refresh_windows();
        result
    })
}

fn at(item: &str, side: SwipeSide) -> Option<SwipeOpen> {
    let item = SharedString::from(item.to_string());
    Some(SwipeOpen { item, side })
}

#[gpui::test]
fn one_row_is_open_at_a_time(cx: &mut TestAppContext) {
    let cx = open(cx);
    swipe(cx, 30., -20.);
    assert_eq!(log(cx, |log| (log.x, log.changes.len())), ([0., 0.], 0));
    swipe(cx, 30., -60.);
    assert_eq!(log(cx, |log| log.x), [-112., 0.]);
    swipe(cx, 110., 60.);
    assert_eq!(log(cx, |log| log.x), [0., 112.]);
    swipe(cx, 110., -60.);
    assert_eq!(log(cx, |log| log.x), [0., 0.]);
    let expected = [
        at("0", SwipeSide::Right),
        None,
        at("1", SwipeSide::Left),
        None,
    ];
    assert_eq!(log(cx, |log| log.changes.clone()), expected);
}

#[gpui::test]
fn gives_way_a_little_past_the_end(cx: &mut TestAppContext) {
    let cx = open(cx);
    press(cx, 200., 30.);
    let to = point(px(412.), px(5000.));
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
    frames(cx, 1);
    assert_eq!(log(cx, |log| log.x[0]), 116.);
}

#[gpui::test]
fn actions_run_once_and_only_where_they_show(cx: &mut TestAppContext) {
    let cx = open(cx);
    swipe(cx, 30., 60.);
    for _ in 0..3 {
        // The first press starts the row closing over its actions.
        press(cx, 84., 30.);
        release(cx, 84., 30.);
        frames(cx, 1);
    }
    let pressed = SwipeActionEvent {
        item: "0".into(),
        action: "b".into(),
        side: SwipeSide::Left,
    };
    assert_eq!(log(cx, |log| log.actions.clone()), [pressed]);
    frames(cx, 60);
    assert_eq!(log(cx, |log| log.x[0]), 0.);

    // A row on its way open still covers its actions.
    press(cx, 200., 30.);
    let to = point(px(255.), px(30.));
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
    frames(cx, 10);
    release(cx, 255., 30.);
    frames(cx, 2);
    press(cx, 100., 30.);
    release(cx, 100., 30.);
    assert_eq!(log(cx, |log| log.actions.len()), 1);
    // The press stopped it, and letting go sent it on.
    frames(cx, 60);
    assert_eq!(log(cx, |log| log.x[0]), 112.);
}

/// Tab, then Enter, which clicks as it comes up.
fn enter_next(cx: &mut VisualTestContext) {
    cx.simulate_keystrokes("tab enter");
    let keystroke = gpui::Keystroke::parse("enter").expect("a key");
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
}

#[gpui::test]
fn the_keyboard_does_what_a_swipe_does(cx: &mut TestAppContext) {
    let cx = open(cx);
    cx.simulate_keystrokes("tab left");
    frames(cx, 60);
    assert_eq!(log(cx, |log| log.x), [-112., 0.]);
    // Focus is on the first action. Tab goes to the second.
    enter_next(cx);
    frames(cx, 60);
    assert_eq!(log(cx, |log| log.actions[0].action.clone()), "d");
    assert_eq!(log(cx, |log| log.x), [0., 0.]);
    // Back on the row's own button.
    cx.simulate_keystrokes("right");
    frames(cx, 60);
    assert_eq!(log(cx, |log| log.x), [112., 0.]);
    cx.simulate_keystrokes("escape");
    frames(cx, 60);
    assert_eq!(log(cx, |log| log.x), [0., 0.]);
    enter_next(cx);
    frames(cx, 60);
    assert_eq!(log(cx, |log| log.x), [0., -112.]);
}

#[gpui::test]
fn controlled(cx: &mut TestAppContext) {
    let cx = open(cx);
    log(cx, |log| log.value = Some(at("1", SwipeSide::Left)));
    frames(cx, 60);
    assert_eq!(log(cx, |log| log.x), [0., 112.]);
    // The caller keeps it open.
    swipe(cx, 110., -100.);
    assert_eq!(log(cx, |log| log.changes.clone()), [None]);
    assert_eq!(log(cx, |log| log.x), [0., 112.]);
}

#[gpui::test]
fn disabled_rows_stay(cx: &mut TestAppContext) {
    let cx = open(cx);
    // Disabled while it is being dragged.
    press(cx, 200., 30.);
    let to = point(px(260.), px(30.));
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
    frames(cx, 2);
    log(cx, |log| log.disabled = true);
    frames(cx, 60);
    release(cx, 260., 30.);
    assert_eq!(log(cx, |log| log.x), [0., 0.]);
    swipe(cx, 30., 100.);
    cx.simulate_keystrokes("tab left");
    frames(cx, 60);
    assert_eq!(log(cx, |log| log.x), [0., 0.]);
}

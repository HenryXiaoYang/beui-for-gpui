use super::*;
use crate::shared::casino::testing::*;
use gpui::{TestAppContext, VisualTestContext};
use std::cell::Cell;

fn game() -> Crash {
    Crash::new("crash")
        .on_start(|_, _, cx| log(cx, "start"))
        .on_cash_out(|at, _, cx| log(cx, format!("out {at}")))
        .on_crash(|at, cashed, _, cx| log(cx, format!("crash {at} {cashed:?}")))
}

fn at(point: f64) -> Crash {
    game().get_crash_point(move |_, _| Task::ready(Ok(point)))
}

/// From the sound over the targets.
const PLAY: &str = "tab tab tab enter";

#[gpui::test]
fn a_round_is_played_by_keyboard(cx: &mut TestAppContext) {
    let cx = stage(|| at(1.5).into_any_element(), cx);
    keys(cx, PLAY);
    // The same press again doesn't cash out.
    keys(cx, "enter space");
    assert_eq!(lines(cx), "start");
    seconds(cx, 1.);
    keys(cx, "enter");
    let out = lines(cx);
    assert!(out.starts_with("out 1.1"), "{out}");
    // Nor does a cash out skip or start another round.
    keys(cx, "enter space");
    seconds(cx, 0.5);
    keys(cx, "enter");
    seconds(cx, 0.9);
    let crash = lines(cx);
    assert!(crash.starts_with("crash 1.5 Some(1.1"), "{crash}");
    // Its ticket goes with Escape, and the focus stays on the button.
    seconds(cx, 1.);
    assert!(tree(cx).contains("Group \"Round result\""));
    keys(cx, "escape");
    seconds(cx, 0.5);
    let after = tree(cx);
    assert!(!after.contains("Group"), "{after}");
    assert!(after.contains("Button \"Play again\" focused"), "{after}");
    keys(cx, "enter");
    assert_eq!(lines(cx), "start");
}

#[gpui::test]
fn escape_closes_the_menu_before_the_ticket(cx: &mut TestAppContext) {
    let cx = stage(|| at(1.).into_any_element(), cx);
    keys(cx, PLAY);
    seconds(cx, 1.5);
    assert_eq!(lines(cx), "start, crash 1 None");
    keys(cx, "shift-tab enter");
    seconds(cx, 0.5);
    assert!(tree(cx).contains("ListBox"));
    keys(cx, "escape");
    seconds(cx, 0.5);
    let open = tree(cx);
    assert!(
        !open.contains("ListBox") && open.contains("Group"),
        "{open}"
    );
    keys(cx, "escape");
    seconds(cx, 0.5);
    assert!(!tree(cx).contains("Group"));
}

#[gpui::test]
fn crash_points_at_the_limits(cx: &mut TestAppContext) {
    thread_local!(static POINT: Cell<f64> = const { Cell::new(0.) });
    for (point, ends) in [
        (0., "1"),
        (-3., "1"),
        (f64::NAN, "1"),
        (f64::INFINITY, "1"),
        (1.009, "1"),
    ] {
        POINT.set(point);
        let cx = stage(|| at(POINT.get()).into_any_element(), cx);
        keys(cx, PLAY);
        seconds(cx, 0.1);
        assert_eq!(lines(cx), format!("start, crash {ends} None"), "{point}");
    }
    // Far away, and skipped to.
    POINT.set(1e300);
    let cx = stage(
        || at(POINT.get()).auto_cash_out(Some(0.5)).into_any_element(),
        cx,
    );
    keys(cx, PLAY);
    seconds(cx, 0.5);
    keys(cx, "enter");
    seconds(cx, 1.);
    let lines = lines(cx);
    assert!(
        lines.starts_with("start, out 1.01, crash 1000000"),
        "{lines}"
    );
    assert!(tree(cx).contains("=\"1.01×\""));
}

#[gpui::test]
fn requests_fail_or_never_answer(cx: &mut TestAppContext) {
    let cx = stage(
        || {
            game()
                .get_crash_point(|_, cx| later(1., failure(), cx))
                .into_any_element()
        },
        cx,
    );
    keys(cx, PLAY);
    seconds(cx, 0.6);
    assert!(tree(cx).contains("Button \"Starting…\" disabled busy focused"));
    keys(cx, "enter");
    seconds(cx, 0.6);
    let failed = tree(cx);
    assert!(failed.contains("Button \"Start\" focused"), "{failed}");
    assert!(
        failed.contains("=\"The round couldn't start. Try again.\" polite"),
        "{failed}"
    );
    assert_eq!(lines(cx), "start");

    let cx = stage(
        || game().get_crash_point(|_, cx| never(cx)).into_any_element(),
        cx,
    );
    keys(cx, PLAY);
    seconds(cx, 5.);
    assert_eq!(lines(cx), "start");
    change(cx, |log| log.gone = true);
    assert_eq!(lines(cx), "let go");
}

#[gpui::test]
fn a_game_that_goes_in_flight_says_nothing(cx: &mut TestAppContext) {
    let cx = stage(|| at(1.2).into_any_element(), cx);
    keys(cx, PLAY);
    seconds(cx, 0.5);
    change(cx, |log| log.gone = true);
    seconds(cx, 3.);
    change(cx, |log| log.gone = false);
    seconds(cx, 3.);
    assert_eq!(lines(cx), "start");
}

thread_local!(static ROUND: Cell<Option<Option<CrashReveal>>> = const { Cell::new(Some(None)) });

fn live() -> AnyElement {
    let mut game = game().on_start(|round, _, cx| {
        log(cx, "start");
        // For another round, which means nothing.
        let other = CrashReveal {
            round: round + 1,
            value: 1.,
        };
        ROUND.set(Some(Some(other)));
    });
    game.0.crash_at = ROUND.get();
    game.into_any_element()
}

fn reveal(value: f64, cx: &mut VisualTestContext) {
    let round = ROUND.get().flatten().unwrap().round - 1;
    ROUND.set(Some(Some(CrashReveal { round, value })));
    change(cx, |_| {});
}

#[gpui::test]
fn a_server_ends_a_live_round(cx: &mut TestAppContext) {
    ROUND.set(Some(None));
    let cx = stage(live, cx);
    keys(cx, PLAY);
    seconds(cx, 3.);
    keys(cx, "enter");
    seconds(cx, 0.5);
    // It isn't paid before the server says so.
    assert_eq!(lines(cx), "start");
    assert!(tree(cx).contains("busy focused"));
    reveal(1.2, cx);
    assert_eq!(lines(cx), "crash 1.2 None");
    seconds(cx, 0.5);
    keys(cx, "enter");
    seconds(cx, 1.5);
    keys(cx, "enter");
    reveal(1.9, cx);
    seconds(cx, 1.);
    let lines = lines(cx);
    assert!(
        lines.starts_with("start, out 1.") && lines.contains("crash 1.9 Some(1."),
        "{lines}"
    );
}

#[gpui::test]
fn what_a_screen_reader_finds(cx: &mut TestAppContext) {
    let cx = stage(|| at(1.).into_any_element(), cx);
    keys(cx, PLAY);
    seconds(cx, 3.);
    let expected = r#"Region "Crash"
  Label ="Crashed at 1.00×. The round is lost." polite
  List "Recent crashes"
    ListItem "1.00×"
  Button "Sound" off
  Label ="CRASHED"
  Label ="1.00×"
  Label ="You were still in"
  Button "Hide result and show the flight"
  Group "Round result"
    Label ="CRASHED"
    Label ="1.00×"
    Label ="Crashed at"
    Label ="1.00×"
    Label ="Flight"
    Label ="0.0s"
    Label ="Auto target"
    Label ="Off"
  Button "Auto" ="Off" opens listbox collapsed
  Button "Play again" focused
"#;
    assert_eq!(tree(cx), expected);
}

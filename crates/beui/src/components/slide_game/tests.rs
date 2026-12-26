use super::*;
use crate::shared::casino::testing::*;
use gpui::TestAppContext;

fn game() -> SlideGame {
    SlideGame::new("slide")
        .duration(Duration::from_secs(1))
        .on_result(|result, target, bet, _, cx| log(cx, format!("{result} {target} {bet}")))
        .on_bet_change(|bet, _, cx| log(cx, format!("bet {bet}")))
}

/// From the bet over its two buttons and the targets.
const PLAY: &str = "tab tab tab tab tab enter";

#[gpui::test]
fn a_round_reports_what_the_app_decided(cx: &mut TestAppContext) {
    let cx = stage(
        || {
            game()
                .get_result(|_, cx| {
                    log(cx, "asked");
                    Task::ready(Ok(2.519))
                })
                .into_any_element()
        },
        cx,
    );
    keys(cx, PLAY);
    // Presses while it slides do nothing, nor right after it.
    keys(cx, "enter space enter");
    assert_eq!(lines(cx), "asked");
    seconds(cx, 1.4);
    assert_eq!(lines(cx), "2.51 2 1");
    keys(cx, "enter");
    assert_eq!(lines(cx), "");
    seconds(cx, 0.5);
    keys(cx, "enter");
    seconds(cx, 1.5);
    assert_eq!(lines(cx), "asked, 2.51 2 1");
}

#[gpui::test]
fn a_late_answer_starts_the_reel_and_a_failure_does_not(cx: &mut TestAppContext) {
    let cx = stage(
        || {
            game()
                .get_result(|_, cx| later(2., Ok(1.2), cx))
                .into_any_element()
        },
        cx,
    );
    keys(cx, PLAY);
    seconds(cx, 1.);
    let waiting = tree(cx);
    assert!(
        waiting.contains("Button \"Starting…\" disabled busy focused"),
        "{waiting}"
    );
    seconds(cx, 1.5);
    assert!(tree(cx).contains("Button \"Sliding…\" disabled busy focused"));
    seconds(cx, 1.);
    assert_eq!(lines(cx), "1.2 2 1");

    let cx = stage(
        || {
            game()
                .get_result(|_, cx| later(0.5, failure(), cx))
                .into_any_element()
        },
        cx,
    );
    keys(cx, PLAY);
    seconds(cx, 0.6);
    let failed = tree(cx);
    assert!(failed.contains("Button \"Slide\" focused"), "{failed}");
    assert!(
        failed.contains("=\"Couldn't start the round. Try again.\" polite"),
        "{failed}"
    );
    assert_eq!(lines(cx), "");
}

#[gpui::test]
fn a_game_that_goes_lets_go_of_its_request(cx: &mut TestAppContext) {
    let cx = stage(
        || game().get_result(|_, cx| never(cx)).into_any_element(),
        cx,
    );
    keys(cx, PLAY);
    seconds(cx, 5.);
    assert_eq!(lines(cx), "");
    change(cx, |log| log.gone = true);
    assert_eq!(lines(cx), "let go");
    // And one that slides says nothing any more.
    let cx = stage(
        || {
            game()
                .get_result(|_, _| Task::ready(Ok(3.)))
                .into_any_element()
        },
        cx,
    );
    keys(cx, PLAY);
    seconds(cx, 0.5);
    change(cx, |log| log.gone = true);
    seconds(cx, 2.);
    change(cx, |log| log.gone = false);
    seconds(cx, 2.);
    assert_eq!(lines(cx), "");
}

#[gpui::test]
fn bets_stay_in_their_limits(cx: &mut TestAppContext) {
    let cx = stage(|| game().default_bet(900_000_000.).into_any_element(), cx);
    keys(cx, "tab tab tab enter enter");
    assert_eq!(lines(cx), "bet 1000000000, bet 1000000000");
    let cx = stage(|| game().default_bet(0.01).into_any_element(), cx);
    keys(cx, "tab tab enter");
    assert_eq!(lines(cx), "bet 0.01");
    for bet in [0., -5., f64::NAN, f64::INFINITY] {
        thread_local!(static BET: std::cell::Cell<f64> = const { std::cell::Cell::new(0.) });
        BET.set(bet);
        let cx = stage(|| game().bet(BET.get()).into_any_element(), cx);
        let tree = tree(cx);
        assert!(
            tree.contains("Button \"Enter a bet\" disabled\n"),
            "{bet} {tree}"
        );
        assert!(tree.contains("invalid"), "{bet} {tree}");
        keys(cx, PLAY);
        seconds(cx, 2.);
        assert_eq!(lines(cx), "");
    }
}

#[gpui::test]
fn what_a_screen_reader_finds(cx: &mut TestAppContext) {
    let cx = stage(
        || {
            game()
                .get_result(|_, _| Task::ready(Ok(3.)))
                .into_any_element()
        },
        cx,
    );
    keys(cx, PLAY);
    seconds(cx, 2.);
    let expected = r#"Region "Slide"
  Label ="Landed on 3.00×. Win, target 2×." polite
  TextInput "Bet amount" ="1"
  Button "Halve bet"
  Button "Double bet"
  Button "Target" ="2×" opens listbox collapsed
  Label ="Win chance"
  Label ="49.50%"
  Label ="Profit on win"
  Label ="$1.00"
  Button "Slide again" focused
  List "Recent slides"
    ListItem "3.00×"
  Button "Sound" off
  Label ="WON · BEAT 2×"
"#;
    assert_eq!(tree(cx), expected);
}

use super::*;
use crate::shared::casino::testing::*;
use gpui::TestAppContext;

fn game() -> Mines {
    Mines::new("mines")
        .size(3)
        .default_mines(2)
        .on_reveal(|tile, found, at, _, cx| log(cx, format!("{tile} {found:?} {at:.2}")))
        .on_cash_out(|at, gems, _, cx| log(cx, format!("out {at:.2} {gems}")))
}

/// Mines in the corners at the top.
fn placed() -> Mines {
    game().get_mines(|count, _, cx| {
        log(cx, format!("place {count}"));
        Task::ready(Ok(vec![0, 2]))
    })
}

/// Past the two buttons of the stepper and the tiles.
const START: &str = "tab tab tab tab enter";

#[gpui::test]
fn the_app_places_the_mines(cx: &mut TestAppContext) {
    let cx = stage(|| placed().into_any_element(), cx);
    keys(cx, START);
    // The first press finds the gem between them, and the second nothing.
    keys(cx, "shift-tab right enter enter down space");
    assert_eq!(lines(cx), "place 2, 1 Gem 1.29, 4 Gem 1.71");
    // Cashing out is over at once, and takes the focus with it to the next round.
    keys(cx, "tab enter");
    assert_eq!(lines(cx), "out 1.71 2");
    seconds(cx, 1.5);
    let expected = r#"Region "Mines"
  Label ="Cashed out at 1.71×." polite
  Group "Mine count. Current value: 2 mines"
    Button "Decrease value"
    Label ="2 mines" polite
    Button "Increase value"
  Label ="1.71×"
  Label ="Multiplier"
  Group "Tiles"
    Button "Row 1, column 1, mine, not picked" disabled
    Button "Row 1, column 2, gem, pick 1" disabled
    Button "Row 1, column 3, mine, not picked" disabled
    Button "Row 2, column 1, gem, not picked" disabled
    Button "Row 2, column 2, gem, pick 2" disabled
    Button "Row 2, column 3, gem, not picked" disabled
    Button "Row 3, column 1, gem, not picked" disabled
    Button "Row 3, column 2, gem, not picked" disabled
    Button "Row 3, column 3, gem, not picked" disabled
  Button "Hide result and show the board"
  Group "Round result"
    Label ="CASHED OUT"
    Label ="1.71×"
    Label ="Gems"
    Label ="2 of 7"
    Label ="Mines"
    Label ="2"
    Label ="Odds beaten"
    Label ="1 in 1.71"
  Button "Play again" focused
  Button "Sound" off
"#;
    assert_eq!(tree(cx), expected);
    keys(cx, "escape");
    seconds(cx, 0.5);
    assert!(!tree(cx).contains("Round result"));
}

#[gpui::test]
fn a_mine_ends_it_and_the_focus_goes_to_the_button(cx: &mut TestAppContext) {
    let cx = stage(|| placed().into_any_element(), cx);
    keys(cx, START);
    keys(cx, "shift-tab end enter left enter");
    assert_eq!(lines(cx), "place 2, 2 Mine 0.00");
    seconds(cx, 1.);
    let lost = tree(cx);
    assert!(lost.contains("Button \"Play again\" focused"), "{lost}");
    assert!(lost.contains("Label =\"MINE HIT\""), "{lost}");
    // Finding every gem pays by itself.
    keys(
        cx,
        "enter shift-tab enter down enter left enter right right enter",
    );
    keys(cx, "down enter left enter left enter enter");
    let won = lines(cx);
    assert!(won.starts_with("place 2, 1 Gem 1.29"), "{won}");
    assert!(won.ends_with("6 Gem 36.00, out 36.00 7"), "{won}");
}

#[gpui::test]
fn a_board_that_does_not_come(cx: &mut TestAppContext) {
    let cx = stage(
        || {
            game()
                .get_mines(|_, _, cx| later(1., failure(), cx))
                .into_any_element()
        },
        cx,
    );
    keys(cx, START);
    seconds(cx, 0.5);
    let waiting = tree(cx);
    assert!(
        waiting.contains("Button \"Start\" disabled busy focused"),
        "{waiting}"
    );
    assert!(
        waiting.contains("Button \"Increase value\" disabled"),
        "{waiting}"
    );
    keys(cx, "enter shift-tab enter");
    seconds(cx, 0.6);
    let failed = tree(cx);
    assert!(
        failed.contains("=\"The round couldn't start. Try again.\" polite"),
        "{failed}"
    );
    assert!(failed.contains("Button \"Start\"\n"), "{failed}");
    assert_eq!(lines(cx), "");

    // One without a mine is none.
    let cx = stage(
        || {
            game()
                .get_mines(|_, _, _| Task::ready(Ok(vec![9, 100])))
                .into_any_element()
        },
        cx,
    );
    keys(cx, START);
    assert!(tree(cx).contains("couldn't start"));

    let cx = stage(
        || game().get_mines(|_, _, cx| never(cx)).into_any_element(),
        cx,
    );
    keys(cx, START);
    seconds(cx, 3.);
    assert_eq!(lines(cx), "");
    change(cx, |log| log.gone = true);
    assert_eq!(lines(cx), "let go");
}

#[gpui::test]
fn the_board_changes_in_a_round(cx: &mut TestAppContext) {
    thread_local!(static SIZE: std::cell::Cell<usize> = const { std::cell::Cell::new(3) });
    SIZE.set(3);
    let cx = stage(
        || {
            Mines::new("mines")
                .size(SIZE.get())
                .mines(7)
                .into_any_element()
        },
        cx,
    );
    keys(cx, START);
    assert!(tree(cx).contains("Round started with 7 mines."));
    SIZE.set(0);
    change(cx, |_| {});
    let small = tree(cx);
    assert!(small.contains("Button \"Start\" focused"), "{small}");
    assert!(small.contains("Current value: 3 mines"), "{small}");
    assert_eq!(small.matches("hidden").count(), 4);
    // It is taken away as the result is about to open.
    keys(cx, "enter shift-tab enter");
    change(cx, |log| log.gone = true);
    seconds(cx, 1.);
    change(cx, |log| (log.gone, log.width) = (false, px(200.)));
    // With as many mines as can be, the stepper has one button less.
    keys(cx, "tab tab tab enter shift-tab enter");
    seconds(cx, 2.);
    assert!(tree(cx).contains("Round result"));
}

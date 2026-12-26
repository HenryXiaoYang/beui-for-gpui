use super::*;
use gpui::{Context, Global, KeyUpEvent, Keystroke, Render, TestAppContext, VisualTestContext};
use std::time::Duration;

struct Rounds(usize);

impl Global for Rounds {}

struct Stage;

impl Render for Stage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count = cx.global::<Rounds>().0;
        let rounds: Vec<_> = (0..count)
            .map(|round| {
                let side = |name: String| MatchSide::new(Team::new(name)).score(1);
                let games = (0..1 << (count - 1 - round)).map(|at| {
                    let id = format!("{round}-{at}");
                    let (home, away) = (side(format!("H{id}")), side(format!("A{id}")));
                    Match::new(id, home, away).winner(Winner::Home)
                });
                Round::new(format!("Round {round}"), games)
            })
            .collect();
        div()
            .size_full()
            .child(KnockoutBracket::new("bracket").rounds(rounds.clone()))
            .child(KnockoutWheel::new("wheel").rounds(rounds))
    }
}

fn pass(cx: &mut VisualTestContext, frames: usize) {
    for _ in 0..frames {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| {
            window.refresh();
            window.simulate_next_frame(cx);
        });
        cx.run_until_parked();
    }
}

fn reads(cx: &mut VisualTestContext, what: &str) -> bool {
    let tree = cx.update(|window, _| window.debug_a11y_tree_json());
    tree.unwrap().contains(what)
}

fn enter(cx: &mut VisualTestContext) {
    let keystroke = Keystroke::parse("enter").unwrap();
    cx.simulate_keystrokes("enter");
    cx.simulate_event(KeyUpEvent { keystroke });
    pass(cx, 5);
}

#[gpui::test]
fn pages_by_keyboard_and_survives_other_rounds(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Rounds(3));
    });
    let (_, cx) = cx.add_window_view(|_, _| Stage);
    cx.simulate_accessibility_activation();
    pass(cx, 5);
    let (all, last) = (
        "Showing Round 0, Round 1, and Round 2",
        "Showing Round 1 and Round 2",
    );
    assert!(reads(cx, last));
    // The wheel tells every result.
    assert!(reads(cx, "H0-3 v A0-3 · 1–1"));
    cx.update(|window, cx| window.focus_next(cx));
    enter(cx);
    assert!(reads(cx, all));
    // That button is gone, and focus on the other one.
    enter(cx);
    assert!(reads(cx, last));
    enter(cx);
    assert!(reads(cx, all));
    for rounds in [5, 1, 0, 2, 6] {
        cx.update(|_, cx| cx.set_global(Rounds(rounds)));
        pass(cx, 5);
    }
    pass(cx, 60);
}

#[test]
fn initials_are_of_two_words() {
    for (name, initials) in [
        ("Real Madrid", "RM"),
        ("  bosnia  and Herzegovina", "BA"),
        ("T1", "T"),
        ("\u{1f98a} fox", "\u{1f98a}F"),
        ("", ""),
    ] {
        assert_eq!(Team::new(name).initials(), initials);
    }
}

#[test]
fn fills_templates_once() {
    let values = [("a", "{b}"), ("b", "2")];
    assert_eq!(fill("{a} and {b}, {c} {", &values), "{b} and 2, {c} {");
    assert_eq!(fill("é{b}é", &values), "é2é");
}

#[test]
fn a_winner_finishes_a_match_unless_its_status_says_otherwise() {
    let game = Match::new("m", MatchSide::tbd(), MatchSide::tbd());
    assert!(!game.finished());
    assert!(game.clone().winner(Winner::Home).finished());
    assert!(game.clone().status(MatchStatus::Finished).finished());
    let game = game.winner(Winner::Away).status(MatchStatus::Upcoming);
    assert!(!game.finished());
}

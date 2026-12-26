use super::*;
use gpui::{
    Context, KeyUpEvent, Keystroke, Modifiers, MouseButton, Render, TestAppContext,
    VisualTestContext,
};
use std::time::Duration;

/// A deck 240px wide in the corner of the window. Its cards are 320px high.
struct Stage {
    cards: Vec<SharedString>,
    /// The app's own swipes, if it keeps them, and whether it takes new ones.
    value: Option<(Vec<SwipeDecision>, bool)>,
    swiped: Vec<String>,
}

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (changing, swiping, undoing) = (cx.weak_entity(), cx.weak_entity(), cx.weak_entity());
        let cards = self.cards.iter().map(|id| {
            SwipeCard::new(id.clone(), id.clone(), |_, _| {
                div().size_full().into_any_element()
            })
        });
        let mut deck = SwipeDeck::new("deck")
            .cards(cards)
            .on_change(move |made, _, cx| {
                let made = made.to_vec();
                let change = |stage: &mut Stage, cx: &mut Context<Stage>| {
                    if let Some((value, true)) = &mut stage.value {
                        *value = made;
                    }
                    cx.notify();
                };
                changing.update(cx, change).unwrap();
            })
            .on_swipe(move |id, direction, _, cx| {
                let swiped = format!("{id} {direction:?}");
                let log = |stage: &mut Stage, _: &mut Context<Stage>| stage.swiped.push(swiped);
                swiping.update(cx, log).unwrap();
            })
            .on_undo(move |id, _, _, cx| {
                let back = format!("{id} back");
                let log = |stage: &mut Stage, _: &mut Context<Stage>| stage.swiped.push(back);
                undoing.update(cx, log).unwrap();
            });
        if let Some((value, _)) = &self.value {
            deck = deck.value(value.clone());
        }
        crate::interaction::browser_focus(div().size_full().child(deck), window, cx)
    }
}

fn stage(
    cards: usize,
    value: Option<(Vec<SwipeDecision>, bool)>,
    cx: &mut TestAppContext,
) -> (Entity<Stage>, &mut VisualTestContext) {
    cx.update(crate::init);
    let cards = (0..cards).map(|i| i.to_string().into()).collect();
    let (stage, cx) = cx.add_window_view(|_, _| Stage {
        cards,
        value,
        swiped: Vec::new(),
    });
    cx.simulate_resize(size(px(600.), px(500.)));
    cx.update(|window, _| window.activate_window());
    frames(cx, 3);
    (stage, cx)
}

/// How many of `count` frames drew something.
fn frames(cx: &mut VisualTestContext, count: usize) -> usize {
    let drew = |cx: &mut VisualTestContext| {
        cx.executor().advance_clock(Duration::from_millis(16));
        let drew = cx.update(|window, cx| window.simulate_next_frame(cx)) > 0;
        cx.run_until_parked();
        drew
    };
    (0..count).filter(|_| drew(cx)).count()
}

fn drag(cx: &mut VisualTestContext, to: &[[f32; 2]]) {
    let at = |[x, y]: [f32; 2]| point(px(x), px(y));
    cx.simulate_mouse_move(at([120., 100.]), None, Modifiers::default());
    cx.simulate_mouse_down(at([120., 100.]), MouseButton::Left, Modifiers::default());
    for to in to {
        frames(cx, 2);
        cx.simulate_mouse_move(at(*to), MouseButton::Left, Modifiers::default());
    }
}

fn up(cx: &mut VisualTestContext, [x, y]: [f32; 2]) {
    let at = point(px(x), px(y));
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
}

fn press(cx: &mut VisualTestContext, keys: &'static str) {
    for key in keys.split(' ') {
        cx.simulate_keystrokes(key);
        let keystroke = Keystroke::parse(key).unwrap();
        cx.simulate_event(KeyUpEvent { keystroke });
        frames(cx, 2);
    }
}

fn swiped(stage: &Entity<Stage>, cx: &mut VisualTestContext) -> Vec<String> {
    stage.update(cx, |stage, _| std::mem::take(&mut stage.swiped))
}

#[gpui::test]
fn the_keyboard_goes_through_the_deck_and_back(cx: &mut TestAppContext) {
    let (stage, cx) = stage(2, None, cx);
    // Undo is no tab stop yet, so the second one is for the right.
    press(cx, "tab tab enter enter enter");
    assert_eq!(swiped(&stage, cx), ["0 Right", "1 Right"]);
    // Only undo is left to reach.
    press(cx, "tab enter enter enter");
    assert_eq!(swiped(&stage, cx), ["1 back", "0 back"]);
    assert!(frames(cx, 300) < 200, "it never rests");
}

#[gpui::test]
fn the_pointer_can_let_go_outside_the_window(cx: &mut TestAppContext) {
    let (stage, cx) = stage(3, None, cx);
    drag(cx, &[[60., 90.], [-300., 80.]]);
    up(cx, [-300., 80.]);
    frames(cx, 3);
    assert_eq!(swiped(&stage, cx), ["0 Left"]);
    // Back to where it was taken, the next card stays.
    drag(cx, &[[300., 100.], [121., 100.]]);
    frames(cx, 20);
    up(cx, [121., 100.]);
    frames(cx, 3);
    assert!(swiped(&stage, cx).is_empty());
}

#[gpui::test]
fn cards_can_go_while_one_is_held(cx: &mut TestAppContext) {
    let (stage, cx) = stage(3, None, cx);
    drag(cx, &[[200., 100.], [300., 100.]]);
    for left in [vec!["1"], vec![], vec!["1", "2"]] {
        stage.update(cx, |stage, cx| {
            stage.cards = left.into_iter().map(Into::into).collect();
            cx.notify();
        });
        frames(cx, 4);
    }
    up(cx, [300., 100.]);
    frames(cx, 3);
    assert!(swiped(&stage, cx).is_empty());
    assert!(frames(cx, 300) < 200, "it never rests");
}

#[gpui::test]
fn the_app_decides_when_it_keeps_the_swipes(cx: &mut TestAppContext) {
    let (stage, cx) = stage(3, Some((Vec::new(), false)), cx);
    let like = |cx: &mut VisualTestContext| {
        cx.simulate_click(point(px(174.), px(388.)), Modifiers::default());
        frames(cx, 60);
    };
    like(cx);
    like(cx);
    assert_eq!(swiped(&stage, cx), ["0 Right", "0 Right"]);
    stage.update(cx, |stage, _| stage.value = Some((Vec::new(), true)));
    like(cx);
    like(cx);
    assert_eq!(swiped(&stage, cx), ["0 Right", "1 Right"]);
    // An undo of the app's.
    stage.update(cx, |stage, cx| {
        stage.value = Some((Vec::new(), true));
        cx.notify();
    });
    frames(cx, 60);
    like(cx);
    assert_eq!(swiped(&stage, cx), ["0 Right"]);
}

#[gpui::test]
fn a_deck_of_thousands_goes_on_where_it_was(cx: &mut TestAppContext) {
    let made = (0..9_000).map(|i| SwipeDecision::new(i.to_string(), SwipeDirection::Left));
    let (stage, cx) = stage(10_000, Some((made.collect(), true)), cx);
    drag(cx, &[[200., 100.], [300., 100.]]);
    up(cx, [300., 100.]);
    frames(cx, 3);
    assert_eq!(swiped(&stage, cx), ["9000 Right"]);
}

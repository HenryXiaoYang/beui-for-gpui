use super::*;
use gpui::{Context, Modifiers, Render, TestAppContext, VisualTestContext};
use std::time::Duration;

fn layout(hand: usize, lifted: Option<usize>) -> Layout {
    Layout {
        table: size(576., 320.),
        card: size(84., 120.),
        spread: 46.,
        angle: 5.,
        hand,
        lifted,
    }
}

fn pose(layout: &Layout, slot: usize) -> Pose {
    let (pose, _) = layout.pose("", DealerZone::Hand, slot);
    pose.map(|v| (v * 100.).round() / 100.)
}

/// From beUI's preview in Chrome.
#[test]
fn the_fan_matches_chrome() {
    let five = layout(5, None);
    assert_eq!(pose(&five, 0), [154., 192.8, -10.]);
    assert_eq!(pose(&five, 2), [246., 184., 0.]);
    let lifted = layout(5, Some(2));
    assert_eq!(pose(&lifted, 1), [186., 186.2, -5.]);
    assert_eq!(pose(&lifted, 2), [246., 166., 0.]);
    assert_eq!(pose(&lifted, 4), [352., 192.8, 10.]);
    assert_eq!(pose(&layout(4, None), 0), [177., 188.95, -7.5]);
    assert!((pile_tilt("A-spades") + 4.4).abs() < 1e-4);
}

#[test]
fn a_large_hand_stays_on_the_table() {
    let all = layout(52, None);
    let (first, last) = (pose(&all, 0), pose(&all, 51));
    assert!(first[0] >= 0. && last[0] + 84. <= 576.);
    assert_eq!((first[2], last[2]), (-40., 40.));
    assert_eq!(pose(&layout(1, None), 0), [246., 184., 0.]);
}

/// Also from the preview: a card halfway from the deck to the hand is above the line.
#[test]
fn flights_bend_upwards_both_ways() {
    let (deck, hand) = ([12.4, 12.4, 0.], [246., 184., 0.]);
    for (from, to) in [(deck, hand), (hand, deck)] {
        let middle = (from[1] + to[1]) / 2.;
        assert!(bend(from, to, FLIGHT.2)[1] < middle);
    }
}

#[test]
fn a_turned_card_is_pressed_by_its_shape() {
    let card = size(84., 120.);
    let upright = [0., 0., 0.];
    assert!(covers(upright, card, [2., 60.]));
    assert!(!covers(upright, card, [1., 1.]));
    let turned = [0., 0., 90.];
    assert!(!covers(turned, card, [42., 2.]));
    assert!(covers(turned, card, [-16., 60.]));
}

struct Page {
    cards: Vec<DealerCard>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.weak_entity();
        div().w(px(576.)).child(
            CardDealer::new("table")
                .cards(self.cards.clone())
                .on_select(move |id, _, cx| {
                    this.update(cx, |page, cx| {
                        let card = page.cards.iter_mut().find(|card| card.id == *id);
                        card.unwrap().zone = DealerZone::Pile;
                        cx.notify();
                    })
                    .unwrap();
                }),
        )
    }
}

fn wait(cx: &mut VisualTestContext, frames: usize) {
    for _ in 0..frames {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

#[gpui::test]
fn a_card_is_played_once_however_fast_the_clicks(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let hand = |id: &'static str| DealerCard::new(id, DealerZone::Hand, id);
    let (page, cx) = cx.add_window_view(|_, _| Page {
        cards: ["a", "b", "c"].map(hand).to_vec(),
    });
    wait(cx, 120);
    let played = |cx: &mut VisualTestContext| {
        page.read_with(cx, |page, _| {
            let pile = page
                .cards
                .iter()
                .filter(|card| card.zone == DealerZone::Pile);
            pile.map(|card| card.id.to_string()).collect::<String>()
        })
    };
    // The middle of the table is on the card in the middle of the fan, near its left edge.
    let middle = point(px(256.), px(240.));
    cx.simulate_mouse_move(middle, None, Modifiers::default());
    for _ in 0..2 {
        cx.simulate_click(middle, Modifiers::default());
        wait(cx, 1);
    }
    // It left the hand with the first click, and what is left there took the second.
    let after = played(cx);
    assert!(after.contains('b') && after.len() <= 2, "{after}");
    page.update(cx, |page, cx| {
        page.cards.clear();
        cx.notify();
    });
    wait(cx, 2);
    cx.simulate_click(middle, Modifiers::default());
}

#[gpui::test]
fn a_hand_is_played_by_keyboard(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let ids = ["a", "b", "c", "d"];
    let (page, cx) = cx.add_window_view(|_, _| Page {
        cards: ids
            .map(|id| DealerCard::new(id, DealerZone::Hand, id))
            .to_vec(),
    });
    wait(cx, 2);
    let enter = |cx: &mut VisualTestContext| {
        cx.simulate_keystrokes("enter");
        let keystroke = gpui::Keystroke::parse("enter").unwrap();
        cx.simulate_event(gpui::KeyUpEvent { keystroke });
        wait(cx, 2);
    };
    let left = |cx: &mut VisualTestContext| {
        page.read_with(cx, |page, _| {
            let hand = page.cards.iter();
            let hand = hand.filter(|card| card.zone == DealerZone::Hand);
            hand.map(|card| card.id.to_string()).collect::<String>()
        })
    };
    let tab = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| window.focus_next(cx));
        wait(cx, 2);
    };
    tab(cx);
    tab(cx);
    enter(cx);
    assert_eq!(left(cx), "acd");
    enter(cx);
    assert_eq!(left(cx), "acd", "it is played already");
    tab(cx);
    enter(cx);
    assert_eq!(left(cx), "ad", "Tab goes on from where the card was");
    cx.update(|window, cx| window.focus_prev(cx));
    wait(cx, 2);
    enter(cx);
    assert_eq!(left(cx), "d");
}

#[gpui::test]
fn the_cards_may_change_at_any_time(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let card = |nth: usize, zone| DealerCard::new(format!("{nth}"), zone, "card");
    let (page, cx) = cx.add_window_view(|_, _| Page { cards: Vec::new() });
    let zones = [DealerZone::Deck, DealerZone::Hand, DealerZone::Pile];
    let middle = point(px(288.), px(240.));
    for round in 0..12 {
        page.update(cx, |page, cx| {
            page.cards = (round * 7 % 5..300)
                .map(|nth| card(nth, zones[(nth + round) % 3]))
                .collect();
            cx.notify();
        });
        cx.simulate_mouse_move(middle, None, Modifiers::default());
        cx.simulate_mouse_down(middle, MouseButton::Left, Modifiers::default());
        wait(cx, 3);
        cx.simulate_mouse_up(middle, MouseButton::Left, Modifiers::default());
    }
    page.update(cx, |page, cx| {
        page.cards.clear();
        cx.notify();
    });
    wait(cx, 3);
}

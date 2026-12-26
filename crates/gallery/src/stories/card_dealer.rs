use beui::{
    Transform,
    button::{Button, ButtonSize, ButtonVariant},
    card_dealer::{CardDealer, DealerCard, DealerZone},
    palette,
    prelude::*,
    shader,
};
use std::time::Duration;

const SUITS: [(&str, &str, bool); 4] = [
    ("spades", "♠", false),
    ("hearts", "♥", true),
    ("clubs", "♣", false),
    ("diamonds", "♦", true),
];
const RANKS: [&str; 13] = [
    "A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K",
];
const HAND_LIMIT: usize = 13;

#[derive(Clone, Copy)]
struct PlayingCard {
    zone: DealerZone,
    rank: usize,
    suit: usize,
}

impl PlayingCard {
    fn id(self) -> SharedString {
        format!("{}-{}", RANKS[self.rank], SUITS[self.suit].0).into()
    }

    fn label(self) -> String {
        let rank = match RANKS[self.rank] {
            "A" => "Ace",
            "J" => "Jack",
            "Q" => "Queen",
            "K" => "King",
            rank => rank,
        };
        format!("{rank} of {}", SUITS[self.suit].0)
    }
}

/// In floating point like beUI's, which rounds on the way.
fn shuffle<T>(items: &mut [T], seed: f64) {
    let mut state = seed;
    for i in (1..items.len()).rev() {
        state = (state * 1_103_515_245. + 12345.) % 2_147_483_648.;
        items.swap(i, (state % (i + 1) as f64) as usize);
    }
}

struct Game(Vec<PlayingCard>);

impl Game {
    fn new() -> Self {
        let cards = (0..SUITS.len()).flat_map(|suit| {
            (0..RANKS.len()).map(move |rank| PlayingCard {
                zone: DealerZone::Deck,
                rank,
                suit,
            })
        });
        let mut cards: Vec<_> = cards.collect();
        shuffle(&mut cards, 7.);
        Self(cards)
    }

    fn zone(&self, zone: DealerZone) -> Vec<PlayingCard> {
        self.0
            .iter()
            .filter(|card| card.zone == zone)
            .copied()
            .collect()
    }

    /// To the end of the list, so that they land on top of their new zone.
    fn move_to(&mut self, cards: Vec<PlayingCard>, zone: DealerZone) {
        self.0
            .retain(|card| !cards.iter().any(|moved| moved.id() == card.id()));
        let cards = cards.into_iter().map(|card| PlayingCard { zone, ..card });
        self.0.extend(cards);
    }

    /// From the top of the deck, never past the hand limit.
    fn deal(&mut self, count: usize) {
        let room = HAND_LIMIT.saturating_sub(self.zone(DealerZone::Hand).len());
        let deck = self.zone(DealerZone::Deck);
        let cards = deck.into_iter().rev().take(count.min(room)).collect();
        self.move_to(cards, DealerZone::Hand);
    }
}

fn now(cx: &App) -> f64 {
    (beui::env::now(cx).timestamp().as_millisecond() % 2_147_483_647) as f64
}

fn face(card: PlayingCard) -> AnyElement {
    let (_, suit, red) = SUITS[card.suit];
    let corner = || {
        div()
            .flex()
            .flex_col()
            .items_start()
            .type_px(14., 14.)
            .semibold()
            .child(text(RANKS[card.rank]))
            .child(div().type_px(12., 16.).child(text(suit)))
    };
    div()
        .size_full()
        .flex()
        .flex_col()
        .justify_between()
        .rounded(px(12.))
        .border_1()
        .border_color(alpha(gpui::black(), 0.1))
        .bg(rgb(0xffffff))
        .p_2()
        .text_color(if red {
            palette::ROSE_500
        } else {
            rgb(0x171717)
        })
        .child(corner())
        .child(div().self_center().type_px(30., 30.).child(text(suit)))
        .child(effect(corner()).transform(Transform::new().rotate(180.)))
        .into_any_element()
}

/// `repeating-linear-gradient(45deg, white/12% 0 5px, transparent 5px 10px)`.
const STRIPES: &str = "
fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    // CSS fits a background inside the border and repeats it from there.
    let inner = size - 2.0;
    let q = p - 1.0 - floor((p - 1.0) / inner) * inner;
    let along = dot(q - inner * 0.5, vec2<f32>(0.70710678, -0.70710678));
    let start = (inner.x + inner.y) * 0.5 * 0.70710678;
    return vec4<f32>(select(0.0, 0.12, fract((along + start) / 10.0) < 0.5));
}";

fn back() -> AnyElement {
    let white: Hsla = rgb(0xffffff).into();
    div()
        .size_full()
        .rounded(px(12.))
        .border_1()
        .border_color(alpha(white, 0.2))
        .bg(rgb(0x262626))
        .p(px(6.))
        .child(
            effect(
                div()
                    .size_full()
                    .relative()
                    .child(shader(STRIPES).size_full())
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .rounded(px(8.))
                            .border_1()
                            .border_color(alpha(white, 0.25)),
                    ),
            )
            .rounded(px(8.))
            .clip(),
        )
        .into_any_element()
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let game = window.use_keyed_state("game", cx, |_, cx| {
        // Opens with a dealt hand.
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(400))
                .await;
            this.update(cx, |game: &mut Game, cx| {
                game.deal(5);
                cx.notify();
            })
            .ok();
        })
        .detach();
        Game::new()
    });
    let act = |change: fn(&mut Game, f64)| {
        let game = game.clone();
        move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
            let now = now(cx);
            game.update(cx, |game, cx| {
                change(game, now);
                cx.notify();
            });
        }
    };
    let state = game.read(cx);
    let cards = state.0.clone();
    let deck = state.zone(DealerZone::Deck).len();
    let hand = state.zone(DealerZone::Hand).len();
    let full = deck == 0 || hand >= HAND_LIMIT;
    let button = |label: &'static str| Button::new(label).size(ButtonSize::Sm).label(label);
    let quiet = |label| button(label).variant(ButtonVariant::Secondary);
    let faces = cards.clone();
    let play = game.clone();
    div()
        .flex()
        .w_full()
        .max_w(px(576.))
        .flex_col()
        .gap_4()
        .child(
            CardDealer::new("table")
                .cards(
                    cards
                        .iter()
                        .map(|card| DealerCard::new(card.id(), card.zone, card.label())),
                )
                .face(move |card, _, _| {
                    let card = faces.iter().find(|face| face.id() == card.id);
                    card.map(|card| face(*card))
                        .unwrap_or_else(|| div().into_any_element())
                })
                .back(|_, _, _| back())
                .on_select(move |id, _, cx| {
                    play.update(cx, |game, cx| {
                        let card = game.0.iter().find(|card| card.id() == *id).copied();
                        game.move_to(card.into_iter().collect(), DealerZone::Pile);
                        cx.notify();
                    });
                })
                .aria_label("Card table. Select a card in your hand to play it."),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_center()
                .gap_2()
                .child(
                    button("Deal")
                        .disabled(full)
                        .on_click(act(|game, _| game.deal(1))),
                )
                .child(
                    button("Deal 3")
                        .disabled(full)
                        .on_click(act(|game, _| game.deal(3))),
                )
                .child(quiet("Sort").disabled(hand < 2).on_click(act(|game, _| {
                    let mut hand = game.zone(DealerZone::Hand);
                    hand.sort_by_key(|card| (card.suit, card.rank));
                    game.move_to(hand, DealerZone::Hand);
                })))
                .child(
                    quiet("Shuffle")
                        .disabled(hand < 2)
                        .on_click(act(|game, now| {
                            let mut hand = game.zone(DealerZone::Hand);
                            shuffle(&mut hand, now);
                            game.move_to(hand, DealerZone::Hand);
                        })),
                )
                .child(quiet("Collect").disabled(deck == cards.len()).on_click(act(
                    |game, now| {
                        let mut out = game.0.clone();
                        out.retain(|card| card.zone != DealerZone::Deck);
                        shuffle(&mut out, now);
                        game.move_to(out, DealerZone::Deck);
                    },
                ))),
        )
        .into_any_element()
}

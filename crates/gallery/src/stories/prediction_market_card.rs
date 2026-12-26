use beui::{
    button::{Button, ButtonSize, ButtonVariant},
    prediction_market::{MarketOutcome, PredictionMarketCard},
    prelude::*,
};
use gpui::{ObjectFit, img};
use std::collections::HashMap;

struct Outcome {
    id: &'static str,
    label: &'static str,
    probability: f64,
    next: f64,
    color: u32,
    image: Option<&'static str>,
}

struct Market {
    id: &'static str,
    title: &'static str,
    category: &'static str,
    status: &'static str,
    volume: &'static str,
    live: bool,
    image: &'static str,
    history: [f64; 12],
    outcomes: [Outcome; 2],
}

const MARKETS: [Market; 3] = [
    Market {
        id: "basketball",
        title: "Boston Celtics vs. Los Angeles Lakers",
        category: "Basketball",
        status: "Sunday · 7:30 PM",
        volume: "$2.4M",
        live: false,
        image: "https://a.espncdn.com/i/teamlogos/nba/500/bos.png",
        history: [12., 18., 15., 26., 20., 32., 29., 38., 34., 48., 43., 58.],
        outcomes: [
            Outcome {
                id: "boston",
                label: "Celtics",
                probability: 0.51,
                next: 0.56,
                color: 0x34d399,
                image: Some("https://a.espncdn.com/i/teamlogos/nba/500/bos.png"),
            },
            Outcome {
                id: "lakers",
                label: "Lakers",
                probability: 0.49,
                next: 0.44,
                color: 0xfbbf24,
                image: Some("https://a.espncdn.com/i/teamlogos/nba/500/lal.png"),
            },
        ],
    },
    Market {
        id: "baseball",
        title: "Tampa Bay Rays vs. Atlanta Braves",
        category: "MLB",
        status: "Mid 6th",
        volume: "$458K",
        live: true,
        image: "https://a.espncdn.com/i/teamlogos/mlb/500/tb.png",
        history: [8., 12., 10., 19., 15., 28., 23., 34., 30., 40., 36., 45.],
        outcomes: [
            Outcome {
                id: "rays",
                label: "Rays",
                probability: 0.46,
                next: 0.52,
                color: 0x60a5fa,
                image: Some("https://a.espncdn.com/i/teamlogos/mlb/500/tb.png"),
            },
            Outcome {
                id: "braves",
                label: "Braves",
                probability: 0.54,
                next: 0.48,
                color: 0xfb7185,
                image: Some("https://a.espncdn.com/i/teamlogos/mlb/500/atl.png"),
            },
        ],
    },
    Market {
        id: "rates",
        title: "Where will interest rates land by the end of the year?",
        category: "Economics",
        status: "Dec 31",
        volume: "$347K",
        live: false,
        image: "https://upload.wikimedia.org/wikipedia/commons/7/73/Seal_of_the_United_States_Federal_Reserve_Board.svg",
        history: [15., 11., 17., 14., 24., 21., 30., 25., 32., 29., 39., 42.],
        outcomes: [
            Outcome {
                id: "below",
                label: "Below 3.5%",
                probability: 0.68,
                next: 0.72,
                color: 0x34d399,
                image: None,
            },
            Outcome {
                id: "above",
                label: "Above 4.0%",
                probability: 0.23,
                next: 0.18,
                color: 0x60a5fa,
                image: None,
            },
        ],
    },
];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let updated = window.use_keyed_state("updated", cx, |_, _| false);
    let saved = window.use_keyed_state("saved", cx, |_, _| HashMap::<&str, bool>::new());
    let (next, bookmarks) = (*updated.read(cx), saved.read(cx).clone());
    let picture = |url: &'static str, pad: f32| {
        div()
            .size_full()
            .p(px(pad))
            .child(img(url).size_full().object_fit(ObjectFit::Contain))
    };
    let cards = MARKETS.iter().map(|market| {
        let saved = saved.clone();
        let icon =
            picture(market.image, 4.).when(market.id == "rates", |this| this.bg(gpui::white()));
        let card = PredictionMarketCard::new(market.id, market.title)
            .category(market.category)
            .status(market.status)
            .live(market.live)
            .icon(icon)
            .volume(market.volume)
            .volume_history(market.history)
            .bookmarked(bookmarks.get(market.id).copied().unwrap_or(false))
            .on_bookmark_change(move |value, _, cx| {
                saved.update(cx, |saved, cx| {
                    saved.insert(market.id, value);
                    cx.notify();
                })
            });
        market.outcomes.iter().fold(card, |card, outcome| {
            let probability = if next {
                outcome.next
            } else {
                outcome.probability
            };
            let row = MarketOutcome::new(outcome.id, outcome.label, probability)
                .color(rgb(outcome.color));
            card.outcome(match outcome.image {
                Some(url) => row.icon(picture(url, 2.)),
                None => row,
            })
        })
    });
    let cards: Vec<_> = cards.collect();
    let update = Button::new("update")
        .variant(ButtonVariant::Secondary)
        .size(ButtonSize::Sm)
        .label("Update odds")
        .flex_none()
        .on_click(move |_, _, cx| {
            updated.update(cx, |updated, cx| {
                *updated = !*updated;
                cx.notify();
            })
        });
    let wide = window.viewport_size().width >= px(640.);
    div()
        .w_full()
        .max_w(px(768.))
        .flex()
        .flex_col()
        .gap_5()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    div()
                        .child(div().type_sm().medium().child(text("On the radar")))
                        .child(
                            div()
                                .mt_1()
                                .type_xs()
                                .text_color(theme.muted_foreground)
                                .child(text("Demo markets · simulated prices")),
                        ),
                )
                .child(update),
        )
        .child(
            div()
                .grid()
                .gap_4()
                .map(|this| {
                    if wide {
                        this.grid_cols(2).grid_rows(2)
                    } else {
                        this.grid_rows(3)
                    }
                })
                .children(cards),
        )
        .into_any_element()
}

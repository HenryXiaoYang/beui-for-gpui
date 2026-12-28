use super::{BookSide, OrderBookLevel};
use crate::shared::xy::drawable;

/// A level of the book together with everything before it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DepthLevel {
    /// The price of the level in the quote asset.
    pub price: f64,
    /// What rests at this price, with equal prices added up.
    pub size: f64,
    /// The sizes from the best price to this one, which the bar shows.
    pub total: f64,
}

/// What it takes to fill an order up to the inspected level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DepthSummary {
    /// The side of the inspected level: asks are what it takes to buy, bids to sell.
    pub side: BookSide,
    /// How many levels there are from the best price to the inspected one.
    pub levels: usize,
    /// Their sizes together.
    pub size: f64,
    /// What they cost together, in the quote asset.
    pub quote: f64,
    /// The price of one unit on average.
    pub average_price: f64,
}

/// `levels` from the best price on.
pub(super) fn summarize(levels: &[DepthLevel], side: BookSide) -> DepthSummary {
    let size: f64 = levels.iter().map(|level| level.size).sum();
    let quote: f64 = levels.iter().map(|level| level.size * level.price).sum();
    DepthSummary {
        side,
        levels: levels.len(),
        size,
        quote,
        average_price: if size > 0. { quote / size } else { 0. },
    }
}

/// Both sides, from the best price on.
pub(super) struct Book {
    pub bids: Vec<DepthLevel>,
    pub asks: Vec<DepthLevel>,
}

impl Book {
    pub fn new(bids: Vec<OrderBookLevel>, asks: Vec<OrderBookLevel>, limit: usize) -> Self {
        Self {
            bids: prepare(bids, BookSide::Bid, limit),
            asks: prepare(asks, BookSide::Ask, limit),
        }
    }

    pub fn side(&self, side: BookSide) -> &[DepthLevel] {
        match side {
            BookSide::Bid => &self.bids,
            BookSide::Ask => &self.asks,
        }
    }

    pub fn total(&self, side: BookSide) -> f64 {
        self.side(side).last().map_or(0., |level| level.total)
    }

    /// The best bid and the best ask.
    fn best(&self) -> Option<(f64, f64)> {
        Some((self.bids.first()?.price, self.asks.first()?.price))
    }

    pub fn midpoint(&self) -> Option<f64> {
        self.best().map(|(bid, ask)| (bid + ask) / 2.)
    }

    /// Below zero when the book is crossed.
    pub fn spread(&self) -> Option<f64> {
        self.best().map(|(bid, ask)| ask - bid)
    }

    /// The bids' share of what is shown.
    pub fn balance(&self) -> Option<f64> {
        let [bids, asks] = [BookSide::Bid, BookSide::Ask].map(|side| self.total(side));
        (bids + asks > 0.).then_some(bids / (bids + asks))
    }
}

fn prepare(mut levels: Vec<OrderBookLevel>, side: BookSide, limit: usize) -> Vec<DepthLevel> {
    let valid = |value: f64| drawable(&value) && value > 0.;
    levels.retain(|level| valid(level.price) && valid(level.size));
    levels.sort_by(|a, b| match side {
        BookSide::Bid => b.price.total_cmp(&a.price),
        BookSide::Ask => a.price.total_cmp(&b.price),
    });
    levels.dedup_by(|next, kept| {
        let same = next.price == kept.price;
        if same {
            kept.size += next.size;
        }
        same
    });
    let mut total = 0.;
    let accumulate = |level: OrderBookLevel| {
        total += level.size;
        DepthLevel {
            price: level.price,
            size: level.size,
            total,
        }
    };
    levels.into_iter().take(limit).map(accumulate).collect()
}

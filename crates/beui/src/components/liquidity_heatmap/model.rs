use super::LiquiditySnapshot;
use crate::prelude::*;
use std::collections::{HashMap, HashSet};

/// One cell, by the id of its snapshot and the bits of its price.
pub(super) type Key = (SharedString, u64);

pub(super) struct Column {
    pub id: SharedString,
    pub label: SharedString,
    pub price: Option<f64>,
    /// How far down the trace crosses it, in rows.
    pub trace: Option<f32>,
}

/// Snapshots as a grid.
#[derive(Default)]
pub(super) struct Data {
    pub columns: Vec<Column>,
    /// From the highest to the lowest.
    pub prices: Vec<f64>,
    /// Row by row. `None` where a snapshot says nothing about a price, unlike a size of zero.
    pub sizes: Vec<Option<f64>>,
    pub maximum: f64,
}

impl Data {
    pub fn new(snapshots: &[LiquiditySnapshot]) -> Self {
        let mut seen = HashSet::new();
        let snapshots: Vec<_> = (snapshots.iter())
            .filter(|snapshot| seen.insert(&snapshot.id))
            .collect();
        let valid = |&&(price, size): &&(f64, f64)| {
            price.is_finite() && price > 0. && size.is_finite() && size >= 0.
        };
        let mut prices: Vec<f64> = (snapshots.iter())
            .flat_map(|snapshot| snapshot.levels.iter().filter(valid))
            .map(|(price, _)| *price)
            .collect();
        prices.sort_by(|a, b| b.total_cmp(a));
        prices.dedup();
        let rows: HashMap<u64, usize> = (prices.iter().enumerate())
            .map(|(row, price)| (price.to_bits(), row))
            .collect();
        let mut sizes = vec![None; prices.len() * snapshots.len()];
        for (column, snapshot) in snapshots.iter().enumerate() {
            for (price, size) in snapshot.levels.iter().filter(valid) {
                let cell = &mut sizes[rows[&price.to_bits()] * snapshots.len() + column];
                let total = cell.unwrap_or(0.) + size;
                if total.is_finite() {
                    *cell = Some(total);
                }
            }
        }
        let columns = (snapshots.into_iter())
            .map(|snapshot| Column {
                id: snapshot.id.clone(),
                label: snapshot.label.clone(),
                price: snapshot.price.filter(|price| price.is_finite()),
                trace: snapshot.price.and_then(|price| position(price, &prices)),
            })
            .collect();
        Self {
            maximum: sizes.iter().flatten().copied().fold(0., f64::max),
            columns,
            prices,
            sizes,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.sizes.is_empty()
    }

    pub fn size(&self, [row, column]: [usize; 2]) -> Option<f64> {
        self.sizes[row * self.columns.len() + column]
    }

    pub fn key(&self, [row, column]: [usize; 2]) -> Key {
        (self.columns[column].id.clone(), self.prices[row].to_bits())
    }

    pub fn find(&self, (id, price): &Key) -> Option<[usize; 2]> {
        let price = f64::from_bits(*price);
        let row = self
            .prices
            .binary_search_by(|known| price.total_cmp(known))
            .ok()?;
        let column = self.columns.iter().position(|column| column.id == *id)?;
        Some([row, column])
    }
}

/// How many rows below the top a price is. Rows are bands, and prices between two of them lie
/// between their centres.
fn position(price: f64, prices: &[f64]) -> Option<f32> {
    if !price.is_finite() || price > *prices.first()? || price < *prices.last()? {
        return None;
    }
    let below = prices.partition_point(|known| *known >= price);
    let above = below - 1;
    let part = match prices.get(below) {
        Some(next) => (prices[above] - price) / (prices[above] - next),
        None => 0.,
    };
    Some((above as f64 + 0.5 + part) as f32)
}

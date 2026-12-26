//! The colors of the cells and the line of the price on their way to new values. One state holds
//! them all, because thousands of cells may change many times a second.

use super::model::Data;
use crate::motion::Ease;
use gpui::{Hsla, Rgba, rgb};
use std::{collections::HashMap, rc::Rc};

const DURATION: f64 = 0.28;
pub(super) const COLORS: [u32; 6] = [0x17233b, 0x254f80, 0x217c90, 0x27af98, 0x97d56b, 0xf4df76];

/// Which of the colors a size has.
pub(super) fn heat(size: f64, ceiling: f64) -> usize {
    let share = if ceiling > 0. { size / ceiling } else { 0. };
    ((share * COLORS.len() as f64) as usize).min(COLORS.len() - 1)
}

#[derive(Clone, Copy)]
struct Cell {
    /// Red, green, blue and opacity.
    from: [f32; 4],
    to: [f32; 4],
    since: f64,
}

impl Cell {
    fn at(&self, now: f64) -> [f32; 4] {
        mix(self.from, self.to, now - self.since)
    }
}

fn mix<const N: usize>(from: [f32; N], to: [f32; N], elapsed: f64) -> [f32; N] {
    if elapsed >= DURATION {
        return to;
    }
    let t = Ease::OUT.at((elapsed / DURATION) as f32);
    std::array::from_fn(|i| from[i] + (to[i] - from[i]) * t)
}

fn target(size: Option<f64>, ceiling: f64) -> [f32; 4] {
    let color = rgb(COLORS[heat(size.unwrap_or(0.), ceiling)]);
    let opacity = if size.is_some() { 1. } else { 0. };
    [color.r, color.g, color.b, opacity]
}

#[derive(Default)]
struct Trace {
    /// `[from, to]` for every column the price is known in.
    points: Vec<Option<[f32; 2]>>,
    since: f64,
}

#[derive(Default)]
pub(super) struct Grid {
    data: Rc<Data>,
    ceiling: f64,
    cells: Vec<Cell>,
    trace: Trace,
    moving_until: f64,
}

impl Grid {
    /// Heads for `data`. A cell whose snapshot and price were there before starts from its color.
    pub fn update(&mut self, data: &Rc<Data>, ceiling: f64, still: bool, now: f64) {
        if Rc::ptr_eq(&self.data, data) && self.ceiling == ceiling {
            return;
        }
        let old = std::mem::replace(&mut self.data, data.clone());
        self.ceiling = ceiling;
        let old_columns: HashMap<_, _> = (old.columns.iter().enumerate())
            .map(|(index, column)| (&column.id, index))
            .collect();
        let old_rows: HashMap<_, _> = (old.prices.iter().enumerate())
            .map(|(index, price)| (price.to_bits(), index))
            .collect();
        let columns: Vec<_> = (data.columns.iter())
            .map(|column| old_columns.get(&column.id).copied())
            .collect();
        let known = std::mem::take(&mut self.cells);
        self.cells.reserve(data.sizes.len());
        for (row, price) in data.prices.iter().enumerate() {
            let old_row = old_rows.get(&price.to_bits());
            for (column, old_column) in columns.iter().enumerate() {
                let to = target(data.size([row, column]), ceiling);
                let known = (old_row.zip(*old_column))
                    .map(|(row, column)| known[row * old.columns.len() + column]);
                self.cells.push(match known {
                    Some(cell) if cell.to == to => cell,
                    Some(cell) => {
                        self.moving_until = now + DURATION;
                        Cell {
                            from: cell.at(now),
                            to,
                            since: now,
                        }
                    }
                    None => Cell {
                        from: to,
                        to,
                        since: now - DURATION,
                    },
                });
            }
        }

        let same = old.columns.len() == data.columns.len()
            && (old.columns.iter().zip(&data.columns))
                .all(|(a, b)| a.id == b.id && a.trace.is_some() == b.trace.is_some());
        let targets = data.columns.iter().map(|column| column.trace);
        if !same || still {
            self.trace.points = targets.map(|to| to.map(|to| [to, to])).collect();
        } else if targets.clone().ne(self
            .trace
            .points
            .iter()
            .map(|point| point.map(|[_, to]| to)))
        {
            let from = self.trace_at(now);
            let points = from.into_iter().zip(targets);
            self.trace.points = points.map(|(from, to)| Some([from?, to?])).collect();
            self.trace.since = now;
            self.moving_until = now + DURATION;
        }
    }

    pub fn moving(&self, now: f64) -> bool {
        now < self.moving_until
    }

    /// The color of a cell, or `None` while there is nothing to see of it.
    pub fn color(&self, [row, column]: [usize; 2], now: f64) -> Option<Hsla> {
        let [r, g, b, a] = self.cells[row * self.data.columns.len() + column].at(now);
        (a > 0.).then(|| Rgba { r, g, b, a }.into())
    }

    /// How far down the line is in every column, in rows.
    pub fn trace_at(&self, now: f64) -> Vec<Option<f32>> {
        let at = |[from, to]: [f32; 2]| mix([from], [to], now - self.trace.since)[0];
        self.trace
            .points
            .iter()
            .map(|point| point.map(at))
            .collect()
    }
}

/// The cell a key moves the cursor to.
pub(super) fn step([row, column]: [usize; 2], key: &str, data: &Data) -> Option<[usize; 2]> {
    let next = match key {
        "right" => [row, column + 1],
        "left" => [row, column.checked_sub(1)?],
        "down" => [row + 1, column],
        "up" => [row.checked_sub(1)?, column],
        "home" => [row, 0],
        "end" => [row, data.columns.len() - 1],
        _ => return None,
    };
    (next[0] < data.prices.len() && next[1] < data.columns.len()).then_some(next)
}

/// Where the cells are in a plot: 24px high with gaps of 2px between and around them. There are two
/// gaps above the first row, as browsers leave one more for the hidden head of beUI's table.
#[derive(Clone, Copy, Debug)]
pub(super) struct Layout {
    pub rows: usize,
    pub columns: usize,
    pub width: f32,
}

impl Layout {
    pub const GAP: f32 = 2.;
    pub const CELL: f32 = 24.;

    pub fn height(rows: usize) -> f32 {
        rows as f32 * (Self::CELL + Self::GAP) + 2. * Self::GAP
    }

    /// In whole 64ths of a pixel, like Chromium's.
    pub fn cell_width(&self) -> f32 {
        let free = self.width - Self::GAP * (self.columns + 1) as f32;
        (free / self.columns as f32 * 64.).floor() / 64.
    }

    /// What falls between two device pixels goes to the farther one in Chromium, to the nearer one in
    /// GPUI.
    pub fn origin(&self, [row, column]: [usize; 2]) -> [f32; 2] {
        [
            1e-3 + Self::GAP + column as f32 * (self.cell_width() + Self::GAP),
            2. * Self::GAP + row as f32 * (Self::CELL + Self::GAP),
        ]
    }

    /// The cell at a point, unless that is in a gap.
    pub fn hit(&self, [x, y]: [f32; 2]) -> Option<[usize; 2]> {
        let index = |at: f32, size: f32, count: usize| {
            let at = at - Self::GAP;
            let index = (at / (size + Self::GAP)) as usize;
            let within = at - index as f32 * (size + Self::GAP);
            (at >= 0. && within < size && index < count).then_some(index)
        };
        Some([
            index(y - Self::GAP, Self::CELL, self.rows)?,
            index(x, self.cell_width(), self.columns)?,
        ])
    }

    /// The rows and columns that reach into a part of the plot.
    pub fn within(&self, [left, top, right, bottom]: [f32; 4]) -> [std::ops::Range<usize>; 2] {
        let range = |from: f32, to: f32, size: f32, count: usize| {
            let index = |at: f32| (at / (size + Self::GAP)).max(0.) as usize;
            index(from).min(count)..(index(to) + 1).min(count)
        };
        [
            range(top, bottom, Self::CELL, self.rows),
            range(left, right, self.cell_width(), self.columns),
        ]
    }
}

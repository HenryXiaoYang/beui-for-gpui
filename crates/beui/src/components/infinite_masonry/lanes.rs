//! Where the items go, by the rules of TanStack Virtual, which beUI uses.

use gpui::ElementId;
use std::{
    collections::{HashMap, HashSet},
    ops::Range,
};

/// How many columns of at least `min` fit in `width`.
pub(super) fn columns(width: f32, min: f32, gap: f32, max: usize) -> usize {
    let fit = ((width + gap) / (min + gap)).floor();
    (fit.max(1.) as usize).min(max.max(1))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Slot {
    pub lane: usize,
    pub start: f32,
    pub end: f32,
}

/// What is known about the items from one frame to the next.
#[derive(Default)]
pub(super) struct Lanes {
    count: usize,
    /// The lane of each item. It is chosen once, so that items don't change columns when the ones
    /// before them turn out taller or shorter than estimated.
    lanes: Vec<usize>,
    heights: HashMap<ElementId, f32>,
    pub slots: Vec<Slot>,
}

impl Lanes {
    /// The height measured for `key`.
    pub fn height(&self, key: &ElementId) -> Option<f32> {
        self.heights.get(key).copied()
    }

    pub fn measured(&mut self, key: ElementId, height: f32) {
        self.heights.insert(key, height);
    }

    /// Stacks items of these `keys` in `count` lanes, each in the shortest one.
    // shortcut: goes through all items every frame, which takes about a millisecond for ten
    // thousand; keep the slots before the first changed item if feeds get much longer.
    pub fn stack(
        &mut self,
        keys: &[ElementId],
        count: usize,
        gap: f32,
        estimate: impl Fn(usize) -> f32,
    ) {
        if self.count != count {
            self.count = count;
            self.lanes.clear();
            self.heights.clear();
        }
        self.lanes.truncate(keys.len());
        // Forgets items that are gone, now and then.
        if self.heights.len() > 2 * keys.len() + 100 {
            let there: HashSet<_> = keys.iter().collect();
            self.heights.retain(|key, _| there.contains(key));
        }
        self.slots.clear();
        // The end of each lane and its last item.
        let mut ends: Vec<Option<(f32, usize)>> = vec![None; count];
        for (i, key) in keys.iter().enumerate() {
            let lane = match self.lanes.get(i) {
                Some(lane) => *lane,
                None => {
                    let shortest = ends.iter().enumerate().try_fold(
                        (0, (f32::INFINITY, usize::MAX)),
                        |best, (lane, end)| {
                            let end = (*end)?;
                            Some(if end < best.1 { (lane, end) } else { best })
                        },
                    );
                    let lane = shortest.map_or(i % count, |(lane, _)| lane);
                    self.lanes.push(lane);
                    lane
                }
            };
            let start = ends[lane].map_or(0., |(end, _)| end + gap);
            let end = start + self.height(key).unwrap_or_else(|| estimate(i));
            self.slots.push(Slot { lane, start, end });
            ends[lane] = Some((end, i));
        }
    }

    /// The height of everything.
    pub fn total(&self) -> f32 {
        self.slots.iter().fold(0., |most, slot| slot.end.max(most))
    }

    /// The items to draw for a view of `height` at `offset`, with `overscan` more at both ends.
    pub fn visible(&self, offset: f32, height: f32, overscan: usize) -> Range<usize> {
        let Some(last) = self.slots.len().checked_sub(1).filter(|_| height > 0.) else {
            return 0..0;
        };
        let count = self.count;
        if self.slots.len() <= count {
            return 0..last + 1;
        }
        let bottom = offset + height;
        let nearest = self
            .slots
            .partition_point(|slot| slot.start <= offset)
            .saturating_sub(1);
        let mut end = nearest;
        let mut reached = vec![0.; count];
        while end < last && reached.iter().any(|at| *at < bottom) {
            reached[self.slots[end].lane] = self.slots[end].end;
            end += 1;
        }
        let mut start = nearest as isize;
        let mut reached = vec![bottom; count];
        while start >= 0 && reached.iter().any(|at| *at >= offset) {
            let slot = self.slots[start as usize];
            reached[slot.lane] = slot.start;
            start -= 1;
        }
        // Whole rows.
        let start = start.max(0) as usize;
        let start = start - start % count;
        let end = (end + count - 1 - end % count).min(last);
        start.saturating_sub(overscan)..(end + overscan).min(last) + 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(count: usize) -> Vec<ElementId> {
        (0..count).map(ElementId::from).collect()
    }

    #[test]
    fn counts_columns_that_fit() {
        for (width, expected) in [(0., 1), (400., 1), (428., 2), (734., 3), (2000., 4)] {
            assert_eq!(columns(width, 208., 12., 4), expected, "{width}");
        }
        assert_eq!(columns(900., 208., 12., 0), 1);
    }

    #[test]
    fn the_next_item_goes_to_the_shortest_lane() {
        let mut lanes = Lanes::default();
        let heights = [100., 50., 80., 10., 10.];
        lanes.stack(&keys(5), 3, 10., |i| heights[i]);
        let placed: Vec<_> = lanes.slots.iter().map(|s| (s.lane, s.start)).collect();
        assert_eq!(placed, [(0, 0.), (1, 0.), (2, 0.), (1, 60.), (1, 80.)]);
        assert_eq!(lanes.total(), 100.);
    }

    #[test]
    fn measuring_moves_items_but_keeps_their_lanes() {
        let mut lanes = Lanes::default();
        let keys = keys(3);
        lanes.stack(&keys, 2, 10., |i| [100., 50., 10.][i]);
        assert_eq!(lanes.slots[2].lane, 1);
        lanes.measured(keys[1].clone(), 300.);
        lanes.stack(&keys, 2, 10., |_| 100.);
        assert_eq!((lanes.slots[2].lane, lanes.slots[2].start), (1, 310.));
        // Another number of columns starts over.
        lanes.stack(&keys, 1, 10., |_| 100.);
        assert_eq!(lanes.slots[2].start, 220.);
    }

    #[test]
    fn forgets_items_that_are_gone() {
        let mut lanes = Lanes::default();
        for page in 0..100 {
            let keys: Vec<ElementId> = (page * 10..page * 10 + 10).map(ElementId::from).collect();
            lanes.stack(&keys, 2, 0., |_| 100.);
            for key in &keys {
                lanes.measured(key.clone(), 50.);
            }
            assert!(keys.iter().all(|key| lanes.height(key) == Some(50.)));
        }
        assert!(lanes.heights.len() <= 130);
    }

    #[test]
    fn draws_what_shows_and_some_more() {
        let mut lanes = Lanes::default();
        assert_eq!(lanes.visible(0., 200., 2), 0..0);
        lanes.stack(&keys(100), 2, 0., |_| 100.);
        assert_eq!(lanes.visible(0., 0., 2), 0..0);
        let shown = lanes.visible(1000., 200., 0);
        // Rows ten and eleven, in lanes of a hundred each.
        assert!(shown.start <= 20 && shown.end >= 24 && shown.len() <= 10);
        assert_eq!(lanes.visible(0., 200., 4).start, 0);
        assert_eq!(lanes.visible(9000., 9000., 4).end, 100);
        lanes.stack(&keys(2), 2, 0., |_| 100.);
        assert_eq!(lanes.visible(5000., 200., 0), 0..2);
    }
}

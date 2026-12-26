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
    gap: f32,
    pub keys: Vec<ElementId>,
    /// The lane of each item. It is chosen once, so that items don't change columns when the ones
    /// before them turn out taller or shorter than estimated.
    lanes: Vec<usize>,
    /// The height of each item that was measured.
    sizes: Vec<Option<f32>>,
    /// The same by key, for when items move.
    heights: HashMap<ElementId, f32>,
    slots: Vec<Slot>,
    /// How many slots are still right. Those after them are stacked again.
    fresh: usize,
    total: f32,
}

impl Lanes {
    /// The height measured for an item.
    pub fn height(&self, index: usize) -> Option<f32> {
        self.sizes[index]
    }

    pub fn measured(&mut self, index: usize, height: f32) {
        self.heights.insert(self.keys[index].clone(), height);
        self.sizes[index] = Some(height);
        self.fresh = self.fresh.min(index);
    }

    pub fn slot(&self, index: usize) -> Slot {
        self.slots[index]
    }

    /// Whether these items still have the keys they had.
    pub fn knows(&self, items: Range<usize>, key: impl Fn(usize) -> ElementId) -> bool {
        items.into_iter().all(|i| self.keys[i] == key(i))
    }

    /// Takes over the keys of all items.
    pub fn name(&mut self, len: usize, key: impl Fn(usize) -> ElementId) {
        let same = (0..len.min(self.keys.len()))
            .take_while(|i| self.keys[*i] == key(*i))
            .count();
        self.fresh = self.fresh.min(same);
        self.keys.truncate(same);
        self.sizes.truncate(same);
        self.lanes.truncate(len);
        for i in same..len {
            let key = key(i);
            self.sizes.push(self.heights.get(&key).copied());
            self.keys.push(key);
        }
        // Forgets items that are gone, now and then.
        if self.heights.len() > 2 * len + 100 {
            let there: HashSet<_> = self.keys.iter().collect();
            self.heights.retain(|key, _| there.contains(key));
        }
    }

    /// Stacks the items in `count` lanes, each in the shortest one. Only goes through those behind
    /// the first that changed.
    pub fn stack(&mut self, count: usize, gap: f32, estimate: impl Fn(usize) -> f32) {
        if self.count != count {
            self.count = count;
            self.lanes.clear();
            self.heights.clear();
            self.sizes.fill(None);
            self.fresh = 0;
        }
        if self.gap != gap {
            self.gap = gap;
            self.fresh = 0;
        }
        if self.fresh == self.keys.len() && self.slots.len() == self.fresh {
            return;
        }
        self.slots.truncate(self.fresh);
        // The end of each lane.
        let mut ends: Vec<Option<f32>> = vec![None; count];
        let mut missing = count;
        for slot in self.slots.iter().rev() {
            let end = &mut ends[slot.lane];
            if end.is_none() {
                *end = Some(slot.end);
                missing -= 1;
                if missing == 0 {
                    break;
                }
            }
        }
        for i in self.slots.len()..self.keys.len() {
            let lane = match self.lanes.get(i) {
                Some(lane) => *lane,
                None => {
                    let shortest = ends.iter().enumerate().try_fold(
                        (0, f32::INFINITY),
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
            let start = ends[lane].map_or(0., |end| end + gap);
            let end = start + self.sizes[i].unwrap_or_else(|| estimate(i));
            self.slots.push(Slot { lane, start, end });
            ends[lane] = Some(end);
        }
        self.fresh = self.slots.len();
        self.total = ends.into_iter().flatten().fold(0., f32::max);
    }

    /// The height of everything.
    pub fn total(&self) -> f32 {
        self.total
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

    fn stacked(lanes: &mut Lanes, keys: &[ElementId], count: usize, gap: f32, estimate: f32) {
        lanes.name(keys.len(), |i| keys[i].clone());
        lanes.stack(count, gap, |_| estimate);
    }

    #[test]
    fn the_next_item_goes_to_the_shortest_lane() {
        let mut lanes = Lanes::default();
        let heights = [100., 50., 80., 10., 10.];
        lanes.name(5, ElementId::from);
        lanes.stack(3, 10., |i| heights[i]);
        let placed: Vec<_> = lanes.slots.iter().map(|s| (s.lane, s.start)).collect();
        assert_eq!(placed, [(0, 0.), (1, 0.), (2, 0.), (1, 60.), (1, 80.)]);
        assert_eq!(lanes.total(), 100.);
    }

    #[test]
    fn measuring_moves_items_but_keeps_their_lanes() {
        let mut lanes = Lanes::default();
        lanes.name(3, ElementId::from);
        lanes.stack(2, 10., |i| [100., 50., 10.][i]);
        assert_eq!(lanes.slots[2].lane, 1);
        lanes.measured(1, 300.);
        lanes.stack(2, 10., |_| 100.);
        assert_eq!((lanes.slots[2].lane, lanes.slots[2].start), (1, 310.));
        // Another number of columns starts over.
        lanes.stack(1, 10., |_| 100.);
        assert_eq!(lanes.slots[2].start, 220.);
    }

    #[test]
    fn going_through_only_what_changed_gives_the_same() {
        let mut lanes = Lanes::default();
        lanes.name(200, ElementId::from);
        let estimate = |i: usize| 40. + (i * 31 % 97) as f32;
        lanes.stack(3, 4., estimate);
        for (index, height) in [(150, 300.), (199, 5.), (7, 500.), (80, 1.)] {
            lanes.measured(index, height);
            lanes.stack(3, 4., estimate);
        }
        let (slots, total) = (lanes.slots.clone(), lanes.total());
        lanes.fresh = 0;
        lanes.stack(3, 4., estimate);
        assert_eq!((&slots, total), (&lanes.slots, lanes.total()));
        assert!(slots.iter().all(|slot| slot.end <= total));
    }

    #[test]
    fn heights_follow_their_keys() {
        let mut lanes = Lanes::default();
        stacked(&mut lanes, &keys(4), 1, 0., 100.);
        lanes.measured(1, 30.);
        // Two more in front, and the last one gone.
        let moved: Vec<ElementId> = [8usize, 9, 0, 1, 2].map(ElementId::from).into();
        assert!(!lanes.knows(0..4, |i| moved[i].clone()));
        stacked(&mut lanes, &moved, 1, 0., 100.);
        assert!(lanes.knows(0..5, |i| moved[i].clone()));
        assert_eq!((lanes.height(1), lanes.height(3)), (None, Some(30.)));
        assert_eq!(lanes.total(), 430.);
        stacked(&mut lanes, &[], 1, 0., 100.);
        assert_eq!(lanes.total(), 0.);
    }

    #[test]
    fn forgets_items_that_are_gone() {
        let mut lanes = Lanes::default();
        for page in 0..100 {
            let keys: Vec<ElementId> = (page * 10..page * 10 + 10).map(ElementId::from).collect();
            stacked(&mut lanes, &keys, 2, 0., 100.);
            for index in 0..keys.len() {
                lanes.measured(index, 50.);
            }
            assert!((0..10).all(|index| lanes.height(index) == Some(50.)));
        }
        assert!(lanes.heights.len() <= 130);
    }

    #[test]
    fn draws_what_shows_and_some_more() {
        let mut lanes = Lanes::default();
        assert_eq!(lanes.visible(0., 200., 2), 0..0);
        stacked(&mut lanes, &keys(100), 2, 0., 100.);
        assert_eq!(lanes.visible(0., 0., 2), 0..0);
        let shown = lanes.visible(1000., 200., 0);
        // Rows ten and eleven, in lanes of a hundred each.
        assert!(shown.start <= 20 && shown.end >= 24 && shown.len() <= 10);
        assert_eq!(lanes.visible(0., 200., 4).start, 0);
        assert_eq!(lanes.visible(9000., 9000., 4).end, 100);
        stacked(&mut lanes, &keys(2), 2, 0., 100.);
        assert_eq!(lanes.visible(5000., 200., 0), 0..2);
    }
}

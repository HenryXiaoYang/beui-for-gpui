//! Where the rows are and how far they are scrolled.

use crate::{
    scroll::{Glide, KeyScroll, Pace},
    shared::agent::ScrolledRow,
};
use gpui::{ElementId, FocusHandle, accesskit::Live};
use std::{
    collections::{HashMap, HashSet},
    ops::Range,
};

/// What a row that was never laid out counts for while no other was either.
const GUESS: f32 = 64.;

pub(super) struct Row {
    pub(super) key: ElementId,
    height: f32,
    /// Whether that is its height at the current width, rather than an older one or a guess.
    measured: bool,
    known: bool,
    /// When it joined the conversation.
    pub(super) since: f64,
    pub(super) focus: Option<FocusHandle>,
    /// What its components remember while it isn't drawn.
    pub(super) memory: ScrolledRow,
    /// The last frame it was drawn in.
    drawn: u64,
    /// Whether assistive technology may read it out by itself: it is new, and wasn't yet.
    news: bool,
    read_out: bool,
}

/// The heights of the rows with the gap under each, summed so that a place is found quickly among
/// any number: a Fenwick tree.
#[derive(Default)]
struct Heights(Vec<f64>);

impl Heights {
    fn new(heights: impl Iterator<Item = f64>) -> Self {
        let mut sums: Vec<_> = heights.collect();
        for at in 0..sums.len() {
            let next = at | (at + 1);
            if next < sums.len() {
                sums[next] += sums[at];
            }
        }
        Self(sums)
    }

    fn add(&mut self, mut at: usize, by: f64) {
        while let Some(sum) = self.0.get_mut(at) {
            *sum += by;
            at |= at + 1;
        }
    }

    /// The height of the first `count` rows.
    fn sum(&self, count: usize) -> f64 {
        let mut end = count.min(self.0.len());
        let mut sum = 0.;
        while end > 0 {
            sum += self.0[end - 1];
            end &= end - 1;
        }
        sum
    }

    /// How many rows end at or before `y`.
    fn before(&self, y: f64) -> usize {
        let (mut count, mut sum) = (0, 0.);
        let mut step = self.0.len().checked_ilog2().map_or(0, |bits| 1 << bits);
        while step > 0 {
            if let Some(next) = self.0.get(count + step - 1)
                && sum + next <= y
            {
                count += step;
                sum += next;
            }
            step /= 2;
        }
        count
    }
}

/// Where a scroll is heading, which moves when rows turn out higher or lower than was thought.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Goal {
    Start,
    End,
    /// The middle of a row in the middle of the view.
    Row(usize),
    Offset(f64),
}

struct Trip {
    goal: Goal,
    glide: Glide,
    /// Started by the reader, so it may end the following. One of the component's own must not.
    by_reader: bool,
    /// It ends with this frame.
    arrived: bool,
}

/// Offsets are doubles, because a single one is off by half a pixel in a long conversation.
pub(super) struct Scroll {
    pub(super) rows: Vec<Row>,
    heights: Heights,
    gap: f64,
    /// Padding over and under the rows.
    pub(super) padding: [f32; 2],
    width: f32,
    pub(super) view: f64,
    /// How far the rows are scrolled up.
    pub(super) offset: f64,
    pub(super) threshold: f64,
    trip: Option<Trip>,
    /// A jump to be made as soon as the heights at its goal are known.
    jump: Option<Goal>,
    pub(super) following: bool,
    /// The row the navigation rail marks.
    pub(super) active: Option<ElementId>,
    /// The row that had focus in the last frame.
    focused: Option<ElementId>,
    frame: u64,
    /// Whether the width has changed in this frame.
    rewrapped: bool,
    /// Whether it has had its first rows.
    started: bool,
}

impl Scroll {
    pub(super) fn new(following: bool) -> Self {
        Self {
            rows: Vec::new(),
            heights: Heights::default(),
            gap: 0.,
            padding: [0.; 2],
            width: 0.,
            view: 0.,
            offset: 0.,
            threshold: 0.,
            trip: None,
            jump: following.then_some(Goal::End),
            following,
            active: None,
            focused: None,
            frame: 0,
            rewrapped: false,
            started: false,
        }
    }

    pub(super) fn set_gap(&mut self, gap: f64) {
        if self.gap != gap {
            self.gap = gap;
            self.add_up();
        }
    }

    fn add_up(&mut self) {
        let rows = self.rows.iter();
        self.heights = Heights::new(rows.map(|row| f64::from(row.height) + self.gap));
    }

    /// Takes over the rows of this render. A row keeps what is known about it for as long as its key
    /// is there. Returns whether anything changed.
    pub(super) fn sync(&mut self, keys: &[ElementId], now: f64) -> bool {
        let first = !std::mem::replace(&mut self.started, true);
        let same = |(row, key): &(&Row, &ElementId)| row.key == **key;
        let head = self.rows.iter().zip(keys).take_while(same).count();
        if head == keys.len() && head == self.rows.len() {
            return false;
        }
        let tail = self.rows[head..].iter().rev();
        let tail = tail.zip(keys[head..].iter().rev()).take_while(same).count();
        let (end, guess) = (self.rows.len() - tail, self.guess());
        let next = &keys[head..keys.len() - tail];
        let places: HashSet<_> = next.iter().collect();
        let stays = |index: &usize| {
            *index < head || *index >= end || places.contains(&self.rows[*index].key)
        };
        // What the reader looks at stays in place, whatever comes or goes over it.
        let anchor = (self.visible(0.).start..self.rows.len()).find(stays);
        let anchor = anchor
            .map(|index| (self.rows[index].key.clone(), self.row_top(index)))
            .filter(|(_, top)| *top <= self.offset + self.view);
        let heading = match self.trip {
            Some(Trip {
                goal: Goal::Row(index),
                ..
            }) => self.rows.get(index).map(|row| row.key.clone()),
            _ => None,
        };

        let was_empty = self.rows.is_empty();
        let old = self.rows.splice(head..end, []);
        let mut old: HashMap<_, _> = old.map(|row| (row.key.clone(), row)).collect();
        // Only what joins the conversation at its end is news. Older messages aren't, and neither
        // is another conversation.
        let last = next.iter().rposition(|key| old.contains_key(key));
        let news = match last {
            _ if first || tail > 0 => next.len(),
            Some(last) => last + 1,
            None if head > 0 || was_empty => 0,
            None => next.len(),
        };
        let next: Vec<_> = next
            .iter()
            .enumerate()
            .map(|(nth, key)| {
                old.remove(key).unwrap_or_else(|| Row {
                    key: key.clone(),
                    height: guess,
                    measured: false,
                    known: false,
                    since: now,
                    focus: None,
                    memory: ScrolledRow::default(),
                    drawn: 0,
                    news: nth >= news,
                    read_out: false,
                })
            })
            .collect();
        self.rows.splice(head..head, next);
        self.add_up();
        let place = |key: &ElementId| self.rows.iter().position(|row| row.key == *key);
        let by = anchor.and_then(|(key, top)| Some(self.row_top(place(&key)?) - top));
        let heading = heading.and_then(|key| place(&key));
        if let Some(Trip {
            goal: Goal::Row(index),
            ..
        }) = &mut self.trip
        {
            match heading {
                Some(place) => *index = place,
                None => self.trip = None,
            }
        }
        self.shift(by.unwrap_or(0.));
        true
    }

    fn start(&self) -> f64 {
        self.padding[0].into()
    }

    /// The average height of the rows that were laid out.
    fn guess(&self) -> f32 {
        let known = self.rows.iter().filter(|row| row.known);
        let (sum, count) = known.fold((0., 0), |(sum, count), row| (sum + row.height, count + 1));
        if count == 0 {
            GUESS
        } else {
            sum / count as f32
        }
    }

    /// The top of a row in the scrolled content.
    pub(super) fn row_top(&self, index: usize) -> f64 {
        self.start() + self.heights.sum(index)
    }

    fn content(&self) -> f64 {
        let gap = if self.rows.is_empty() { 0. } else { self.gap };
        self.heights.sum(self.rows.len()) - gap + self.start() + f64::from(self.padding[1])
    }

    pub(super) fn max_offset(&self) -> f64 {
        (self.content() - self.view).max(0.)
    }

    fn near_end(&self, offset: f64) -> bool {
        self.max_offset() - offset <= self.threshold
    }

    fn resolve(&self, goal: Goal) -> f64 {
        match goal {
            Goal::Start => 0.,
            Goal::End => self.max_offset(),
            Goal::Row(index) => {
                let height = self.rows.get(index).map_or(0., |row| row.height.into());
                self.row_top(index) - (self.view - height) / 2.
            }
            Goal::Offset(offset) => offset,
        }
        .clamp(0., self.max_offset())
    }

    /// Sets a new size of the view. At another width every row has to be laid out again.
    pub(super) fn resize(&mut self, width: f32, view: f64) {
        self.rewrapped = self.width != width && self.width > 0.;
        // A reader at the live edge stays there when the view shrinks, such as for a prompt that
        // grows, and when lines wrap elsewhere.
        if (self.rewrapped || self.view != view)
            && self.view > 0.
            && self.following
            && self.trip.is_none()
            && self.near_end(self.offset)
        {
            self.jump = Some(Goal::End);
        }
        if self.width != width {
            self.width = width;
            self.rows.iter_mut().for_each(|row| row.measured = false);
        }
        let end = self.max_offset();
        self.view = view;
        // On the way to the end, that moves along.
        if matches!(&self.trip, Some(trip) if trip.goal == Goal::End) {
            self.shift(self.max_offset() - end);
        }
    }

    /// The rows from `overdraw` over the view to `overdraw` under it.
    pub(super) fn visible(&self, overdraw: f64) -> Range<usize> {
        let from = self.offset - overdraw - self.start();
        let to = self.offset + self.view + overdraw - self.start();
        let end = self.heights.before(to);
        let end = end + usize::from(end < self.rows.len() && self.heights.sum(end) < to);
        self.heights.before(from).min(end)..end
    }

    /// Notes the height a row was laid out with. Returns whether it has grown or shrunk since it
    /// was last laid out.
    pub(super) fn measure(&mut self, index: usize, height: f32) -> bool {
        let top = self.row_top(index);
        let row = &mut self.rows[index];
        let (before, was_measured, known) = (f64::from(row.height), row.measured, row.known);
        (row.height, row.measured, row.known) = (height, true, true);
        let grown = f64::from(height) - before;
        if grown != 0. {
            self.heights.add(index, grown);
        }
        // What the reader sees stays where it is.
        if top >= self.offset {
        } else if top + before <= self.offset {
            self.shift(grown);
        } else if !was_measured && known && self.rewrapped {
            // The place in the message being read.
            self.shift(grown * (self.offset - top) / before);
        } else if !was_measured {
            self.shift(grown);
        }
        if let Some(goal) = self.jump {
            self.offset = self.resolve(goal);
        }
        if let Some(goal) = self.trip.as_ref().map(|trip| trip.goal) {
            let to = self.resolve(goal);
            // Output that grows is a new stretch, which `go` adds.
            if !(was_measured && goal == Goal::End)
                && let Some(trip) = &mut self.trip
            {
                trip.glide.correct(to);
                // Rows that came into view only now would leave it short of its goal.
                if trip.arrived {
                    self.offset = to;
                }
            }
        }
        was_measured && grown != 0.
    }

    fn shift(&mut self, by: f64) {
        self.offset += by;
        if let Some(trip) = &mut self.trip {
            trip.glide.shift(by);
            if let Goal::Offset(offset) = &mut trip.goal {
                *offset += by;
            }
        }
    }

    /// Begins a frame at `now`. Returns whether to look again where the reader is: while they move
    /// it, and once it has come to the end.
    pub(super) fn advance(&mut self, now: f64) -> bool {
        self.frame += 1;
        if let Some(goal) = self.jump {
            self.offset = self.resolve(goal);
        }
        let Some(trip) = &mut self.trip else {
            return self.jump == Some(Goal::End);
        };
        (self.offset, trip.arrived) = trip.glide.at(now);
        trip.by_reader || trip.arrived && trip.goal == Goal::End
    }

    /// Ends a frame, in which every row in view has been laid out.
    pub(super) fn settle(&mut self) {
        self.jump = None;
        self.trip.take_if(|trip| trip.arrived);
        self.offset = self.offset.clamp(0., self.max_offset());
    }

    pub(super) fn moving(&self) -> bool {
        self.trip.is_some()
    }

    /// Notes that a row is drawn, and says how assistive technology hears of it: news is read out
    /// once it is there in full, and nothing is again when it comes back into view.
    pub(super) fn draw(&mut self, index: usize, busy: bool) -> Live {
        let last = index + 1 == self.rows.len();
        let row = &mut self.rows[index];
        row.news &= !row.read_out || row.drawn + 1 >= self.frame;
        row.drawn = self.frame;
        if row.news && !(busy && last) {
            row.read_out = true;
            Live::Polite
        } else {
            Live::Off
        }
    }

    /// The rows that were drawn in the last frame, which are the only ones that can have focus.
    pub(super) fn drawn(&self) -> impl Iterator<Item = (usize, &Row)> {
        let rows = self.rows.iter().enumerate();
        rows.filter(|(_, row)| row.drawn == self.frame)
    }

    /// Scrolls to `goal`, smoothly or at once.
    pub(super) fn go(&mut self, goal: Goal, smooth: bool, now: f64) {
        self.travel(goal, smooth.then_some(Pace::Smooth), false, now);
    }

    fn travel(&mut self, goal: Goal, pace: Option<Pace>, by_reader: bool, now: f64) {
        let to = self.resolve(goal);
        let Some(pace) = pace else {
            self.trip = None;
            self.jump = Some(goal);
            self.offset = to;
            return;
        };
        let glide = match self.trip.take() {
            Some(mut trip) => {
                if to != trip.glide.to {
                    trip.glide.extend(to, pace, now);
                }
                trip.glide
            }
            None if to == self.offset => return,
            None => Glide::new(self.offset, to, pace, now),
        };
        self.jump = None;
        self.trip = Some(Trip {
            goal,
            glide,
            by_reader,
            arrived: false,
        });
    }

    /// Scrolls as a key asks, which adds to one that is still scrolling. Returns whether there is
    /// anywhere to go.
    pub(super) fn press(&mut self, key: KeyScroll, smooth: bool, now: f64) -> bool {
        let from = match &self.trip {
            Some(trip) if trip.by_reader => trip.glide.to,
            _ => self.offset,
        };
        let to = key.from(from, self.max_offset());
        if to == from {
            return false;
        }
        let goal = match key {
            KeyScroll::Start => Goal::Start,
            KeyScroll::End => Goal::End,
            KeyScroll::By(_) => Goal::Offset(to),
        };
        self.travel(goal, smooth.then_some(Pace::Key), true, now);
        true
    }

    /// The reader scrolls by `distance`. Returns whether that moved anything or stopped a scroll.
    pub(super) fn scroll_by(&mut self, distance: f64) -> bool {
        let stopped = self.trip.take().is_some() | self.jump.take().is_some();
        let offset = (self.offset + distance).clamp(0., self.max_offset());
        std::mem::replace(&mut self.offset, offset) != offset || stopped
    }

    /// Notes which row has focus, and scrolls to it if it was moved there with a key, as a browser
    /// does. Returns whether it scrolled.
    pub(super) fn reveal(&mut self, index: Option<usize>, by_keyboard: bool) -> bool {
        let key = index.map(|index| self.rows[index].key.clone());
        let moved = std::mem::replace(&mut self.focused, key.clone()) != key;
        let Some(index) = index.filter(|_| moved && by_keyboard) else {
            return false;
        };
        let top = self.row_top(index);
        let bottom = top + f64::from(self.rows[index].height);
        let (above, below) = (top - self.offset, bottom - self.offset - self.view);
        // One that is higher than the view is left alone while any of it shows.
        let fits = bottom - top <= self.view;
        if above < 0. && (fits || bottom <= self.offset) {
            self.scroll_by(above)
        } else if below > 0. && (fits || top >= self.offset + self.view) {
            self.scroll_by(below.min(above))
        } else {
            false
        }
    }

    /// Follows the output or stops, by where the reader has scrolled to. Returns whether that is
    /// a change.
    pub(super) fn follow_position(&mut self) -> bool {
        // On the way out they have left, or output that grows would hold them back.
        let leaving = self
            .trip
            .as_ref()
            .is_some_and(|trip| trip.by_reader && !self.near_end(trip.glide.to));
        self.set_following(!leaving && self.near_end(self.offset))
    }

    pub(super) fn set_following(&mut self, following: bool) -> bool {
        std::mem::replace(&mut self.following, following) != following
    }

    /// Marks the row the reader is at: the first or last one near an end, and otherwise the one
    /// nearest to the middle of the view. Returns whether that is another one.
    pub(super) fn mark_active(&mut self) -> bool {
        let index = if self.offset <= self.threshold {
            0
        } else if self.near_end(self.offset) {
            self.rows.len().saturating_sub(1)
        } else {
            let middle = self.offset + self.view / 2.;
            let at = self.heights.before(middle - self.start());
            let distance = |index: &usize| {
                let height = self.rows.get(*index).map_or(0., |row| row.height);
                (self.row_top(*index) + f64::from(height) / 2. - middle).abs()
            };
            // Only its neighbours can be nearer than the one in the middle.
            let near = at.saturating_sub(1)..(at + 2).min(self.rows.len());
            near.min_by(|a, b| distance(a).total_cmp(&distance(b)))
                .unwrap_or(0)
        };
        let active = self.rows.get(index).map(|row| row.key.clone());
        let changed = self.active != active;
        self.active = active;
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(range: Range<usize>) -> Vec<ElementId> {
        range.map(ElementId::from).collect()
    }

    /// Lays out what is in view, where every row is `height` high.
    fn lay_out(scroll: &mut Scroll, now: f64, height: impl Fn(&ElementId) -> f32) -> usize {
        scroll.advance(now);
        let mut done = Vec::new();
        loop {
            let next = scroll.visible(100.).find(|index| !done.contains(index));
            let Some(index) = next else { break };
            let height = height(&scroll.rows[index].key);
            scroll.measure(index, height);
            done.push(index);
        }
        scroll.settle();
        done.len()
    }

    fn conversation(count: usize, following: bool) -> Scroll {
        let mut scroll = Scroll::new(following);
        scroll.threshold = 56.;
        scroll.set_gap(10.);
        scroll.sync(&keys(0..count), 0.);
        scroll.resize(300., 400.);
        lay_out(&mut scroll, 0., |_| 90.);
        scroll
    }

    #[test]
    fn it_starts_at_the_end_and_lays_out_only_what_is_near() {
        let mut scroll = conversation(10_000, true);
        assert_eq!(scroll.offset, scroll.max_offset());
        assert!(scroll.visible(0.).contains(&9_999));
        assert!(lay_out(&mut scroll, 0., |_| 90.) < 10);
        assert_eq!(conversation(10_000, false).offset, 0.);
    }

    #[test]
    fn it_follows_growth_only_while_the_reader_is_at_the_end() {
        let mut scroll = conversation(20, true);
        assert!(scroll.measure(19, 114.));
        scroll.go(Goal::End, true, 1.);
        assert!(!scroll.advance(1.));
        assert!(scroll.max_offset() - scroll.offset > 20.);
        assert!(scroll.advance(2.) && scroll.mark_active());
        assert_eq!(scroll.offset, scroll.max_offset());
        // A little way up still counts as the end.
        assert!(scroll.scroll_by(-50.) && !scroll.follow_position());
        assert!(scroll.scroll_by(-50.) && scroll.follow_position() && !scroll.following);
        assert!(scroll.scroll_by(500.) && scroll.follow_position() && scroll.following);
        assert!(!scroll.scroll_by(500.));
    }

    #[test]
    fn wrong_guesses_above_do_not_move_what_is_in_view() {
        let mut scroll = conversation(1_000, true);
        let height = |key: &ElementId| {
            if *key == ElementId::from(990usize) {
                500.
            } else {
                90.
            }
        };
        for _ in 0..4 {
            scroll.scroll_by(-100.);
            let row = scroll.visible(0.).last().unwrap_or_default();
            let place = scroll.row_top(row) - scroll.offset;
            lay_out(&mut scroll, 0., height);
            assert!((scroll.row_top(row) - scroll.offset - place).abs() < 0.1);
        }
    }

    #[test]
    fn older_messages_go_in_over_the_view() {
        let mut scroll = conversation(20, true);
        scroll.scroll_by(-600.);
        let place = scroll.row_top(12) - scroll.offset;
        let mut more = keys(100..130);
        more.extend(keys(0..20));
        assert!(scroll.sync(&more, 1.));
        assert!((scroll.row_top(42) - scroll.offset - place).abs() < 0.1);
        assert!(!scroll.sync(&more, 1.));
        // New ones at the end leave the view alone.
        let offset = scroll.offset;
        more.extend(keys(20..22));
        assert!(scroll.sync(&more, 1.));
        assert_eq!(scroll.offset, offset);
    }

    #[test]
    fn removing_everything_is_fine() {
        let mut scroll = conversation(20, true);
        assert!(scroll.sync(&[], 0.));
        lay_out(&mut scroll, 0., |_| 90.);
        assert_eq!((scroll.offset, scroll.visible(100.)), (0., 0..0));
        assert!(scroll.mark_active() || scroll.active.is_none());
    }

    #[test]
    fn the_active_row_is_the_one_in_the_middle_or_at_an_end() {
        let mut scroll = conversation(20, false);
        (0..20).for_each(|index| {
            scroll.measure(index, 90.);
        });
        let at = |scroll: &mut Scroll, offset: f64| {
            scroll.offset = offset;
            scroll.mark_active();
            scroll.active.clone()
        };
        assert_eq!(at(&mut scroll, 40.), Some(0usize.into()));
        assert_eq!(at(&mut scroll, 760.), Some(9usize.into()));
        let end = scroll.max_offset();
        assert_eq!(at(&mut scroll, end - 40.), Some(19usize.into()));
    }

    #[test]
    fn a_row_that_gets_focus_comes_into_view() {
        let mut scroll = conversation(20, true);
        (0..20).for_each(|index| {
            scroll.measure(index, 90.);
        });
        scroll.offset = 1_000.;
        assert!(!scroll.reveal(Some(9), false));
        assert_eq!(scroll.offset, 1_000.);
        assert!(!scroll.reveal(None, true));
        assert!(scroll.reveal(Some(9), true));
        assert_eq!(scroll.offset, 900.);
        assert!(!scroll.reveal(Some(9), true));
        assert!(scroll.reveal(Some(13), true));
        assert_eq!(scroll.offset, 990.);
    }

    #[test]
    fn a_far_jump_ends_in_the_middle_of_its_row() {
        let mut scroll = conversation(2_000, true);
        let height = |key: &ElementId| match key {
            ElementId::Integer(n) => 40. + (n % 7) as f32 * 30.,
            _ => 90.,
        };
        scroll.go(Goal::Row(700), true, 0.);
        for frame in 0..100 {
            lay_out(&mut scroll, f64::from(frame) * 0.016, height);
        }
        let middle = scroll.row_top(700) + f64::from(scroll.rows[700].height) / 2.;
        assert!(
            (middle - scroll.offset - 200.).abs() < 1.,
            "{middle} {}",
            scroll.offset
        );
        assert!(!scroll.moving());
    }

    #[test]
    fn heights_add_up() {
        for count in 0..40 {
            let mut plain: Vec<_> = (0..count).map(|n| f64::from(n % 7)).collect();
            let mut heights = Heights::new(plain.iter().copied());
            for at in (0..count as usize).step_by(3) {
                plain[at] += 5.;
                heights.add(at, 5.);
            }
            for end in 0..=plain.len() {
                let sum: f64 = plain[..end].iter().sum();
                assert_eq!(heights.sum(end), sum);
                let before = (0..=plain.len()).rfind(|end| heights.sum(*end) <= sum);
                assert_eq!(Some(heights.before(sum)), before);
            }
        }
    }

    #[test]
    fn rows_survive_changes_in_several_places() {
        let mut scroll = conversation(20, true);
        scroll.scroll_by(-600.);
        lay_out(&mut scroll, 5., |_| 90.);
        let place = scroll.row_top(12) - scroll.offset;
        // Older ones in front, one taken out, and new ones at the end.
        let mut next = keys(100..110);
        next.extend(keys(0..2));
        next.extend(keys(3..23));
        assert!(scroll.sync(&next, 9.));
        assert_eq!(scroll.rows[21].key, 12usize.into());
        assert!(scroll.rows[21].known && scroll.rows[21].since == 0.);
        assert!((scroll.row_top(21) - scroll.offset - place).abs() < 0.01);
        let news = scroll.rows.iter().filter(|row| row.news);
        let news: Vec<_> = news.map(|row| row.key.clone()).collect();
        assert_eq!(news, keys(20..23));
    }

    #[test]
    fn the_place_in_a_long_message_survives_another_width() {
        let mut scroll = conversation(3, false);
        scroll.measure(1, 5_000.);
        scroll.offset = scroll.row_top(1) + 2_500.;
        scroll.resize(150., 400.);
        lay_out(&mut scroll, 0., |key| {
            if *key == ElementId::from(1usize) {
                10_000.
            } else {
                180.
            }
        });
        assert!((scroll.offset - scroll.row_top(1) - 5_000.).abs() < 1.);
    }

    #[test]
    fn a_reader_leaves_by_key_while_output_grows() {
        let mut scroll = conversation(20, true);
        let mut height = 90.;
        lay_out(&mut scroll, 1., |_| 90.);
        assert!(scroll.press(KeyScroll::By(-300.), true, 1.));
        assert!(scroll.follow_position() && !scroll.following);
        let start = scroll.offset;
        for frame in 1..20 {
            height += 8.;
            let look = scroll.advance(1. + f64::from(frame) * 0.016);
            assert!(!look || !scroll.follow_position());
            assert!(scroll.measure(19, height));
            scroll.settle();
        }
        assert!((start - scroll.offset - 300.).abs() < 0.1);
        // End leads to where the end is by then.
        assert!(scroll.press(KeyScroll::End, true, 2.));
        scroll.advance(3.);
        assert_eq!(scroll.offset, scroll.max_offset());
        assert!(scroll.follow_position() && scroll.following);
    }

    #[test]
    fn a_fast_answer_stays_in_view() {
        let mut scroll = conversation(20, true);
        let mut height = 90.;
        for frame in 1..600 {
            let now = f64::from(frame) * 0.016;
            scroll.advance(now);
            height += 24.;
            scroll.measure(19, height);
            scroll.go(Goal::End, true, now);
            assert!(scroll.max_offset() - scroll.offset < 200.);
            assert!(!scroll.follow_position() || scroll.following);
        }
    }

    #[test]
    fn a_trip_to_a_message_survives_older_ones_in_front() {
        let mut scroll = conversation(200, true);
        scroll.go(Goal::Row(20), true, 1.);
        lay_out(&mut scroll, 1.1, |_| 90.);
        let mut more = keys(1_000..1_050);
        more.extend(keys(0..200));
        scroll.sync(&more, 1.1);
        for frame in 0..100 {
            lay_out(&mut scroll, 1.1 + f64::from(frame) * 0.016, |_| 90.);
        }
        assert!((scroll.row_top(70) - scroll.offset - 155.).abs() < 1.);
    }

    #[test]
    fn only_news_is_read_out_and_only_once() {
        let mut scroll = conversation(3, true);
        let frame = |scroll: &mut Scroll, busy: bool, drawn: Range<usize>| -> Vec<_> {
            scroll.advance(0.);
            drawn
                .map(|row| scroll.draw(row, busy) == Live::Polite)
                .collect()
        };
        assert_eq!(frame(&mut scroll, false, 0..3), [false; 3]);
        scroll.sync(&keys(0..5), 1.);
        // A question and an answer that is being written.
        assert_eq!(frame(&mut scroll, true, 2..5), [false, true, false]);
        assert_eq!(frame(&mut scroll, false, 2..5), [false, true, true]);
        scroll.sync(&keys(0..6), 2.);
        assert_eq!(frame(&mut scroll, true, 2..6), [false, true, true, false]);
        assert_eq!(frame(&mut scroll, false, 0..3), [false; 3]);
        // The last one was never read out. The others were.
        assert_eq!(frame(&mut scroll, false, 3..6), [false, false, true]);
    }

    #[test]
    fn a_scroll_to_the_end_gets_there_past_messages_never_seen() {
        let height = |key: &ElementId| match key {
            ElementId::Integer(n) => 20. + (n * 7 % 13) as f32 * 50.,
            _ => 90.,
        };
        for count in 10..60 {
            let mut scroll = Scroll::new(false);
            scroll.sync(&keys(0..count), 0.);
            scroll.resize(300., 400.);
            lay_out(&mut scroll, 0., height);
            assert!(scroll.press(KeyScroll::End, true, 1.));
            for frame in 1..100 {
                lay_out(&mut scroll, 1. + f64::from(frame) * 0.016, height);
            }
            assert!(!scroll.moving());
            assert_eq!(scroll.offset, scroll.max_offset(), "{count} messages");
        }
    }

    #[test]
    fn a_reader_who_stops_a_jump_before_it_moves_has_not_followed_it() {
        let mut scroll = conversation(20, false);
        scroll.follow_position();
        scroll.go(Goal::End, true, 1.);
        scroll.set_following(true);
        assert!(scroll.scroll_by(-10.) && scroll.follow_position() && !scroll.following);
        assert_eq!(scroll.offset, 0.);
    }
}

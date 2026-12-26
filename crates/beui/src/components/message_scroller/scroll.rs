//! Where the rows are and how far they are scrolled.

use crate::motion::Ease;
use gpui::{ElementId, FocusHandle};
use std::ops::Range;

/// What a row that was never laid out counts for while no other was either.
const GUESS: f32 = 64.;

pub(super) struct Row {
    pub(super) key: ElementId,
    pub(super) height: f32,
    /// Whether that is its height at the current width, rather than an older one or a guess.
    pub(super) measured: bool,
    known: bool,
    /// When it joined the conversation.
    pub(super) since: f64,
    pub(super) focus: Option<FocusHandle>,
}

/// Where a scroll is heading, which moves when rows turn out higher or lower than was thought.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Goal {
    End,
    /// The middle of a row in the middle of the view.
    Row(usize),
    Offset(f32),
}

/// A browser's smooth scroll. Curve and duration are Chrome's.
#[derive(Clone, Copy, Debug)]
struct Glide {
    goal: Goal,
    from: f32,
    to: f32,
    since: f64,
    /// Started by the reader, so it may end the following. One of the component's own must not.
    by_reader: bool,
}

impl Glide {
    /// `None` once it has arrived.
    fn at(&self, now: f64) -> Option<f32> {
        let distance = self.to - self.from;
        let duration = distance.abs().sqrt().min(43.2) / 60.;
        let seconds = (now - self.since) as f32;
        (seconds < duration)
            .then(|| self.from + distance * Ease(0.4, 0., 0., 1.).at(seconds / duration))
    }
}

pub(super) struct Scroll {
    pub(super) rows: Vec<Row>,
    pub(super) gap: f32,
    /// Padding over and under the rows.
    pub(super) padding: [f32; 2],
    pub(super) width: f32,
    pub(super) view: f32,
    /// How far the rows are scrolled up.
    pub(super) offset: f32,
    pub(super) threshold: f32,
    glide: Option<Glide>,
    /// A jump to be made as soon as the heights at its goal are known.
    jump: Option<Goal>,
    pub(super) following: bool,
    /// The row the navigation rail marks.
    pub(super) active: Option<ElementId>,
    /// The row that had focus in the last frame.
    focused: Option<ElementId>,
}

impl Scroll {
    pub(super) fn new(following: bool) -> Self {
        Self {
            rows: Vec::new(),
            gap: 0.,
            padding: [0.; 2],
            width: 0.,
            view: 0.,
            offset: 0.,
            threshold: 0.,
            glide: None,
            jump: following.then_some(Goal::End),
            following,
            active: None,
            focused: None,
        }
    }

    /// Takes over the rows of this render. Rows keep what is known about them if only one run of
    /// rows was added, removed or replaced. Returns whether anything changed.
    pub(super) fn sync(&mut self, keys: &[ElementId], now: f64) -> bool {
        let same = |(row, key): &(&Row, &ElementId)| row.key == **key;
        let head = self.rows.iter().zip(keys).take_while(same).count();
        if head == keys.len() && head == self.rows.len() {
            return false;
        }
        let tail = self.rows[head..].iter().rev();
        let tail = tail.zip(keys[head..].iter().rev()).take_while(same).count();
        let guess = self.guess();
        let fresh: Vec<_> = keys[head..keys.len() - tail]
            .iter()
            .map(|key| Row {
                key: key.clone(),
                height: guess,
                measured: false,
                known: false,
                since: now,
                focus: None,
            })
            .collect();
        let end = self.rows.len() - tail;
        // Older messages loaded over the ones in view must not push those away.
        let before = self.top(end) + self.start();
        let above = tail > 0 && before <= self.offset + self.view && !self.rows.is_empty();
        self.rows.splice(head..end, fresh);
        if above {
            let after = self.top(self.rows.len() - tail) + self.start();
            self.shift(after - before);
        }
        true
    }

    fn start(&self) -> f32 {
        self.padding[0]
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

    /// The top of a row, not counting the padding.
    fn top(&self, index: usize) -> f32 {
        let rows = &self.rows[..index.min(self.rows.len())];
        rows.iter().map(|row| row.height + self.gap).sum()
    }

    /// The top of a row in the scrolled content.
    pub(super) fn row_top(&self, index: usize) -> f32 {
        self.start() + self.top(index)
    }

    pub(super) fn content(&self) -> f32 {
        let gap = if self.rows.is_empty() { 0. } else { self.gap };
        self.top(self.rows.len()) - gap + self.padding[0] + self.padding[1]
    }

    pub(super) fn max_offset(&self) -> f32 {
        (self.content() - self.view).max(0.)
    }

    fn near_end(&self) -> bool {
        self.max_offset() - self.offset <= self.threshold
    }

    fn resolve(&self, goal: Goal) -> f32 {
        match goal {
            Goal::End => self.max_offset(),
            Goal::Row(index) => {
                let height = self.rows.get(index).map_or(0., |row| row.height);
                self.row_top(index) - (self.view - height) / 2.
            }
            Goal::Offset(offset) => offset,
        }
        .clamp(0., self.max_offset())
    }

    /// Sets a new width, at which every row has to be laid out again.
    pub(super) fn resize(&mut self, width: f32, view: f32) {
        if self.width != width {
            self.width = width;
            self.rows.iter_mut().for_each(|row| row.measured = false);
        }
        if self.view != view {
            // A reader at the live edge stays there when the view shrinks, such as for a prompt
            // that grows.
            if self.following && self.view > 0. && self.glide.is_none() && self.near_end() {
                self.jump = Some(Goal::End);
            }
            self.view = view;
        }
    }

    /// The rows from `overdraw` over the view to `overdraw` under it.
    pub(super) fn visible(&self, overdraw: f32) -> Range<usize> {
        let (from, to) = (self.offset - overdraw, self.offset + self.view + overdraw);
        let mut top = self.start();
        let mut range = None::<Range<usize>>;
        for (index, row) in self.rows.iter().enumerate() {
            if top >= to {
                break;
            }
            if top + row.height > from {
                range.get_or_insert(index..index).end = index + 1;
            }
            top += row.height + self.gap;
        }
        range.unwrap_or(0..0)
    }

    /// Notes the height a row was laid out with. Returns whether it has grown or shrunk since it
    /// was last laid out.
    pub(super) fn measure(&mut self, index: usize, height: f32) -> bool {
        let row = &self.rows[index];
        let (before, was_measured) = (row.height, row.measured);
        let above = self.row_top(index) < self.offset;
        let row = &mut self.rows[index];
        (row.height, row.measured, row.known) = (height, true, true);
        if !was_measured && above {
            // Only the guess was wrong, so what the reader sees stays where it is.
            self.shift(height - before);
        }
        if let Some(goal) = self.jump {
            self.offset = self.resolve(goal);
        }
        if let Some(goal) = self.glide.map(|glide| glide.goal) {
            let to = self.resolve(goal);
            if !was_measured && let Some(glide) = &mut self.glide {
                glide.to = to;
            }
        }
        was_measured && before != height
    }

    fn shift(&mut self, by: f32) {
        self.offset += by;
        if let Some(glide) = &mut self.glide {
            glide.from += by;
        }
    }

    /// Moves on to `now`. Returns whether the reader is moving it.
    pub(super) fn advance(&mut self, now: f64) -> bool {
        if let Some(goal) = self.jump {
            self.offset = self.resolve(goal);
        }
        let Some(glide) = self.glide else {
            return false;
        };
        match glide.at(now) {
            Some(offset) => self.offset = offset,
            None => {
                self.offset = glide.to;
                self.glide = None;
            }
        }
        glide.by_reader
    }

    /// Ends a frame, in which every row in view has been laid out.
    pub(super) fn settle(&mut self) {
        self.jump = None;
        self.offset = self.offset.clamp(0., self.max_offset());
    }

    pub(super) fn moving(&self) -> bool {
        self.glide.is_some()
    }

    /// Scrolls to `goal`, smoothly or at once.
    pub(super) fn go(&mut self, goal: Goal, smooth: bool, by_reader: bool, now: f64) {
        self.glide = None;
        let to = self.resolve(goal);
        if !smooth {
            self.jump = Some(goal);
            self.offset = to;
        } else if to != self.offset {
            self.jump = None;
            self.glide = Some(Glide {
                goal,
                from: self.offset,
                to,
                since: now,
                by_reader,
            });
        }
    }

    /// Where a key that scrolls by `distance` goes, which adds to one that is still scrolling.
    pub(super) fn key_goal(&self, distance: f32) -> Goal {
        let from = match self.glide {
            Some(Glide {
                to,
                by_reader: true,
                ..
            }) => to,
            _ => self.offset,
        };
        Goal::Offset((from + distance).clamp(0., self.max_offset()))
    }

    /// The reader scrolls by `distance`. Returns whether that moved anything.
    pub(super) fn scroll_by(&mut self, distance: f32) -> bool {
        self.glide = None;
        self.jump = None;
        let offset = (self.offset + distance).clamp(0., self.max_offset());
        std::mem::replace(&mut self.offset, offset) != offset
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
        let bottom = top + self.rows[index].height;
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
        self.set_following(self.near_end())
    }

    pub(super) fn set_following(&mut self, following: bool) -> bool {
        std::mem::replace(&mut self.following, following) != following
    }

    /// Marks the row the reader is at: the first or last one near an end, and otherwise the one
    /// nearest to the middle of the view. Returns whether that is another one.
    pub(super) fn mark_active(&mut self) -> bool {
        let index = if self.offset <= self.threshold {
            0
        } else if self.near_end() {
            self.rows.len().saturating_sub(1)
        } else {
            let middle = self.offset + self.view / 2.;
            let mut top = self.start();
            let mut nearest = (0, f32::INFINITY);
            for (index, row) in self.rows.iter().enumerate() {
                let distance = (top + row.height / 2. - middle).abs();
                if distance < nearest.1 {
                    nearest = (index, distance);
                }
                top += row.height + self.gap;
            }
            nearest.0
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
        scroll.gap = 10.;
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
        scroll.go(Goal::End, true, false, 1.);
        assert!(!scroll.advance(1.));
        assert!(scroll.max_offset() - scroll.offset > 20.);
        scroll.advance(2.);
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
        let at = |scroll: &mut Scroll, offset: f32| {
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
        scroll.go(Goal::Row(700), true, false, 0.);
        for frame in 0..60 {
            lay_out(&mut scroll, f64::from(frame) * 0.016, height);
        }
        let middle = scroll.row_top(700) + scroll.rows[700].height / 2.;
        assert!(
            (middle - scroll.offset - 200.).abs() < 1.,
            "{middle} {}",
            scroll.offset
        );
        assert!(!scroll.moving());
    }
}

//! The lines of a field's text. Only what changed since the last frame is shaped again.

use crate::{
    line_break::opportunities,
    text::{Cluster, Line, Shaped},
};
use std::{cell::RefCell, ops::Range, rc::Rc};
use unicode_segmentation::UnicodeSegmentation as _;

/// How many bytes of a paragraph are shaped at once.
const PIECE: usize = 1024;

/// A paragraph or a part of a long one.
struct Piece {
    shaped: Shaped,
    /// The clusters a line may start with, and whether it must.
    breaks: Vec<(usize, bool)>,
    /// The spaces, which may stick out of a line.
    blank: Vec<bool>,
    len: usize,
    /// The same for what follows the piece.
    after: Option<bool>,
}

pub(super) struct Lines {
    text: String,
    /// With where they start in the text.
    pieces: Vec<(usize, Rc<Piece>)>,
    /// The rows at the widths that were asked for.
    rows: RefCell<Vec<(Option<f32>, Rows)>>,
}

pub(super) type Rows = Rc<[Row]>;

/// A line as it is shown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Row {
    /// The piece and the cluster in it that it starts with and ends before.
    from: (usize, usize),
    to: (usize, usize),
    /// Bytes of the text.
    pub start: usize,
    pub end: usize,
    /// How far the caret gets in it, which is not past the space or line break it wraps at.
    pub stop: usize,
    /// Without spaces at the end.
    pub width: f32,
}

/// A part of a row that is in one piece.
pub(super) struct Segment<'a> {
    pub shaped: &'a Shaped,
    pub clusters: Range<usize>,
    /// Where the piece starts in the text and in the row.
    start: usize,
    left: f32,
}

impl Segment<'_> {
    fn clusters(&self) -> &[Cluster] {
        &self.shaped.clusters[self.clusters.clone()]
    }

    /// Where it starts and ends in the row.
    pub fn span(&self) -> (f32, f32) {
        let clusters = self.clusters();
        let left = clusters.first().map_or(0., |cluster| cluster.x);
        let right = clusters.last().map_or(left, |cluster| cluster.right);
        (self.left + left, self.left + right)
    }

    /// Where it ends in the text.
    fn end(&self) -> usize {
        let last = self.clusters().last();
        self.start + last.map_or(0, |cluster| cluster.end)
    }

    pub fn line(&self) -> Line {
        let (left, right) = self.span();
        Line {
            start: self.clusters.start,
            end: self.clusters.end,
            width: right - left,
            ellipsis: false,
        }
    }
}

/// How long the next piece of `text` is, and whether a line may or must start after it. Where
/// `known`, a piece that is there already starts.
fn cut(text: &str, known: impl Fn(usize) -> bool) -> (usize, Option<bool>) {
    let seen = &text[..text.floor_char_boundary(2 * PIECE)];
    let reused = |at: usize| at >= PIECE / 2 && known(at);
    let mut last = None;
    for (at, must) in opportunities(seen) {
        if must || reused(at) {
            return (at, Some(must));
        }
        if at <= PIECE {
            last = Some((at, Some(must)));
        }
    }
    if seen.len() == text.len() {
        return (text.len(), text.ends_with('\n').then_some(true));
    }
    // One long word.
    last.unwrap_or_else(|| {
        let ends = || seen.grapheme_indices(true).map(|(at, _)| at).skip(1);
        let at = ends()
            .find(|at| reused(*at))
            .or_else(|| ends().take_while(|at| *at <= PIECE).last())
            .unwrap_or(seen.len());
        (at, None)
    })
}

impl Piece {
    fn new(text: &str, after: Option<bool>, shaped: Shaped) -> Self {
        let clusters = &shaped.clusters;
        let breaks = opportunities(text)
            .into_iter()
            .map(|(at, must)| (clusters.partition_point(|cluster| cluster.start < at), must))
            .filter(|(cluster, _)| *cluster < clusters.len())
            .collect();
        let blank = |cluster: &Cluster| {
            let bytes = &text.as_bytes()[cluster.start..cluster.end];
            bytes
                .iter()
                .all(|byte| matches!(byte, b' ' | b'\t' | b'\n'))
        };
        Self {
            blank: clusters.iter().map(blank).collect(),
            breaks,
            after,
            len: text.len(),
            shaped,
        }
    }
}

/// A place where a row may end and the next one start.
#[derive(Clone, Copy, Default)]
struct Place {
    at: (usize, usize),
    byte: usize,
    /// From the start of the row to here, and to the end of the last thing before that can be seen.
    x: f32,
    seen: f32,
}

impl Lines {
    /// Takes over what it can from `old`, which must have been shaped alike.
    pub fn new(text: &str, old: Option<&Lines>, mut shape: impl FnMut(&str) -> Shaped) -> Self {
        let (old_text, old) = old.map_or(("", &[][..]), |old| (&*old.text, &*old.pieces));
        let same = |(a, b): &(u8, u8)| a == b;
        let (bytes, old_bytes) = (text.as_bytes(), old_text.as_bytes());
        let pairs = bytes.iter().copied().zip(old_bytes.iter().copied());
        let head = pairs.take_while(same).count();
        let room = bytes.len().min(old_bytes.len()) - head;
        let ends = bytes.iter().rev().zip(old_bytes.iter().rev()).take(room);
        let tail = ends.take_while(|(a, b)| a == b).count();
        let head = text.floor_char_boundary(head);

        // What follows a piece decides whether a line may start there.
        let kept = old.partition_point(|(start, piece)| start + piece.len < head);
        let mut pieces = old[..kept].to_vec();
        let moved = |at: usize| at + text.len() - old_text.len();
        let left = old.partition_point(|(start, _)| *start < old_text.len() - tail);
        let left = &old[left..];
        let mut at = pieces.last().map_or(0, |(start, last)| start + last.len);
        loop {
            let find = |at: usize| left.binary_search_by_key(&at, |(start, _)| moved(*start));
            if let Ok(first) = find(at) {
                pieces.extend(
                    left[first..]
                        .iter()
                        .map(|(at, piece)| (moved(*at), piece.clone())),
                );
                break;
            }
            let (len, after) = cut(&text[at..], |len| find(at + len).is_ok());
            let part = &text[at..at + len];
            pieces.push((at, Rc::new(Piece::new(part, after, shape(part)))));
            at += len;
            // After a line break at the end there is one more line.
            if at == text.len() && after != Some(true) {
                break;
            }
        }
        Self {
            text: text.to_owned(),
            pieces,
            rows: RefCell::default(),
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// For what is the same for all of the text, such as the height of a line.
    pub fn metrics(&self) -> &Shaped {
        &self.pieces[0].1.shaped
    }

    /// The rows of the text at `width`, or with only its own line breaks.
    pub fn wrap(&self, width: Option<f32>) -> Rows {
        let mut known = self.rows.borrow_mut();
        if let Some((_, rows)) = known.iter().find(|(of, _)| *of == width) {
            return rows.clone();
        }
        let rows: Rows = self.rows(width).into();
        // Layout asks for a few widths in turn.
        if known.len() > 3 {
            known.clear();
        }
        known.push((width, rows.clone()));
        rows
    }

    /// As [`Shaped::wrap`] does it for a text that breaks words.
    fn rows(&self, width: Option<f32>) -> Vec<Row> {
        let mut rows = Vec::new();
        let mut start = Place::default();
        let mut now = Place::default();
        // The last place where this row could end.
        let mut candidate = None;
        let limit = width.map_or(f32::INFINITY, |width| width + 1. / 64.);
        let mut end = |row: Place, now: &mut Place, start: &mut Place| {
            rows.push(self.row(start, &row, false));
            now.x -= row.x;
            now.seen = (now.seen - row.x).max(0.);
            *start = row;
        };
        let mut after = None;
        for (nth, (byte, piece)) in self.pieces.iter().enumerate() {
            let left = now.x;
            let mut breaks = after
                .map(|must| (0, must))
                .into_iter()
                .chain(piece.breaks.iter().copied())
                .peekable();
            after = piece.after;
            now.at = (nth, 0);
            now.byte = *byte;
            if piece.shaped.clusters.is_empty() && breaks.peek().is_some_and(|(_, must)| *must) {
                end(now, &mut now, &mut start);
                candidate = None;
                continue;
            }
            // From the piece to the row.
            let mut shift = left;
            for (index, cluster) in piece.shaped.clusters.iter().enumerate() {
                now.at.1 = index;
                now.byte = byte + cluster.start;
                now.x = cluster.x + shift;
                if let Some((_, must)) = breaks.next_if(|(at, _)| *at == index) {
                    if must {
                        end(now, &mut now, &mut start);
                        shift = -cluster.x;
                        candidate = None;
                    } else {
                        candidate = Some(now);
                    }
                }
                if piece.blank[index] {
                    continue;
                }
                if cluster.right + shift > limit
                    && now.at > start.at
                    && let Some(place) = candidate.take()
                {
                    end(place, &mut now, &mut start);
                    shift = now.x - cluster.x;
                }
                // At width zero the text is asked for its narrowest, which this must not affect.
                if cluster.right + shift > limit && now.at > start.at && width > Some(0.) {
                    end(now, &mut now, &mut start);
                    shift = -cluster.x;
                    candidate = None;
                }
                now.seen = cluster.right + shift;
            }
            now.x = piece
                .shaped
                .clusters
                .last()
                .map_or(now.x, |last| last.right + shift);
        }
        let (nth, (byte, last)) = (self.pieces.len() - 1, &self.pieces[self.pieces.len() - 1]);
        now.at = (nth, last.shaped.clusters.len());
        now.byte = byte + last.len;
        rows.push(self.row(&start, &now, true));
        rows
    }

    fn row(&self, start: &Place, end: &Place, last: bool) -> Row {
        let bytes = &self.text.as_bytes()[start.byte..end.byte];
        let blank = !last && matches!(bytes.last(), Some(b' ' | b'\t' | b'\n'));
        Row {
            from: start.at,
            to: end.at,
            start: start.byte,
            end: end.byte,
            stop: end.byte - usize::from(blank),
            // Chromium measures in 1/64 pixel units and rounds text up to one.
            width: (end.seen * 64.).ceil() / 64.,
        }
    }

    pub fn segments(&self, row: &Row) -> impl Iterator<Item = Segment<'_>> {
        let (from, to) = (row.from, row.to);
        let mut right = 0.;
        (from.0..=to.0).map(move |nth| {
            let (start, piece) = &self.pieces[nth];
            let clusters = &piece.shaped.clusters;
            let first = if nth == from.0 { from.1 } else { 0 };
            let end = if nth == to.0 { to.1 } else { clusters.len() };
            let segment = Segment {
                shaped: &piece.shaped,
                clusters: first..end,
                start: *start,
                left: right - clusters.get(first).map_or(0., |cluster| cluster.x),
            };
            right = segment.span().1;
            segment
        })
    }

    /// How far the caret before the character at `at` is from the left of `row`.
    pub fn advance(&self, row: &Row, at: usize) -> f32 {
        let mut end = 0.;
        for part in self.segments(row) {
            let clusters = part.clusters();
            let next = clusters.partition_point(|cluster| part.start + cluster.start < at);
            let left = part.span().0;
            let edge = |index: usize, after: bool| {
                if !part.shaped.mixed {
                    let cluster = &clusters[index];
                    return part.left + if after { cluster.right } else { cluster.x };
                }
                let place = part.shaped.places(part.clusters.clone())[index];
                left + if after == clusters[index].from_right {
                    place.0
                } else {
                    place.1
                }
            };
            if next < clusters.len() {
                return edge(next, false);
            }
            if let Some(last) = clusters.len().checked_sub(1) {
                end = edge(last, true);
            }
        }
        end
    }

    /// From where to where the part of `row` between two offsets is drawn. That is more than one
    /// place where some of it is read from right to left.
    pub fn extents(&self, row: &Row, part: Range<usize>) -> Vec<(f32, f32)> {
        if self.segments(row).all(|segment| !segment.shaped.mixed) {
            return vec![(self.advance(row, part.start), self.advance(row, part.end))];
        }
        let segments = self.segments(row).flat_map(|segment| {
            let (left, start) = (segment.span().0, segment.start);
            let extents = segment.shaped.extents(segment.clusters, |cluster| {
                part.contains(&(start + cluster.start))
            });
            extents
                .into_iter()
                .map(move |extent| (left + extent.0, left + extent.1))
        });
        segments.collect()
    }

    /// The offset nearest to `x` in `row`.
    pub fn nearest(&self, row: &Row, x: f32) -> usize {
        let after =
            |part: &Segment, cluster: &Cluster| x >= part.left + (cluster.x + cluster.right) / 2.;
        for part in self.segments(row) {
            let clusters = part.clusters();
            if part.shaped.mixed {
                let (left, right) = part.span();
                if x >= right && right > left && part.end() < row.end {
                    continue;
                }
                let places = part.shaped.places(part.clusters.clone());
                let far = |place: &(f32, f32)| (x - left - (place.0 + place.1) / 2.).abs();
                let near = std::iter::zip(clusters, &places);
                let near = near.min_by(|a, b| far(a.1).total_cmp(&far(b.1)));
                let Some((cluster, place)) = near else {
                    continue;
                };
                let right_half = x - left >= (place.0 + place.1) / 2.;
                let at = if right_half == cluster.from_right {
                    cluster.start
                } else {
                    cluster.end
                };
                return (part.start + at).min(row.stop);
            }
            let next = clusters.partition_point(|cluster| after(&part, cluster));
            if let Some(cluster) = clusters.get(next) {
                return (part.start + cluster.start).min(row.stop);
            }
        }
        row.stop
    }
}

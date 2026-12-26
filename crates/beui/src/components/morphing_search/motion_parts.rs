//! `motion`'s layout animations, and the row a list's highlight is on.

use crate::prelude::*;

struct Glide<const N: usize> {
    from: [f32; N],
    to: [f32; N],
    now: [f32; N],
    trips: usize,
}

/// `target`, reached the way `motion` moves a `layout` or `layoutId` element that was laid out
/// again: every trip starts at rest, from where it is. Also how far along the trip is.
pub(super) fn glide<const N: usize>(
    id: impl Into<ElementId>,
    target: [f32; N],
    transition: Transition,
    window: &mut Window,
    cx: &mut App,
) -> ([f32; N], f32) {
    glide_from(id, [0.; N], target, transition, window, cx)
}

/// Like [`glide`], but a trip that starts now starts `offset` away from where it is.
fn glide_from<const N: usize>(
    id: impl Into<ElementId>,
    offset: [f32; N],
    target: [f32; N],
    transition: Transition,
    window: &mut Window,
    cx: &mut App,
) -> ([f32; N], f32) {
    window.with_id(id.into(), |window| {
        let state = window.use_keyed_state("glide", cx, |_, _| Glide {
            from: target,
            to: target,
            now: target,
            trips: 0,
        });
        let (trips, still) = state.update(cx, |glide, _| {
            if glide.to != target || offset != [0.; N] {
                glide.from = std::array::from_fn(|i| glide.now[i] + offset[i]);
                glide.to = target;
                glide.trips += 1;
            }
            (glide.trips, glide.from == glide.to)
        });
        let transition = if still { Transition::NONE } else { transition };
        // `motion` runs these from 0 to 1000, which decides when a spring is at rest.
        let progress = animated_from(("trip", trips), 0., 1000., transition, window, cx) / 1000.;
        state.update(cx, |glide, _| {
            let (from, to) = (glide.from, glide.to);
            glide.now = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * progress);
            (glide.now, progress)
        })
    })
}

/// Where the highlight of a list is, as its top and height, on its way to the active one of `rows`,
/// which have an id and a height. `top` is where the list is on the page.
///
/// In a list whose rows `close_up` it sets off from where it has moved to as rows above it went, as
/// Chrome shows it for the chips. In the plain search it sets off from where it was.
pub(super) fn highlight(
    rows: &[(SharedString, f32)],
    active: usize,
    top: f32,
    close_up: bool,
    window: &mut Window,
    cx: &mut App,
) -> [f32; 2] {
    let last = window.use_keyed_state("highlight-rows", cx, |_, _| {
        (Vec::<(SharedString, f32)>::new(), 0)
    });
    let shift = last.update(cx, |last, _| {
        let shift = if close_up {
            removed_above(last, rows, active)
        } else {
            0.
        };
        if last.0 != rows || last.1 != active {
            *last = (rows.to_vec(), active);
        }
        shift
    });
    let transition = if motion::reduced_motion(cx) {
        Transition::NONE
    } else {
        motion::SPRING_LAYOUT
    };
    let start: f32 = rows.iter().take(active).map(|(_, height)| height).sum();
    let height = rows.get(active).map_or(0., |(_, height)| *height);
    let target = [top + start, height];
    let ([y, height], _) = glide_from("highlight", [-shift, 0.], target, transition, window, cx);
    [y - top, height]
}

/// How much of the list above the old active row is gone, if another row is active now. React
/// removes those rows before `motion` sees where the old highlight was.
fn removed_above(
    (old, was): &(Vec<(SharedString, f32)>, usize),
    rows: &[(SharedString, f32)],
    active: usize,
) -> f32 {
    let id = |rows: &[(SharedString, f32)], at: usize| rows.get(at).map(|(id, _)| id.clone());
    if id(old, *was) == id(rows, active) {
        return 0.;
    }
    let gone = |(id, _): &&(SharedString, f32)| !rows.iter().any(|(row, _)| row == id);
    old.iter()
        .take(*was)
        .filter(gone)
        .map(|(_, height)| height)
        .sum()
}

/// The row the keyboard or the pointer last moved to, and the query it was in the list of.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Cursor(Option<(SharedString, String)>);

impl Cursor {
    pub(super) fn at(id: &SharedString, query: &str) -> Self {
        Self(Some((id.clone(), query.to_string())))
    }

    /// The active row: the first one, once the query has moved on or the row has left.
    pub(super) fn row(&self, ids: &[SharedString], query: &str) -> usize {
        self.find(ids, query).unwrap_or(0)
    }

    /// Forgets a row that is gone, so that it isn't active again if it comes back.
    pub(super) fn settle(&mut self, ids: &[SharedString], query: &str) -> usize {
        let row = self.find(ids, query);
        if row.is_none() {
            self.0 = None;
        }
        row.unwrap_or(0)
    }

    /// Moves to the next or the previous row, and stops at the ends.
    pub(super) fn step(&mut self, by: isize, ids: &[SharedString], query: &str) {
        if let Some(last) = ids.len().checked_sub(1) {
            let to = self.row(ids, query).saturating_add_signed(by).min(last);
            *self = Self::at(&ids[to], query);
        }
    }

    fn find(&self, ids: &[SharedString], query: &str) -> Option<usize> {
        let (id, placed) = self.0.as_ref()?;
        if placed != query {
            return None;
        }
        ids.iter().position(|row| row == id)
    }
}

/// How far a list `height` tall and scrolled to `top` has to be scrolled to show all of a row:
/// `scrollIntoView({ block: "nearest" })`.
pub(super) fn reveal(start: f32, end: f32, top: f32, height: f32) -> f32 {
    top.max(end - height).min(start)
}

/// The same for a row that takes focus, which a browser centres if none of it was in view. The list
/// itself doesn't scroll past its ends.
pub(super) fn reveal_focused(start: f32, end: f32, top: f32, height: f32) -> f32 {
    if end <= top || start >= top + height {
        ((start + end - height) / 2.).max(0.)
    } else {
        reveal(start, end, top, height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(ids: &[&'static str]) -> Vec<SharedString> {
        ids.iter().map(|id| (*id).into()).collect()
    }

    #[test]
    fn a_cursor_belongs_to_its_query_and_row() {
        let rows = ids(&["a", "b", "c"]);
        let mut cursor = Cursor::default();
        cursor.step(-1, &rows, "");
        assert_eq!(cursor.row(&rows, ""), 0);
        for expected in [1, 2, 2] {
            cursor.step(1, &rows, "");
            assert_eq!(cursor.row(&rows, ""), expected);
        }
        assert_eq!(cursor.row(&ids(&["c", "a"]), ""), 0, "it follows its row");
        assert_eq!(cursor.row(&rows, "x"), 0);
        assert_eq!(cursor.settle(&ids(&["a", "b"]), ""), 0);
        assert_eq!(
            cursor.row(&rows, ""),
            0,
            "a row that comes back isn't active"
        );
        cursor.step(1, &[], "");
    }

    #[test]
    fn counts_the_rows_removed_above_the_old_highlight() {
        let rows = |names: &[&'static str]| -> Vec<(SharedString, f32)> {
            names.iter().map(|name| ((*name).into(), 40.)).collect()
        };
        let old = (rows(&["a", "b", "c"]), 2);
        assert_eq!(removed_above(&old, &rows(&["d", "b"]), 0), 40.);
        assert_eq!(removed_above(&old, &rows(&["d"]), 0), 80.);
        assert_eq!(removed_above(&old, &rows(&["c"]), 0), 0., "the same row");
        assert_eq!(removed_above(&(vec![], 0), &rows(&["a"]), 0), 0.);
    }

    #[test]
    fn reveals_rows() {
        assert_eq!(reveal(40., 80., 0., 100.), 0.);
        assert_eq!(reveal(80., 120., 0., 100.), 20.);
        assert_eq!(reveal(0., 40., 30., 100.), 0.);
        assert_eq!(reveal_focused(200., 240., 0., 100.), 170.);
        assert_eq!(reveal_focused(80., 120., 0., 100.), 20.);
        assert_eq!(reveal_focused(0., 40., 90., 100.), 0.);
    }
}

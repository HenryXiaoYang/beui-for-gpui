//! Long lists, of which only the rows near view are built.

use gpui::{ScrollHandle, Window, px};
use std::ops::Range;

/// Shorter lists are built whole.
const LONG: usize = 100;
/// How far past the edges of the window a long list builds rows, in pixels.
const OVERSCAN: f32 = 200.;
/// How many rows it builds on either side of the active one, wherever that is, because the list
/// may be about to scroll there.
const AROUND: usize = 30;

/// Which rows of a list to build, and how much room the others need. Every row stays a child of
/// the list, so that its [`ScrollHandle`] finds it.
#[derive(Default)]
pub(crate) struct Near {
    built: [Range<usize>; 2],
    /// As last built.
    heights: Vec<Option<f32>>,
}

impl Near {
    /// Chooses among `count` rows. Call it on every render, before the others.
    pub(crate) fn update(
        &mut self,
        count: usize,
        active: Option<usize>,
        guess: impl Fn(usize) -> f32,
        scroll: &ScrollHandle,
        window: &Window,
    ) {
        for index in self.built.iter().cloned().flatten() {
            let row = scroll.bounds_for_item(index);
            if let (Some(row), Some(height)) = (row, self.heights.get_mut(index)) {
                *height = Some(row.size.height.into());
            }
        }
        self.heights.resize(count, None);
        self.built = if count <= LONG {
            [0..count, 0..0]
        } else {
            let top = -f32::from(scroll.offset().y);
            let end = top + f32::from(window.viewport_size().height);
            let heights = (0..count).map(|index| self.height(index, &guess));
            let near = in_view(heights, top - OVERSCAN..end + OVERSCAN);
            let active = active.map_or(0..0, |at| {
                at.saturating_sub(AROUND)..(at + AROUND).min(count)
            });
            [near, active]
        };
    }

    /// Whether it leaves rows out.
    pub(crate) fn is_long(&self) -> bool {
        self.heights.len() > LONG
    }

    pub(crate) fn builds(&self, index: usize) -> bool {
        self.built.iter().any(|rows| rows.contains(&index))
    }

    /// Of a row that isn't built, if it never was.
    pub(crate) fn height(&self, index: usize, guess: impl Fn(usize) -> f32) -> f32 {
        self.heights[index].unwrap_or_else(|| guess(index))
    }

    /// The height of a row that was built, for a list whose rows are alike.
    pub(crate) fn any_height(&self) -> Option<f32> {
        self.heights.iter().copied().flatten().next()
    }
}

/// The rows of these `heights` that reach into `view`.
fn in_view(heights: impl Iterator<Item = f32>, view: Range<f32>) -> Range<usize> {
    let (mut top, mut rows) = (0., 0..0);
    for (index, height) in heights.enumerate() {
        if top + height < view.start {
            rows.start = index + 1;
        }
        if top > view.end {
            break;
        }
        rows.end = index + 1;
        top += height;
    }
    rows
}

/// What stands in for a row that isn't built.
pub(crate) fn stand_in(height: f32) -> gpui::Div {
    use gpui::Styled as _;
    gpui::div().flex_none().h(px(height))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_what_reaches_into_view() {
        let rows = |view| in_view((0..5000).map(|_| 32.), view);
        assert_eq!(rows(-200. ..456.), 0..15);
        assert_eq!(rows(31_800. ..32_456.), 993..1015);
        assert_eq!(rows(159_500. ..160_200.).end, 5000);
        assert_eq!(rows(200_000. ..200_500.), 5000..5000);
        assert_eq!(in_view([10., 300., 10.].into_iter(), 50. ..60.), 1..2);
    }
}

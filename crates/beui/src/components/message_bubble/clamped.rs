use crate::{prelude::*, text::Text};
use gpui::{AvailableSpace, Bounds, Element, GlobalElementId, InspectorElementId, LayoutId, Style};
use std::{cell::RefCell, panic::Location, rc::Rc};

/// How many lines each paragraph gets of `limit`, given how many it needs.
fn share(needed: &[usize], limit: Option<usize>) -> Vec<usize> {
    let mut left = limit.unwrap_or(usize::MAX);
    needed
        .iter()
        .map(|&lines| {
            let given = lines.min(left);
            left -= given;
            given
        })
        .take_while(|&given| given > 0)
        .collect()
}

/// Paragraphs that are cut together after some lines: `line-clamp-*` on an element with several
/// blocks in it.
pub(super) struct Clamped {
    pub(super) paragraphs: Vec<Text>,
    pub(super) gap: f32,
    pub(super) limit: Option<usize>,
}

/// The lines of each paragraph that shows, and the width they were wrapped at, which GPUI rounds
/// in the bounds it gives.
type Lines = Rc<RefCell<(Vec<usize>, Option<Pixels>)>>;

impl Element for Clamped {
    /// The paragraphs, and the height of a line.
    type RequestLayoutState = (Lines, f32);
    type PrepaintState = Vec<AnyElement>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let style = window.text_style();
        let shaped: Vec<_> = self
            .paragraphs
            .iter()
            .map(|paragraph| paragraph.shape(&style, window))
            .collect();
        let line_height = shaped.first().map_or(0., |shaped| shaped.line_height);
        let lines = Lines::default();
        let id = window.request_measured_layout(Style::default(), {
            let (lines, gap, limit) = (lines.clone(), self.gap, self.limit);
            move |known, available, _, _| {
                let width = known.width.or(match available.width {
                    AvailableSpace::Definite(width) => Some(width),
                    AvailableSpace::MinContent => Some(px(0.)),
                    AvailableSpace::MaxContent => None,
                });
                let wrapped: Vec<_> = shaped
                    .iter()
                    .map(|shaped| shaped.wrap(width.map(f32::from), None))
                    .collect();
                let widest = wrapped.iter().flatten().map(|line| line.width);
                let widest = widest.fold(0., f32::max).ceil();
                let needed: Vec<_> = wrapped.iter().map(|lines| lines.len().max(1)).collect();
                let given = share(&needed, limit);
                let gaps = gap * given.len().saturating_sub(1) as f32;
                let height = given.iter().sum::<usize>() as f32 * line_height + gaps;
                lines.replace((given, width));
                size(known.width.unwrap_or(px(widest)), px(height))
            }
        });
        (id, (lines, line_height))
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (lines, line_height): &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let mut top = bounds.top();
        let (lines, width) = &*lines.borrow();
        let width = width.unwrap_or(bounds.size.width);
        let paragraphs = std::mem::take(&mut self.paragraphs).into_iter();
        paragraphs
            .zip(lines)
            .map(|(paragraph, &lines)| {
                let mut paragraph = match self.limit {
                    Some(_) => paragraph.line_clamp(lines),
                    None => paragraph,
                }
                .into_any_element();
                let space = size(AvailableSpace::Definite(width), AvailableSpace::MinContent);
                let origin = point(bounds.left(), top);
                paragraph.prepaint_as_root(origin, space, window, cx);
                top += px(lines as f32 * *line_height + self.gap);
                paragraph
            })
            .collect()
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        paragraphs: &mut Vec<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) {
        for paragraph in paragraphs {
            paragraph.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::share;

    #[test]
    fn paragraphs_share_the_lines_in_order() {
        assert_eq!(share(&[3, 5, 2], Some(4)), [3, 1]);
        assert_eq!(share(&[4, 5], Some(4)), [4]);
        assert_eq!(share(&[1, 1], Some(4)), [1, 1]);
        assert_eq!(share(&[3, 5, 2], None), [3, 5, 2]);
        assert_eq!(share(&[], Some(4)), [0usize; 0]);
    }
}

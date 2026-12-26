//! Text with markers in it, wrapped as one.

use super::{Citation, MARKER_PADDING, MARKER_SIZE};
use crate::{
    line_break::opportunities,
    prelude::*,
    text::{Line, Shaped, paint_line},
};
use gpui::{
    AvailableSpace, Bounds, Element, GlobalElementId, InspectorElementId, LayoutId, Role, Style,
};
use std::{cell::RefCell, panic::Location, rc::Rc};

/// A paragraph with [`Citation`]s between its words. It wraps like any text.
///
/// ```
/// # use beui::{prelude::*, citations::{Citation, CitedText}};
/// CitedText::new("answer-1")
///     .type_sm()
///     .text("It keeps its speed ")
///     .citation(Citation::new("1", 1).source("answer-1", "motion"))
///     .text(" when interrupted.");
/// ```
#[derive(IntoElement)]
pub struct CitedText {
    id: ElementId,
    parts: Vec<Part>,
    style: StyleRefinement,
}

enum Part {
    Text(SharedString),
    Marker(Box<Citation>),
}

impl CitedText {
    /// An empty paragraph; add its parts in reading order. `id` lets a screen reader read the text,
    /// and must be unique among its siblings. It doesn't cover the markers, whose own ids must
    /// differ from those in the paragraphs beside it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            parts: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Adds words. Put a space before a marker, as around any word.
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.parts.push(Part::Text(text.into()));
        self
    }

    /// Adds a marker after the parts so far. A full stop right after it stays on the marker's line.
    pub fn citation(mut self, citation: Citation) -> Self {
        self.parts.push(Part::Marker(Box::new(citation)));
        self
    }
}

impl Styled for CitedText {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CitedText {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = div();
        root.style().refine(&self.style);
        let words = self.parts.iter().map(|part| match part {
            Part::Text(text) => text.to_string(),
            Part::Marker(marker) => marker.index.to_string(),
        });
        let words = SharedString::from(words.collect::<String>());
        let parts = self.parts.into_iter().map(|part| match part {
            Part::Text(text) => Piece::Text(text),
            // The box holds the marker's margins.
            Part::Marker(marker) => Piece::Marker(div().flex().child(*marker).into_any_element()),
        });
        // Beside the markers rather than around them, whose state must outlast a change of the words.
        root.child(
            div()
                .id(self.id)
                .absolute()
                .size_0()
                .role(Role::Label)
                .aria_value(words),
        )
        .child(Flow(parts.collect()))
    }
}

enum Piece {
    Text(SharedString),
    Marker(AnyElement),
}

struct Flow(Vec<Piece>);

/// Something a line can end before or after: a character or a marker.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Cell {
    piece: usize,
    /// Which character of the piece.
    index: usize,
    width: f32,
    blank: bool,
    /// Whether a line may start with it, and whether one must.
    may_start: bool,
    must_start: bool,
}

/// Cells of a line, as a range.
fn wrap(cells: &[Cell], width: Option<f32>) -> Vec<(usize, usize)> {
    let mut lines = Vec::new();
    let (mut start, mut used) = (0, 0.);
    // The last cell this line could end before, and the width up to there.
    let mut candidate = None;
    for (i, cell) in cells.iter().enumerate() {
        if i > start && cell.must_start {
            lines.push((start, i));
            (start, used, candidate) = (i, 0., None);
        } else if i > start && cell.may_start {
            candidate = Some((i, used));
        }
        let too_wide = |used: f32| {
            width.is_some_and(|width| !cell.blank && used + cell.width > width + 1. / 64.)
        };
        if too_wide(used)
            && let Some((at, before)) = candidate.take()
        {
            lines.push((start, at));
            (start, used) = (at, used - before);
        }
        used += cell.width;
    }
    lines.push((start, cells.len()));
    lines
}

struct Laid {
    /// By piece. `None` for markers.
    shaped: Vec<Option<Shaped>>,
    cells: Vec<Cell>,
    lines: Vec<(usize, usize)>,
    line_height: f32,
    /// Where the baseline of a line is, and the one of a marker's number in its box.
    baseline: f32,
    marker_baseline: f32,
}

impl Laid {
    /// The pieces of a line, each with its first and last character and where it starts.
    fn runs(&self, (start, end): (usize, usize)) -> Vec<(usize, usize, usize, f32)> {
        let mut runs: Vec<(usize, usize, usize, f32)> = Vec::new();
        let mut x = 0.;
        for cell in &self.cells[start..end] {
            match runs.last_mut() {
                Some(last) if last.0 == cell.piece => last.2 = cell.index + 1,
                _ => runs.push((cell.piece, cell.index, cell.index + 1, x)),
            }
            x += cell.width;
        }
        runs
    }
}

impl Element for Flow {
    type RequestLayoutState = Rc<RefCell<Laid>>;
    type PrepaintState = ();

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
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let style = window.text_style();
        let mut source = String::new();
        let mut cells = Vec::new();
        let mut starts = Vec::new();
        let mut shaped = Vec::new();
        for (piece, content) in self.0.iter_mut().enumerate() {
            let mut add = |at, index, width, blank| {
                starts.push(at);
                cells.push(Cell {
                    piece,
                    index,
                    width,
                    blank,
                    may_start: false,
                    must_start: false,
                });
            };
            match content {
                Piece::Text(content) => {
                    let line = text(content.clone()).shape(&style, window);
                    for (index, cluster) in line.clusters.iter().enumerate() {
                        let blank = content[cluster.start..cluster.end].trim().is_empty();
                        let width = cluster.right - cluster.x;
                        add(source.len() + cluster.start, index, width, blank);
                    }
                    source.push_str(content);
                    shaped.push(Some(line));
                }
                Piece::Marker(marker) => {
                    let space = size(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
                    let width = marker.layout_as_root(space, window, cx).width;
                    add(source.len(), 0, width.into(), false);
                    // Breaks around it are those around an image.
                    source.push('\u{fffc}');
                    shaped.push(None);
                }
            }
        }
        for (at, must) in opportunities(&source) {
            if let Ok(cell) = starts.binary_search(&at) {
                cells[cell].may_start = true;
                cells[cell].must_start = must;
            }
        }
        let line = text("").shape(&style, window);
        let mut number = style.clone();
        number.font_size = px(MARKER_SIZE).into();
        number.line_height = px(MARKER_SIZE).into();
        let number = text("").shape(&number, window);
        let laid = Rc::new(RefCell::new(Laid {
            shaped,
            cells,
            lines: Vec::new(),
            line_height: line.line_height,
            baseline: line.baseline,
            marker_baseline: MARKER_PADDING + number.baseline,
        }));
        let id = window.request_measured_layout(Style::default(), {
            let laid = laid.clone();
            move |known, available, window, _| {
                let width = known.width.map(f32::from).or(match available.width {
                    AvailableSpace::Definite(width) => Some(width.into()),
                    AvailableSpace::MinContent => Some(0.),
                    AvailableSpace::MaxContent => None,
                });
                let laid = &mut *laid.borrow_mut();
                laid.lines = wrap(&laid.cells, width);
                let widest = laid.lines.iter().map(|&(start, end)| {
                    let line = &laid.cells[start..end];
                    let trailing = line.iter().rev().take_while(|cell| cell.blank).count();
                    let words = &line[..line.len() - trailing];
                    words.iter().map(|cell| cell.width).sum()
                });
                let widest = widest.fold(0., f32::max);
                let scale = window.scale_factor();
                size(
                    px((widest * scale).ceil() / scale),
                    px(laid.line_height * laid.lines.len() as f32),
                )
            }
        });
        (id, laid)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        laid: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let laid = laid.borrow();
        for (nth, &line) in laid.lines.iter().enumerate() {
            for (piece, _, _, x) in laid.runs(line) {
                if let Some(Piece::Marker(marker)) = self.0.get_mut(piece) {
                    let baseline = laid.line_height * nth as f32 + laid.baseline;
                    let at = point(px(x), px(baseline - laid.marker_baseline));
                    marker.prepaint_at(bounds.origin + at, window, cx);
                }
            }
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        laid: &mut Self::RequestLayoutState,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let laid = laid.borrow();
        let style = window.text_style();
        for (nth, &line) in laid.lines.iter().enumerate() {
            for (piece, start, end, x) in laid.runs(line) {
                if let Some(shaped) = &laid.shaped[piece] {
                    let line = Line {
                        start,
                        end,
                        width: 0.,
                        ellipsis: false,
                    };
                    let baseline = laid.line_height * nth as f32 + laid.baseline;
                    let origin = bounds.origin + point(px(x), px(baseline));
                    beui_enhance::without_font_smoothing(|| {
                        paint_line(shaped, &line, origin, &style, window)
                    });
                } else if let Some(Piece::Marker(marker)) = self.0.get_mut(piece) {
                    marker.paint(window, cx);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cells(text: &str) -> Vec<Cell> {
        let mut cells: Vec<_> = text
            .chars()
            .enumerate()
            .map(|(index, c)| Cell {
                piece: 0,
                index,
                width: 10.,
                blank: c == ' ' || c == '\n',
                may_start: false,
                must_start: false,
            })
            .collect();
        for (at, must) in opportunities(text) {
            let at = text[..at].chars().count();
            if let Some(cell) = cells.get_mut(at) {
                cell.may_start = true;
                cell.must_start = must;
            }
        }
        cells
    }

    #[test]
    fn lines_break_between_words_and_around_markers() {
        // U+FFFC is a marker, which a full stop sticks to.
        let text = "aa bb \u{fffc}. cc";
        assert_eq!(wrap(&cells(text), None), [(0, 11)]);
        assert_eq!(wrap(&cells(text), Some(50.)), [(0, 6), (6, 11)]);
        assert_eq!(wrap(&cells(text), Some(70.)), [(0, 6), (6, 11)]);
        assert_eq!(wrap(&cells(text), Some(80.)), [(0, 9), (9, 11)]);
        assert_eq!(wrap(&cells(text), Some(0.)).len(), 4);
        assert_eq!(wrap(&cells("a\nb"), None), [(0, 2), (2, 3)]);
        assert_eq!(wrap(&[], Some(10.)), [(0, 0)]);
    }
}

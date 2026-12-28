use super::code::{CodeLine, code_line, code_part};
use crate::{prelude::*, text::Shaped};
use gpui::{
    AvailableSpace, Bounds, Element, Entity, GlobalElementId, InspectorElementId, LayoutId, Length,
    Style, TextStyle, relative,
};
use std::{ops::Range, panic::Location, rc::Rc};

/// The size of code and the height of a row of it, unless said otherwise.
const TYPE: (f32, f32) = (12., 20.);

type Row = Box<dyn Fn(usize, AnyElement, &App) -> AnyElement>;

/// Highlighted code of which only the lines in view are laid out, however long it is.
pub(crate) struct CodeRows {
    id: ElementId,
    lines: Rc<Vec<CodeLine>>,
    wrap: bool,
    gutter: f32,
    size: f32,
    line: f32,
    row: Row,
}

impl CodeRows {
    pub(crate) fn new(id: impl Into<ElementId>, lines: Rc<Vec<CodeLine>>) -> Self {
        Self {
            id: id.into(),
            lines,
            wrap: false,
            gutter: 0.,
            size: TYPE.0,
            line: TYPE.1,
            row: Box::new(|_, code, _| code),
        }
    }

    /// Wraps long lines instead of being as wide as the longest.
    pub(crate) fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// The size of the text and the height of a row.
    pub(crate) fn type_px(mut self, size: f32, line: f32) -> Self {
        (self.size, self.line) = (size, line);
        self
    }

    /// Puts each line, counted from 0, in what `row` makes of it, which must leave all but
    /// `gutter` pixels of the width to the code and not change its height.
    pub(crate) fn row(
        mut self,
        gutter: f32,
        row: impl Fn(usize, AnyElement, &App) -> AnyElement + 'static,
    ) -> Self {
        self.gutter = gutter;
        self.row = Box::new(row);
        self
    }
}

impl CodeRows {
    fn text_style(&self, window: &Window) -> TextStyle {
        let mut style = window.text_style();
        style.font_family = crate::font::MONO.into();
        style.font_size = px(self.size).into();
        style.line_height = px(self.line).into();
        style
    }
}

/// Of a line with more bytes than this only what is in view is shaped.
const LONG: usize = 1000;
/// How many characters of one that doesn't wrap are shaped together.
const TOGETHER: usize = 200;

struct WrappedLine {
    text: SharedString,
    rows: usize,
    /// How wide the widest row is.
    width: f32,
    /// Where each row of a long line starts, in bytes, and its end.
    starts: Vec<usize>,
}

/// How the lines wrap at one width.
struct Wrapped {
    width: f32,
    lines: Vec<WrappedLine>,
}

impl Wrapped {
    fn rows(&self) -> impl Iterator<Item = usize> {
        self.lines.iter().map(|line| line.rows)
    }
}

/// A long line that doesn't wrap.
struct Ruler {
    text: SharedString,
    /// Where every so many characters of it are, in bytes and in pixels, and its end.
    marks: Vec<(usize, f32)>,
}

/// The widths that a layout asks about: its own, and the narrowest and widest it could be.
const WIDTHS: usize = 4;

#[derive(Default)]
pub(crate) struct Wraps {
    /// The most recently used width first.
    widths: Vec<Wrapped>,
    /// Of the lines that were drawn last.
    rulers: Vec<Ruler>,
}

impl Wraps {
    /// Only lines that changed are laid out for this.
    fn at(
        &mut self,
        width: f32,
        lines: &[CodeLine],
        style: &TextStyle,
        window: &mut Window,
        cx: &App,
    ) -> &Wrapped {
        let known = self.widths.iter().position(|known| known.width == width);
        let mut known = match known {
            Some(at) => self.widths.remove(at),
            None => Wrapped {
                width,
                lines: Vec::new(),
            },
        };
        let same = known.lines.iter().zip(lines);
        let same = same.take_while(|(known, line)| known.text == *line.text());
        known.lines.truncate(same.count());
        for line in &lines[known.lines.len()..] {
            let shaped = code_line(line, cx).break_words().shape(style, window);
            let rows = shaped.wrap(Some(width).filter(|width| width.is_finite()), None);
            let starts = if line.text().len() > LONG {
                let starts = rows.iter().map(|row| row.start).chain([usize::MAX]);
                starts.map(|start| place(&shaped, start).0).collect()
            } else {
                Vec::new()
            };
            known.lines.push(WrappedLine {
                text: line.text().clone(),
                rows: rows.len(),
                width: rows.iter().map(|row| row.width).fold(0., f32::max),
                starts,
            });
        }
        self.widths.insert(0, known);
        self.widths.truncate(WIDTHS);
        &self.widths[0]
    }

    /// The marks of `line`, which is only shaped if it wasn't there before.
    fn ruler(
        &mut self,
        line: &CodeLine,
        style: &TextStyle,
        window: &mut Window,
        cx: &App,
    ) -> Ruler {
        let known = self.rulers.iter();
        let known = known
            .enumerate()
            .find(|(_, known)| known.text == *line.text());
        if let Some((at, _)) = known {
            return self.rulers.swap_remove(at);
        }
        let shaped = code_line(line, cx).shape(style, window);
        let marks = (0..shaped.clusters.len()).step_by(TOGETHER);
        Ruler {
            text: line.text().clone(),
            marks: marks
                .chain([usize::MAX])
                .map(|at| place(&shaped, at))
                .collect(),
        }
    }
}

/// Where a cluster starts, in bytes and in pixels, or for one that isn't there the last one ends.
fn place(shaped: &Shaped, at: usize) -> (usize, f32) {
    let clusters = &shaped.clusters;
    clusters.get(at).map_or_else(
        || {
            clusters
                .last()
                .map_or((0, 0.), |last| (last.end, last.right))
        },
        |cluster| (cluster.start, cluster.x),
    )
}

/// The part of a long line that shows between `left` and `right`.
fn cut(
    line: &CodeLine,
    marks: &[(usize, f32)],
    height: f32,
    [left, right]: [f32; 2],
    cx: &App,
) -> AnyElement {
    let start = marks.partition_point(|mark| mark.1 <= left).max(1) - 1;
    let end = marks.partition_point(|mark| mark.1 < right).max(start);
    let end = end.min(marks.len() - 1);
    let shown = code_part(line, marks[start].0..marks[end].0, cx).nowrap();
    div()
        .relative()
        .flex_none()
        .w(px(marks[marks.len() - 1].1))
        .h(px(height))
        .child(
            div()
                .absolute()
                .top_0()
                .left(px(marks[start].1))
                .child(shown),
        )
        .into_any_element()
}

/// The rows of a long line that show between `top` and `bottom`.
fn cut_rows(
    line: &CodeLine,
    starts: &[usize],
    height: f32,
    [top, bottom]: [f32; 2],
    cx: &App,
) -> AnyElement {
    let count = starts.len() - 1;
    let start = ((top / height).max(0.) as usize).min(count);
    let end = ((bottom / height).max(0.).ceil() as usize).clamp(start, count);
    // From where a row starts it wraps as the whole line does.
    let shown = code_part(line, starts[start]..starts[end], cx).break_words();
    let place = div().absolute().left_0().top(px(start as f32 * height));
    div()
        .relative()
        .w_full()
        .h(px(count as f32 * height))
        .child(place.w_full().child(shown))
        .into_any_element()
}

/// The lines between `top` and `bottom`, and where the first of them starts.
fn visible(
    line: f32,
    top: f32,
    bottom: f32,
    rows: impl Iterator<Item = usize>,
) -> (Range<usize>, f32) {
    let (mut y, mut above) = (0., 0.);
    let (mut start, mut end) = (0, 0);
    for (index, rows) in rows.enumerate() {
        let next = y + rows as f32 * line;
        if next <= top {
            (start, above) = (index + 1, next);
        } else if y < bottom {
            end = index + 1;
        } else {
            break;
        }
        y = next;
    }
    (start..end.max(start), above)
}

impl Element for CodeRows {
    type RequestLayoutState = Entity<Wraps>;
    type PrepaintState = Vec<AnyElement>;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn a11y_role(&self) -> Option<gpui::Role> {
        Some(gpui::Role::Code)
    }

    fn write_a11y_info(&self, node: &mut gpui::accesskit::Node) {
        let lines = self.lines.iter().map(|line| line.text().as_ref());
        node.set_value(lines.collect::<Vec<_>>().join("\n"));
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
    ) -> (LayoutId, Entity<Wraps>) {
        let wraps = window.use_keyed_state("wraps", cx, |_, _| Wraps::default());
        let mut style = Style::default();
        if !self.wrap {
            let font = gpui::font(crate::font::MONO);
            let font = window.text_system().resolve_font(&font);
            let column = window.text_system().em_advance(font, px(self.size));
            let columns = self.lines.iter().map(CodeLine::columns).max();
            let width = column.map_or(0., f32::from) * columns.unwrap_or(0) as f32;
            style.size.width = relative(1.).into();
            style.min_size.width = Length::from(px(width + self.gutter));
            style.size.height = px(self.line * self.lines.len() as f32).into();
            return (window.request_layout(style, [], cx), wraps);
        }
        let text = self.text_style(window);
        let (lines, gutter, line) = (self.lines.clone(), self.gutter, self.line);
        let cache = wraps.clone();
        let id = window.request_measured_layout(style, move |known, available, window, cx| {
            let width = known.width.map_or(
                match available.width {
                    AvailableSpace::Definite(width) => f32::from(width),
                    AvailableSpace::MinContent => 0.,
                    AvailableSpace::MaxContent => f32::INFINITY,
                },
                f32::from,
            );
            let room = (width - gutter).max(0.);
            cache.update(cx, |wraps, cx| {
                let wrapped = wraps.at(room, &lines, &text, window, cx);
                let widest = wrapped
                    .lines
                    .iter()
                    .map(|line| line.width)
                    .fold(0., f32::max);
                let rows: usize = wrapped.rows().sum();
                size(px(widest + gutter), px(line * rows as f32))
            })
        });
        (id, wraps)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        wraps: &mut Entity<Wraps>,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let mask = window.content_mask().bounds;
        let top = f32::from(mask.top() - bounds.top());
        let bottom = f32::from(mask.bottom() - bounds.top());
        let (shown, mut y) = if self.wrap {
            let room = (f32::from(bounds.size.width) - self.gutter).max(0.);
            wraps.update(cx, |wraps, cx| {
                let text = self.text_style(window);
                let wrapped = wraps.at(room, &self.lines, &text, window, cx);
                visible(self.line, top, bottom, wrapped.rows())
            })
        } else {
            visible(self.line, top, bottom, self.lines.iter().map(|_| 1))
        };
        let space = size(
            AvailableSpace::Definite(bounds.size.width),
            AvailableSpace::MinContent,
        );
        let mut rows = Vec::with_capacity(shown.len());
        let text = self.text_style(window);
        let across = [
            f32::from(mask.left() - bounds.left()) - self.gutter,
            f32::from(mask.right() - bounds.left()),
        ];
        let mut rulers = Vec::new();
        for index in shown {
            let line = &self.lines[index];
            let code = match (self.wrap, line.text().len() > LONG) {
                (true, true) => {
                    let starts = &wraps.read(cx).widths[0].lines[index].starts;
                    cut_rows(line, starts, self.line, [top - y, bottom - y], cx)
                }
                (true, false) => code_line(line, cx).break_words().into_any_element(),
                (false, true) => {
                    let ruler = wraps.update(cx, |wraps, cx| wraps.ruler(line, &text, window, cx));
                    let code = cut(line, &ruler.marks, self.line, across, cx);
                    rulers.push(ruler);
                    code
                }
                (false, false) => code_line(line, cx).nowrap().into_any_element(),
            };
            let row = (self.row)(index, code, cx);
            let mut row = div()
                .w_full()
                .mono()
                .type_px(self.size, self.line)
                .child(row)
                .into_any_element();
            let size = row.layout_as_root(space, window, cx);
            row.prepaint_at(bounds.origin + point(px(0.), px(y)), window, cx);
            y += f32::from(size.height);
            rows.push(row);
        }
        wraps.update(cx, |wraps, _| wraps.rulers = rulers);
        rows
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Entity<Wraps>,
        rows: &mut Vec<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) {
        for row in rows {
            row.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_lines_in_view_are_drawn() {
        let ones = |count| std::iter::repeat_n(1, count);
        assert_eq!(visible(20., 0., 100., ones(3)), (0..3, 0.));
        assert_eq!(visible(20., 1010., 1110., ones(1000)), (50..56, 1000.));
        // Scrolled past the end, as when code is replaced by less.
        assert_eq!(visible(20., 1000., 1100., ones(3)).0, 3..3);
        assert_eq!(visible(20., -300., -100., ones(3)).0, 0..0);
        assert_eq!(
            visible(20., 120., 300., [5, 5, 30, 1].into_iter()),
            (1..3, 100.)
        );
    }

    #[gpui::test]
    fn the_part_of_a_long_line_in_view_is_where_it_was(cx: &mut gpui::TestAppContext) {
        use crate::shared::agent::{CodeLanguage, highlight, stage};
        let cx = stage::stage(stage::Blank, |_, _, _| div().into_any_element(), cx);
        let code = "{\"naïve\":\t\"some 字 words 🎉\", \"b\": [1, true]},\r ".repeat(80);
        let lines = highlight(&code, CodeLanguage::Json);
        cx.update(|window, cx| {
            let style = CodeRows::new("rows", lines.clone()).text_style(window);
            let shape = |range, window: &mut Window| {
                let part = code_part(&lines[0], range, cx).break_words();
                part.shape(&style, window)
            };
            let whole = shape(0..usize::MAX, window);
            let mut wraps = Wraps::default();
            for width in [60., 333., 1200.] {
                let line = &wraps.at(width, &lines, &style, window, cx).lines[0];
                assert_eq!(line.starts.len(), line.rows + 1);
                for (row, &start) in line.starts[..line.rows].iter().enumerate() {
                    let rest = shape(start..usize::MAX, window).wrap(Some(width), None);
                    assert_eq!(rest.len(), line.rows - row, "row {row} at {width}");
                }
            }
            let marks = wraps.ruler(&lines[0], &style, window, cx).marks;
            assert_eq!(marks.last(), Some(&place(&whole, usize::MAX)));
            for mark in marks.windows(2) {
                let part = shape(mark[0].0..mark[1].0, window);
                let width = place(&part, usize::MAX).1;
                // The sum of 20,000 widths is a little off.
                assert!((mark[0].1 + width - mark[1].1).abs() < 0.5);
            }
        });
    }
}

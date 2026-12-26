use super::code::{CodeLine, code_line};
use crate::prelude::*;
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

/// How the lines wrap at one width.
#[derive(Clone)]
struct Wrapped {
    width: f32,
    /// The text of each line, how many rows it takes and how wide the widest is.
    lines: Vec<(SharedString, usize, f32)>,
}

impl Wrapped {
    fn rows(&self) -> impl Iterator<Item = usize> {
        self.lines.iter().map(|&(_, rows, _)| rows)
    }
}

/// The widths that a layout asks about: its own, and the narrowest and widest it could be.
const WIDTHS: usize = 4;

/// The most recently used width first.
#[derive(Default)]
pub(crate) struct Wraps(Vec<Wrapped>);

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
        let known = self.0.iter().position(|known| known.width == width);
        let mut known = match known {
            Some(at) => self.0.remove(at),
            None => Wrapped {
                width,
                lines: Vec::new(),
            },
        };
        let same = known.lines.iter().zip(lines);
        let same = same.take_while(|(known, line)| known.0 == *line.text());
        known.lines.truncate(same.count());
        for line in &lines[known.lines.len()..] {
            let shaped = code_line(line, cx).break_words().shape(style, window);
            let rows = shaped.wrap(Some(width).filter(|width| width.is_finite()), None);
            let widest = rows.iter().map(|row| row.width).fold(0., f32::max);
            known.lines.push((line.text().clone(), rows.len(), widest));
        }
        self.0.insert(0, known);
        self.0.truncate(WIDTHS);
        &self.0[0]
    }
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
                let widest = wrapped.lines.iter().map(|line| line.2).fold(0., f32::max);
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
        for index in shown {
            let code = code_line(&self.lines[index], cx);
            let code = if self.wrap {
                code.break_words()
            } else {
                code.nowrap()
            };
            let row = (self.row)(index, code.into_any_element(), cx);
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
}

//! A paragraph that can grow by the character without being laid out again.

use crate::{
    interaction::focus_visible,
    line_break::opportunities,
    prelude::*,
    shadow::browser_ring,
    text::{Line, Shaped, paint_line},
};
use beui_enhance::without_font_smoothing;
use gpui::{
    AvailableSpace, Bounds, Element, Entity, GlobalElementId, InspectorElementId, LayoutId, Role,
    Style, TextStyle, fill,
};
use std::{ops::Range, panic::Location, rc::Rc};

/// Text with links and code in it, which may be growing. Strings turn into it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResponseText {
    source: String,
    parts: Vec<Part>,
}

#[derive(Clone, Debug, PartialEq)]
struct Part {
    /// Where it starts and ends in the source.
    range: Range<usize>,
    kind: Kind,
}

#[derive(Clone, Debug, PartialEq)]
enum Kind {
    Text,
    Code,
    Link(SharedString),
}

impl ResponseText {
    /// Empty. Add parts in reading order with [`text`](Self::text), [`code`](Self::code) and
    /// [`link`](Self::link).
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds words. They break where they have a line break.
    pub fn text(self, text: impl AsRef<str>) -> Self {
        self.push(text.as_ref(), Kind::Text)
    }

    /// Adds a name from code, on a tint.
    pub fn code(self, code: impl AsRef<str>) -> Self {
        self.push(code.as_ref(), Kind::Code)
    }

    /// Adds a link that opens `url` in the browser.
    pub fn link(self, label: impl AsRef<str>, url: impl Into<SharedString>) -> Self {
        self.push(label.as_ref(), Kind::Link(url.into()))
    }

    fn push(mut self, text: &str, kind: Kind) -> Self {
        if !text.is_empty() {
            let start = self.source.len();
            self.source.push_str(text);
            let range = start..self.source.len();
            self.parts.push(Part { range, kind });
        }
        self
    }
}

impl ResponseText {
    pub(crate) fn as_str(&self) -> &str {
        &self.source
    }

    pub(crate) fn has_links(&self) -> bool {
        self.parts
            .iter()
            .any(|part| matches!(part.kind, Kind::Link(_)))
    }
}

impl<T: Into<SharedString>> From<T> for ResponseText {
    fn from(text: T) -> Self {
        Self::new().text(text.into())
    }
}

/// On both sides of code.
const CODE_PADDING: f32 = 4.;

/// A piece of a line, from one part.
struct Piece {
    part: usize,
    shaped: Rc<Shaped>,
    clusters: Range<usize>,
    /// Where its box starts and ends in the line, and where its glyphs start.
    left: f32,
    right: f32,
    x: f32,
}

struct Row {
    /// Where it starts in the source.
    start: usize,
    pieces: Vec<Piece>,
    width: f32,
    top: f32,
    height: f32,
    /// From its top.
    baseline: f32,
}

/// A character, and what a line needs to know of it.
struct Cell {
    /// Where it is in the source.
    at: usize,
    piece: usize,
    cluster: usize,
    /// The padding before it, and its width with the padding around it.
    before: f32,
    width: f32,
    blank: bool,
    breaks: Option<bool>,
}

/// Cells of a line, as ranges.
fn wrap(cells: &[Cell], width: f32) -> Vec<Range<usize>> {
    let mut lines = Vec::new();
    let (mut start, mut used) = (0, 0.);
    // The last cell this line could end before, and the width up to there.
    let mut candidate = None;
    for (i, cell) in cells.iter().enumerate() {
        match cell.breaks {
            Some(true) if i > start => {
                lines.push(start..i);
                (start, used, candidate) = (i, 0., None);
            }
            Some(_) if i > start => candidate = Some((i, used)),
            _ => {}
        }
        // Spaces hang over the edge.
        if !cell.blank
            && used + cell.width > width + 1. / 64.
            && let Some((at, before)) = candidate.take()
        {
            lines.push(start..at);
            (start, used) = (at, used - before);
        }
        used += cell.width;
    }
    lines.push(start..cells.len());
    lines
}

fn styled(kind: &Kind, style: &TextStyle, window: &Window) -> TextStyle {
    let mut style = style.clone();
    match kind {
        Kind::Text => {}
        Kind::Link(_) => style.font_weight = gpui::FontWeight::MEDIUM,
        Kind::Code => {
            let rem = window.rem_size();
            let line = style.line_height.to_pixels(style.font_size, rem);
            style.font_family = crate::font::MONO.into();
            style.font_size = (style.font_size.to_pixels(rem) * 0.9).into();
            style.line_height = line.into();
        }
    }
    style
}

/// A paragraph laid out at one width.
struct Laid {
    text: Rc<ResponseText>,
    style: TextStyle,
    width: f32,
    rows: Vec<Row>,
}

impl Laid {
    /// Lays out `text`, but keeps the lines at its start that are the same as `before`.
    fn new(
        before: Option<Self>,
        text: &Rc<ResponseText>,
        style: &TextStyle,
        width: f32,
        window: &mut Window,
    ) -> Self {
        let mut rows = Vec::new();
        if let Some(before) = before
            && before.width == width
            && before.style == *style
        {
            let same = same(&before.text, text);
            rows = before.rows;
            rows.truncate(rows.partition_point(|row| row.start <= same));
        }
        // More of a word may not fit where its start did, so the last line is done again. So is the
        // one before it, where the end of code may have room once the padding after it moves on.
        rows.pop();
        let start = rows.pop().map_or(0, |row| row.start);
        let top = rows.last().map_or(0., |row: &Row| row.top + row.height);
        rows.extend(lay_out(text, start, top, style, width, window));
        Self {
            text: text.clone(),
            style: style.clone(),
            width,
            rows,
        }
    }

    fn height(&self) -> f32 {
        self.rows.last().map_or(0., |row| row.top + row.height)
    }
}

/// How many bytes both start with, in the same parts.
fn same(a: &ResponseText, b: &ResponseText) -> usize {
    let bytes = a.source.bytes().zip(b.source.bytes());
    let same = bytes.take_while(|(a, b)| a == b).count();
    let mut parts = a.parts.iter().zip(&b.parts);
    parts.find(|(a, b)| a != b).map_or(same, |(a, b)| {
        let parts = if a.kind == b.kind {
            a.range.end.min(b.range.end)
        } else {
            a.range.start
        };
        same.min(parts)
    })
}

/// `text` in pieces, because the time to shape one grows with the square of its length. They end
/// where letters don't affect each other: after a space, and before Chinese, Japanese and Korean.
fn chunks(mut text: &str) -> impl Iterator<Item = &str> {
    const LONG: usize = 512;
    std::iter::from_fn(move || {
        let end = text.char_indices().find_map(|(at, c)| match c {
            _ if at < LONG => None,
            '\u{3041}'..='\u{3096}' | '\u{30a1}'..='\u{30fa}' => Some(at),
            '\u{3400}'..='\u{9fff}' | '\u{ac00}'..='\u{d7a3}' => Some(at),
            c if c.is_whitespace() => Some(at + c.len_utf8()),
            _ => None,
        });
        let (chunk, rest) = text.split_at(end.unwrap_or(text.len()));
        text = rest;
        (!chunk.is_empty()).then_some(chunk)
    })
}

/// Adds the characters of `content`, which starts at `at` in the source, with `padding` before the
/// first and after the last.
fn add_cells(
    cells: &mut Vec<Cell>,
    shaped: &Shaped,
    content: &str,
    at: usize,
    piece: usize,
    padding: [f32; 2],
) {
    let count = shaped.clusters.len();
    let new = shaped.clusters.iter().enumerate().map(|(nth, cluster)| {
        let before = if nth == 0 { padding[0] } else { 0. };
        let after = if nth + 1 == count { padding[1] } else { 0. };
        Cell {
            at: at + cluster.start,
            piece,
            cluster: nth,
            before,
            width: before + cluster.right - cluster.x + after,
            blank: content[cluster.start..cluster.end].trim().is_empty(),
            breaks: None,
        }
    });
    cells.extend(new);
}

/// The lines of `text` from `start` on.
fn lay_out(
    text: &ResponseText,
    start: usize,
    mut top: f32,
    style: &TextStyle,
    width: f32,
    window: &mut Window,
) -> Vec<Row> {
    let plain = crate::text::text("").shape(style, window);
    let mut cells = Vec::new();
    let mut pieces = Vec::new();
    for (part, Part { range, kind }) in text.parts.iter().enumerate() {
        if range.end <= start {
            continue;
        }
        // Code that goes on from the line before has no padding there.
        let starts_here = range.start >= start;
        let from = range.start.max(start);
        let style = styled(kind, style, window);
        if *kind == Kind::Text {
            let mut at = from;
            for chunk in chunks(&text.source[from..range.end]) {
                let shaped = crate::text::text(chunk.to_owned()).shape(&style, window);
                add_cells(&mut cells, &shaped, chunk, at, pieces.len(), [0.; 2]);
                pieces.push((part, Rc::new(shaped)));
                at += chunk.len();
            }
            continue;
        }
        let content = &text.source[from..range.end];
        let shaped = crate::text::text(content.to_owned()).shape(&style, window);
        let padding = if *kind == Kind::Code {
            CODE_PADDING
        } else {
            0.
        };
        let before = if starts_here { padding } else { 0. };
        add_cells(
            &mut cells,
            &shaped,
            content,
            from,
            pieces.len(),
            [before, padding],
        );
        pieces.push((part, Rc::new(shaped)));
    }
    for (at, must) in opportunities(&text.source[start..]) {
        if let Ok(cell) = cells.binary_search_by_key(&(start + at), |cell| cell.at) {
            cells[cell].breaks = Some(must);
        }
    }
    let mut rows = Vec::new();
    for line in wrap(&cells, width) {
        let first = cells.get(line.start);
        let mut row = Row {
            start: first.map_or(text.source.len(), |cell| cell.at),
            pieces: Vec::new(),
            width: 0.,
            top,
            height: 0.,
            baseline: plain.baseline,
        };
        let mut below = plain.line_height - plain.baseline;
        let mut x = 0.;
        for cell in &cells[line] {
            let (part, shaped) = &pieces[cell.piece];
            let right = x + cell.width;
            match row.pieces.last_mut() {
                Some(last) if last.part == *part && Rc::ptr_eq(&last.shaped, shaped) => {
                    (last.right, last.clusters.end) = (right, cell.cluster + 1);
                }
                _ => {
                    row.baseline = row.baseline.max(shaped.baseline);
                    below = below.max(shaped.line_height - shaped.baseline);
                    row.pieces.push(Piece {
                        part: *part,
                        shaped: shaped.clone(),
                        clusters: cell.cluster..cell.cluster + 1,
                        left: x,
                        right,
                        x: x + cell.before,
                    });
                }
            }
            x = right;
            if !cell.blank {
                row.width = x;
            }
        }
        // The space it was broken at is not part of any box.
        for piece in &mut row.pieces {
            piece.right = piece.right.min(row.width).max(piece.left);
        }
        row.height = row.baseline + below;
        top += row.height;
        rows.push(row);
    }
    rows
}

/// The widths that a layout asks about: its own, and the narrowest and widest it could be.
const WIDTHS: usize = 3;

/// The most recently used width first.
#[derive(Default)]
pub(crate) struct Known(Vec<Laid>);

impl Known {
    fn at(
        &mut self,
        text: &Rc<ResponseText>,
        style: &TextStyle,
        width: f32,
        window: &mut Window,
    ) -> &Laid {
        let known = self.0.iter().position(|laid| laid.width == width);
        let laid = match known.map(|at| self.0.remove(at)) {
            Some(laid) if laid.text == *text && laid.style == *style => laid,
            before => Laid::new(before, text, style, width, window),
        };
        self.0.insert(0, laid);
        self.0.truncate(WIDTHS);
        &self.0[0]
    }
}

/// Lays `text` out in the style around it.
pub(crate) struct Flow {
    id: ElementId,
    text: Rc<ResponseText>,
}

impl Flow {
    pub(crate) fn new(id: impl Into<ElementId>, text: ResponseText) -> Self {
        Self {
            id: id.into(),
            text: Rc::new(text),
        }
    }
}

fn link(
    nth: usize,
    label: String,
    url: SharedString,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    window.with_id(("link", nth), |window| {
        let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true));
        let focus = focus.read(cx).clone();
        let ringed = focus_visible("ring", &focus, window, cx);
        div()
            .id(("link", nth))
            .track_focus(&focus)
            .role(Role::Link)
            .aria_label(label)
            .relative()
            .size_full()
            .cursor_pointer()
            .on_click(move |_, _, cx| crate::interaction::open_web_link(&url, cx))
            .when(ringed, |this| this.child(browser_ring(px(3.), 1.)))
            .into_any_element()
    })
}

/// How far a font reaches above and below its baseline, on whole device pixels as in Chromium.
fn reach(style: &TextStyle, window: &Window) -> (f32, f32) {
    let texts = window.text_system();
    let font = texts.resolve_font(&style.font());
    let size = style.font_size.to_pixels(window.rem_size());
    let scale = window.scale_factor();
    let round = |x: Pixels| (f32::from(x).abs() * scale).round() / scale;
    (
        round(texts.ascent(font, size)),
        round(texts.descent(font, size)),
    )
}

/// The rows that are not cut off by what is around them.
fn visible<'a>(rows: &'a [Row], bounds: Bounds<Pixels>, window: &Window) -> &'a [Row] {
    let mask = window.content_mask().bounds;
    let top = f32::from(mask.top() - bounds.top());
    let bottom = f32::from(mask.bottom() - bounds.top());
    let start = rows.partition_point(|row| row.top + row.height <= top);
    let end = rows.partition_point(|row| row.top < bottom);
    &rows[start..end.max(start)]
}

impl Element for Flow {
    type RequestLayoutState = Entity<Known>;
    type PrepaintState = Vec<AnyElement>;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn a11y_role(&self) -> Option<Role> {
        Some(Role::Label)
    }

    fn write_a11y_info(&self, node: &mut gpui::accesskit::Node) {
        node.set_value(self.text.source.as_str());
        if let Some(live) = crate::text::live() {
            node.set_live(live);
        }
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
    ) -> (LayoutId, Entity<Known>) {
        let known = window.use_keyed_state("known", cx, |_, _| Known::default());
        let (text, style, cache) = (self.text.clone(), window.text_style(), known.clone());
        let id =
            window.request_measured_layout(Style::default(), move |size, space, window, cx| {
                let width = size.width.map_or(
                    match space.width {
                        AvailableSpace::Definite(width) => f32::from(width),
                        AvailableSpace::MinContent => 0.,
                        AvailableSpace::MaxContent => f32::INFINITY,
                    },
                    f32::from,
                );
                cache.update(cx, |known, _| {
                    let laid = known.at(&text, &style, width, window);
                    let widest = laid.rows.iter().map(|row| row.width).fold(0., f32::max);
                    let scale = window.scale_factor();
                    gpui::size(px((widest * scale).ceil() / scale), px(laid.height()))
                })
            });
        (id, known)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        known: &mut Entity<Known>,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        if !bounds.intersects(&window.content_mask().bounds) {
            return Vec::new();
        }
        let style = window.text_style();
        let width = f32::from(bounds.size.width);
        let mut places: Vec<(usize, Bounds<Pixels>)> = Vec::new();
        known.update(cx, |known, _| {
            let laid = known.at(&self.text, &style, width, window);
            let bold = styled(&Kind::Link(SharedString::default()), &style, window);
            let (above, below) = reach(&bold, window);
            for row in visible(&laid.rows, bounds, window) {
                for piece in &row.pieces {
                    if let Kind::Link(_) = self.text.parts[piece.part].kind {
                        let y = row.top + row.baseline - above;
                        let origin = bounds.origin + point(px(piece.left), px(y));
                        let size = size(px(piece.right - piece.left), px(above + below));
                        places.push((piece.part, Bounds::new(origin, size)));
                    }
                }
            }
        });
        // shortcut: Tab only reaches links in view; keep all of them as elements if that matters.
        let mut links = Vec::new();
        for (nth, (part, place)) in places.into_iter().enumerate() {
            let Part { range, kind } = &self.text.parts[part];
            let Kind::Link(url) = kind else { continue };
            // A link that wraps has a box on each of its lines.
            let label = self.text.source[range.clone()].to_owned();
            let mut link = link(nth, label, url.clone(), window, cx);
            let space = place.size.map(AvailableSpace::Definite);
            link.prepaint_as_root(place.origin, space, window, cx);
            links.push(link);
        }
        links
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        known: &mut Entity<Known>,
        links: &mut Vec<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if !bounds.intersects(&window.content_mask().bounds) {
            return;
        }
        let style = window.text_style();
        let muted = cx.theme().muted;
        let width = f32::from(bounds.size.width);
        known.update(cx, |known, _| {
            let laid = known.at(&self.text, &style, width, window);
            let (above, below) = reach(&styled(&Kind::Code, &style, window), window);
            for row in visible(&laid.rows, bounds, window) {
                let baseline = row.top + row.baseline;
                let at = |x: f32, y: f32| bounds.origin + point(px(x), px(baseline + y));
                for piece in &row.pieces {
                    let width = px(piece.right - piece.left);
                    match self.text.parts[piece.part].kind {
                        Kind::Code => {
                            let size = size(width, px(above + below + 4.));
                            let tint = Bounds::new(at(piece.left, -above - 2.), size);
                            // Where a line broke it, it is cut straight.
                            let starts = piece.clusters.start == 0 && piece.x > piece.left;
                            let ends = piece.clusters.end == piece.shaped.clusters.len();
                            let round = |round: bool| px(if round { 4. } else { 0. });
                            window.paint_quad(fill(tint, muted).corner_radii(gpui::Corners {
                                top_left: round(starts),
                                bottom_left: round(starts),
                                top_right: round(ends),
                                bottom_right: round(ends),
                            }));
                        }
                        Kind::Link(_) => {
                            let line = Bounds::new(at(piece.left, 4.), size(width, px(1.)));
                            window.paint_quad(fill(line, style.color));
                        }
                        Kind::Text => {}
                    }
                    let line = Line {
                        start: piece.clusters.start,
                        end: piece.clusters.end,
                        width: 0.,
                        ellipsis: false,
                    };
                    without_font_smoothing(|| {
                        paint_line(&piece.shaped, &line, at(piece.x, 0.), &style, window);
                    });
                }
            }
        });
        for link in links {
            link.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::agent::stage::{Blank, stage};

    const WORDS: &str = "Words of all sizes, some hyphenated-together or\nwith émojis 🎉 in them. ";

    fn sample() -> ResponseText {
        ResponseText::new()
            .text(WORDS)
            .link("a link over some words", "https://a.b")
            .text(" and ")
            .code("code with spaces in it")
            .text(WORDS)
            .code("end")
    }

    /// The first `end` bytes, as if the rest had not come yet.
    fn cut(text: &ResponseText, end: usize) -> ResponseText {
        text.parts.iter().fold(ResponseText::new(), |cut, part| {
            let range = part.range.start.min(end)..part.range.end.min(end);
            cut.push(&text.source[range], part.kind.clone())
        })
    }

    fn describe(laid: &Laid) -> Vec<String> {
        let row = |row: &Row| {
            let pieces = row.pieces.iter();
            let pieces = pieces.map(|p| format!("{} {:.2} {:.2}", p.part, p.left, p.right));
            let pieces: Vec<_> = pieces.collect();
            format!("{} {} {} {pieces:?}", row.start, row.top, row.height)
        };
        laid.rows.iter().map(row).collect()
    }

    #[gpui::test]
    fn streamed_text_ends_up_the_same(cx: &mut gpui::TestAppContext) {
        let cx = stage(Blank, |_, _, _| div().into_any_element(), cx);
        cx.update(|window, _| {
            let (text, style) = (sample(), window.text_style());
            for width in [0., 90., 200., f32::INFINITY] {
                let mut known = Known::default();
                for end in (0..=text.source.len()).filter(|end| text.source.is_char_boundary(*end))
                {
                    let part = Rc::new(cut(&text, end));
                    let streamed = describe(known.at(&part, &style, width, window));
                    let whole = Laid::new(None, &part, &style, width, window);
                    assert_eq!(streamed, describe(&whole), "{width} {:?}", part.source);
                }
                // And when something else takes its place.
                let other = Rc::new(ResponseText::new().code(WORDS).text("more"));
                let changed = describe(known.at(&other, &style, width, window));
                let whole = Laid::new(None, &other, &style, width, window);
                assert_eq!(changed, describe(&whole));
            }
        });
    }

    #[gpui::test]
    fn code_that_grows_fills_the_line_it_started_on(cx: &mut gpui::TestAppContext) {
        let cx = stage(Blank, |_, _, _| div().into_any_element(), cx);
        cx.update(|window, _| {
            let style = window.text_style();
            let code = Rc::new(ResponseText::new().code("git log --all -n 5"));
            for width in (20..200).map(|width| width as f32) {
                let expected = describe(&Laid::new(None, &code, &style, width, window));
                for (end, _) in code.source.char_indices() {
                    let mut known = Known::default();
                    known.at(&Rc::new(cut(&code, end)), &style, width, window);
                    let grown = describe(known.at(&code, &style, width, window));
                    assert_eq!(grown, expected, "from {end} at {width}");
                }
            }
        });
    }

    #[test]
    fn chunks_are_short_and_whole() {
        for text in [WORDS.repeat(20), "字".repeat(600), "한국어".repeat(300)] {
            let parts: Vec<_> = chunks(&text).collect();
            assert_eq!(parts.concat(), text);
            assert!(parts.len() > 1 && parts.iter().all(|part| part.len() < 600));
        }
        // What has no place to part stays whole.
        assert_eq!(chunks(&"a".repeat(2000)).count(), 1);
        assert_eq!(chunks("").count(), 0);
    }

    #[gpui::test]
    fn only_the_end_of_a_long_text_is_laid_out_again(cx: &mut gpui::TestAppContext) {
        let cx = stage(Blank, |_, _, _| div().into_any_element(), cx);
        cx.update(|window, _| {
            let (style, mut known) = (window.text_style(), Known::default());
            let long = Rc::new(ResponseText::new().text(WORDS.repeat(700)));
            assert!(long.source.len() > 50_000);
            let shaped = |laid: &Laid| -> Vec<_> {
                let pieces = laid.rows.iter().flat_map(|row| &row.pieces);
                pieces.map(|piece| piece.shaped.clone()).collect()
            };
            let before = shaped(known.at(&long, &style, 300., window));
            let more = format!("{}and more", long.source);
            let more = Rc::new(ResponseText::new().text(more));
            let after = shaped(known.at(&more, &style, 300., window));
            let same = before.iter().zip(&after);
            let same = same.take_while(|(a, b)| Rc::ptr_eq(a, b)).count();
            assert!(same + 3 >= before.len(), "{same} of {}", before.len());
            let end = after.last().map_or(0, |shaped| shaped.clusters.len());
            assert!(end < 100, "{end} characters");
        });
    }
}

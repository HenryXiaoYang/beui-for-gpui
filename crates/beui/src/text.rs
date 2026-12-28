//! Text laid out by Chromium's rules, so that lines break and sit where beUI's do.

use crate::{line_break, style::TailwindExt as _, vector::drawing};
use beui_enhance::without_font_smoothing;
use gpui::{
    App, Bounds, Element, ElementId, Font, FontFeatures, FontId, FontWeight, GlobalElementId,
    GlyphId, Hsla, InspectorElementId, IntoElement, LayoutId, Pixels, SharedString, Size, Style,
    TextAlign, TextRun, TextStyle, UnderlineStyle, Window, accesskit::Live, point, px, size,
};
use std::{cell::RefCell, collections::HashMap, ops::Range, panic::Location, rc::Rc, sync::Arc};
use unicode_segmentation::UnicodeSegmentation as _;

thread_local! {
    /// What `aria-live` is for the texts in the element that is being drawn, which
    /// `ambient::provide` sets. AccessKit announces a text only when that changes on the text itself.
    pub(crate) static LIVE: RefCell<Option<Live>> = const { RefCell::new(None) };
}

pub(crate) fn live() -> Option<Live> {
    LIVE.with_borrow(|live| *live)
}

/// Text in the style of the element around it, like a string child of a `div`. Use this instead
/// of a bare string everywhere in beUI: GPUI's own text layout rounds differently from Chromium
/// and has no letter spacing.
pub fn text(content: impl Into<SharedString>) -> Text {
    rich_text([span(content)])
}

/// Text whose parts differ in color, weight or font but wrap as one.
pub fn rich_text(spans: impl IntoIterator<Item = Span>) -> Text {
    Text {
        spans: spans.into_iter().collect(),
        tracking: Tracking::Px(0.),
        max_lines: None,
        ellipsis: false,
        nowrap: false,
        balance: false,
        tabular: false,
        break_words: false,
        id: None,
        live: false,
    }
}

/// A part of a [`rich_text`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Span {
    text: SharedString,
    color: Option<Hsla>,
    weight: Option<FontWeight>,
    family: Option<SharedString>,
    underline: Option<Option<Hsla>>,
}

/// A part of a [`rich_text`], in the style of the text around it until you change it.
pub fn span(text: impl Into<SharedString>) -> Span {
    Span {
        text: text.into(),
        color: None,
        weight: None,
        family: None,
        underline: None,
    }
}

impl Span {
    /// Colors this part. That of the element around it by default.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Sets this part in another weight.
    pub fn weight(mut self, weight: FontWeight) -> Self {
        self.weight = Some(weight);
        self
    }

    /// Sets this part in another font, such as [`font::MONO`](crate::font::MONO).
    pub fn family(mut self, family: impl Into<SharedString>) -> Self {
        self.family = Some(family.into());
        self
    }

    /// Underlined in the given color, or the text's.
    pub fn underline(mut self, color: Option<Hsla>) -> Self {
        self.underline = Some(color);
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tracking {
    Px(f32),
    Em(f32),
}

/// Text on the page, from [`text`] or [`rich_text`].
pub struct Text {
    spans: Vec<Span>,
    tracking: Tracking,
    max_lines: Option<usize>,
    ellipsis: bool,
    nowrap: bool,
    balance: bool,
    tabular: bool,
    break_words: bool,
    id: Option<ElementId>,
    live: bool,
}

/// Tailwind's `tracking-*` classes, in em.
pub mod tracking {
    /// `tracking-tighter`.
    pub const TIGHTER: f32 = -0.05;
    /// `tracking-tight`.
    pub const TIGHT: f32 = -0.025;
    /// `tracking-wide`.
    pub const WIDE: f32 = 0.025;
    /// `tracking-wider`.
    pub const WIDER: f32 = 0.05;
    /// `tracking-widest`.
    pub const WIDEST: f32 = 0.1;
}

impl Text {
    /// Lets assistive technology read this text. For text that stands on its own: the label of a
    /// button or a tab is already read with it.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Has a text with an [`id`](Self::id) read out when it appears or changes, as `aria-live` does.
    pub fn live(mut self) -> Self {
        self.live = true;
        self
    }

    /// CSS `letter-spacing` in em. See [`tracking`] for Tailwind's names.
    pub fn tracking(mut self, em: f32) -> Self {
        self.tracking = Tracking::Em(em);
        self
    }

    /// CSS `letter-spacing` in pixels.
    pub fn tracking_px(mut self, spacing: f32) -> Self {
        self.tracking = Tracking::Px(spacing);
        self
    }

    /// Tailwind's `truncate`: one line, cut with an ellipsis.
    pub fn truncate(mut self) -> Self {
        self.nowrap = true;
        self.ellipsis = true;
        self.max_lines = Some(1);
        self
    }

    /// Tailwind's `line-clamp-*`.
    pub fn line_clamp(mut self, lines: usize) -> Self {
        self.ellipsis = true;
        self.max_lines = Some(lines.max(1));
        self
    }

    /// Keeps it on one line, however long that gets.
    pub fn nowrap(mut self) -> Self {
        self.nowrap = true;
        self
    }

    /// CSS `text-wrap: balance`: lines of about the same width.
    pub fn balance(mut self) -> Self {
        self.balance = true;
        self
    }

    /// Tailwind's `break-words`: a word too long for its line is broken anywhere.
    pub fn break_words(mut self) -> Self {
        self.break_words = true;
        self
    }

    /// Tailwind's `tabular-nums`.
    pub fn tabular(mut self) -> Self {
        self.tabular = true;
        self
    }

    pub(crate) fn shape(&self, style: &TextStyle, window: &mut Window) -> Shaped {
        self.shape_line(style, window).shaped
    }

    /// The same as in the last frame, if nothing about it has changed.
    pub(crate) fn shape_once(
        &self,
        style: &TextStyle,
        window: &mut Window,
        cx: &mut App,
    ) -> Rc<Set> {
        if !cx.has_global::<Kept>() {
            cx.set_global(Kept::default());
        }
        let look = Look {
            window: window.window_handle().window_id(),
            spans: self.spans.clone(),
            font: style.font(),
            sizes: [
                f32::from(style.font_size.to_pixels(window.rem_size())),
                f32::from(
                    style
                        .line_height
                        .to_pixels(style.font_size, window.rem_size()),
                ),
                window.scale_factor(),
                match self.tracking {
                    Tracking::Px(spacing) | Tracking::Em(spacing) => spacing,
                },
            ]
            .map(f32::to_bits),
            em: matches!(self.tracking, Tracking::Em(_)),
            tabular: self.tabular,
            ellipsis: self.ellipsis,
            break_words: self.break_words,
        };
        let kept = cx.global::<Kept>().take(&look);
        // GPUI gives the same line again as long as somebody has it, unless fonts were added.
        let kept = kept.filter(|kept| {
            let size = kept.font_size;
            let texts = window.text_system();
            let line = texts.layout_line(&kept.content, size, &kept.runs, None);
            Arc::ptr_eq(&line, &kept.line)
        });
        let kept = kept.unwrap_or_else(|| Rc::new(self.shape_line(style, window)));
        if cx.global::<Kept>().keep(look, kept.clone()) {
            cx.defer(|cx| cx.global::<Kept>().end_frame());
        }
        kept
    }

    fn shape_line(&self, style: &TextStyle, window: &mut Window) -> Set {
        let font_size = style.font_size.to_pixels(window.rem_size());
        // GPUI's own conversion rounds to whole pixels, and `text-[11px]` has lines of 16.5.
        let line_height = f32::from(
            style
                .line_height
                .to_pixels(style.font_size, window.rem_size()),
        );
        let mut content = String::new();
        let mut runs = Vec::new();
        let mut paints = Vec::new();
        let mut headings = Vec::new();
        for span in &self.spans {
            let mut font = style.font();
            if let Some(weight) = span.weight {
                font.weight = weight;
            }
            if let Some(family) = &span.family {
                font.family = family.clone();
            }
            // Browsers join and adapt no letters that are set apart, such as the sign in "2×".
            let spaced = !matches!(self.tracking, Tracking::Px(0.) | Tracking::Em(0.));
            if self.tabular || spaced {
                let mut features = font.features.0.as_ref().clone();
                if self.tabular {
                    features.push(("tnum".into(), 1));
                }
                if spaced {
                    features.extend(["liga", "clig", "calt"].map(|name| (name.into(), 0)));
                }
                font.features = FontFeatures(Arc::new(features));
            }
            // Line breaks are handled here, and shaping expects none.
            let part = span.text.replace('\n', " ");
            if part.is_empty() {
                continue;
            }
            headings.push(font.family.as_ref() == crate::font::DISPLAY);
            for (len, font) in with_system_glyphs(&part, font, window) {
                runs.push(TextRun {
                    len,
                    font,
                    color: style.color,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                });
            }
            content.push_str(&part);
            paints.push(SpanPaint {
                end: content.len(),
                color: span.color,
                underline: span.underline,
            });
        }
        let source: String = self.spans.iter().map(|span| span.text.as_ref()).collect();
        let tracking = match self.tracking {
            Tracking::Px(spacing) => spacing,
            Tracking::Em(em) => em * f32::from(font_size),
        };

        let line = window
            .text_system()
            .shape_line(content.clone().into(), font_size, &runs, None);
        let mut glyphs = Vec::new();
        // What `x_for_index` answers, for offsets that only grow: a search from the start each time
        // takes seconds for a line of 10,000 letters.
        let mut places = line.runs.iter().flat_map(|run| &run.glyphs).peekable();
        let mut x_at = |offset: usize| {
            while places.next_if(|glyph| glyph.index < offset).is_some() {}
            f32::from(places.peek().map_or(line.width, |glyph| glyph.position.x))
        };
        for run in &line.runs {
            for glyph in &run.glyphs {
                glyphs.push(Glyph {
                    font: run.font_id,
                    id: glyph.id,
                    x: f32::from(glyph.position.x),
                    y: f32::from(glyph.position.y),
                    index: glyph.index,
                    emoji: glyph.is_emoji,
                });
            }
        }
        glyphs.sort_by_key(|glyph| glyph.index);

        let font = style.font();
        // Letter spacing goes after each grapheme, the last included. Wherever beUI uses the display
        // font it also has `word-spacing: 0.08em`, because the font's own spaces are narrow.
        let word_spacing = 0.08 * f32::from(font_size);
        let mut clusters = Vec::new();
        let mut extra = 0.;
        let mut glyph = 0;
        let mut next_x = x_at(0);
        for (nth, (start, grapheme)) in content.grapheme_indices(true).enumerate() {
            let end = start + grapheme.len();
            let first = glyph;
            while glyphs.get(glyph).is_some_and(|g| g.index < end) {
                glyph += 1;
            }
            let x = next_x;
            next_x = x_at(end);
            let shift = tracking * nth as f32 + extra;
            let span = paints.partition_point(|paint: &SpanPaint| paint.end <= start);
            if matches!(grapheme, " " | "\u{a0}") && headings[span] {
                extra += word_spacing;
            }
            if glyphs[first..glyph].iter().any(|glyph| glyph.emoji) {
                let width = next_x - x;
                extra += emoji_width(grapheme, font_size, &font, window) - width;
            }
            clusters.push(Cluster {
                start,
                end,
                glyphs: (first, glyph),
                x: x + shift,
                right: next_x + tracking * (nth + 1) as f32 + extra,
                shift,
                blank: grapheme.chars().all(|c| c == ' ' || c == '\t'),
                from_right: false,
            });
        }
        let mixed = turn_round(&mut clusters, &glyphs, &content, f32::from(line.width));

        let font_id = window.text_system().resolve_font(&style.font());
        // Chromium rounds both to device pixels, and the space above them down.
        let scale = window.scale_factor();
        let text_system = window.text_system();
        let ascent = (f32::from(text_system.ascent(font_id, font_size)) * scale).round();
        let descent = (f32::from(text_system.descent(font_id, font_size)).abs() * scale).round();
        let leading = (line_height * scale - ascent - descent) / 2.;
        let shaped = Shaped {
            mixed,
            break_words: self.break_words,
            clusters,
            glyphs,
            breaks: line_break::opportunities(&source),
            paints,
            font_size,
            line_height,
            baseline: (leading.floor() + ascent) / scale,
            input_baseline: (leading.ceil() + ascent) / scale,
            ellipsis: self.ellipsis.then(|| {
                let run = TextRun {
                    len: '…'.len_utf8(),
                    font: style.font(),
                    color: style.color,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                window
                    .text_system()
                    .shape_line("…".into(), font_size, &[run], None)
            }),
        };
        Set {
            shaped,
            line: (*line).clone(),
            content: line.text,
            runs,
        }
    }
}

/// Everything that decides how a text is shaped.
#[derive(PartialEq, Eq, Hash)]
struct Look {
    window: gpui::WindowId,
    spans: Vec<Span>,
    font: Font,
    /// Of the font, the line, a device pixel and the letter spacing.
    sizes: [u32; 4],
    em: bool,
    tabular: bool,
    ellipsis: bool,
    break_words: bool,
}

/// A [`Shaped`] text with the line of GPUI's that it was made from, and how to ask for that.
pub(crate) struct Set {
    shaped: Shaped,
    line: Arc<gpui::LineLayout>,
    content: SharedString,
    runs: Vec<TextRun>,
}

impl std::ops::Deref for Set {
    type Target = Shaped;

    fn deref(&self) -> &Shaped {
        &self.shaped
    }
}

/// The texts of this frame and the last. A page is drawn anew for whatever moves on it, and shaping
/// all of its words again takes most of that time.
#[derive(Default)]
struct Kept(RefCell<[HashMap<Look, Rc<Set>>; 2]>);

impl gpui::Global for Kept {}

impl Kept {
    fn take(&self, look: &Look) -> Option<Rc<Set>> {
        let [now, last] = &mut *self.0.borrow_mut();
        now.get(look).cloned().or_else(|| last.remove(look))
    }

    /// Whether it is the first of its frame.
    fn keep(&self, look: Look, set: Rc<Set>) -> bool {
        let [now, _] = &mut *self.0.borrow_mut();
        let first = now.is_empty();
        now.insert(look, set);
        first
    }

    fn end_frame(&self) {
        let [now, last] = &mut *self.0.borrow_mut();
        *last = std::mem::take(now);
    }
}

/// Splits `text` where glyphs that `font` lacks have to come from the system's font, such as ⌘.
/// Chromium takes them from there if it has them and otherwise from the same font as GPUI does.
fn with_system_glyphs(text: &str, font: Font, window: &Window) -> Vec<(usize, Font)> {
    if !cfg!(target_os = "macos") || text.is_ascii() || font.fallbacks.is_some() {
        return vec![(text.len(), font)];
    }
    let name = if font.family.as_ref() == crate::font::MONO {
        "Menlo"
    } else {
        ".AppleSystemUIFont"
    };
    let texts = window.text_system();
    let own = texts.resolve_font(&font);
    // A font of its own and not a fallback, which CoreText only finds at the regular weight.
    let system_font = Font {
        family: name.into(),
        ..font.clone()
    };
    let system = texts.resolve_font(&system_font);
    let has = |id: FontId, c: char| texts.advance(id, px(16.), c).is_ok();
    let mut parts: Vec<(usize, bool)> = Vec::new();
    for grapheme in text.graphemes(true) {
        let c = grapheme.chars().next().unwrap_or_default();
        // The selector asks for an emoji.
        let system =
            !c.is_ascii() && !grapheme.contains('\u{fe0f}') && !has(own, c) && has(system, c);
        match parts.last_mut() {
            Some((len, kind)) if *kind == system => *len += grapheme.len(),
            _ => parts.push((grapheme.len(), system)),
        }
    }
    parts
        .into_iter()
        .map(|(len, system)| (len, if system { &system_font } else { &font }.clone()))
        .collect()
}

pub(crate) struct Glyph {
    font: FontId,
    id: GlyphId,
    x: f32,
    y: f32,
    index: usize,
    emoji: bool,
}

/// A grapheme and where it is in the unwrapped line.
pub(crate) struct Cluster {
    pub start: usize,
    pub end: usize,
    glyphs: (usize, usize),
    pub x: f32,
    pub right: f32,
    /// How far letter and word spacing moved it, and in a `mixed` text how far it is from where its
    /// glyphs were.
    shift: f32,
    blank: bool,
    /// It is read from right to left.
    pub from_right: bool,
}

/// Whether text goes on to the left after `c`, or `None` if that depends on what is around it.
pub(crate) fn from_right(c: char) -> Option<bool> {
    match c {
        // Their numbers run like all others.
        '\u{660}'..='\u{669}' | '\u{6f0}'..='\u{6f9}' => Some(false),
        '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{fefc}' => Some(true),
        '\u{10800}'..='\u{10fff}' | '\u{1e800}'..='\u{1efff}' => Some(true),
        _ => c.is_alphanumeric().then_some(false),
    }
}

/// Measures `clusters` again if some of them run from right to left. As lines are broken in reading
/// order, they get the places they would have from left to right, and [`Shaped::places`] says where
/// they are drawn. Returns whether there were any.
fn turn_round(clusters: &mut [Cluster], glyphs: &[Glyph], content: &str, width: f32) -> bool {
    let mut lefts: Vec<f32> = Vec::with_capacity(clusters.len());
    for cluster in clusters.iter() {
        let own = glyphs[cluster.glyphs.0..cluster.glyphs.1].iter();
        let own = own.map(|glyph| glyph.x).reduce(f32::min);
        // One that is drawn along with the one before.
        lefts.push(own.or(lefts.last().copied()).unwrap_or(0.));
    }
    if lefts.is_sorted() {
        return false;
    }
    let mut order: Vec<usize> = (0..clusters.len()).collect();
    order.sort_by(|a, b| lefts[*a].total_cmp(&lefts[*b]));
    let mut wide = vec![0.; clusters.len()];
    for (nth, &index) in order.iter().enumerate() {
        let right = order.get(nth + 1).map_or(width, |next| lefts[*next]);
        wide[index] = right - lefts[index];
    }
    let measured: Vec<f32> = clusters.iter().map(|it| it.x - it.shift).collect();
    let (mut x, mut back) = (0., false);
    for (index, cluster) in clusters.iter_mut().enumerate() {
        let end = measured.get(index + 1).copied().unwrap_or(width);
        let spacing = cluster.right - cluster.x - (end - measured[index]);
        let first = content[cluster.start..].chars().next();
        back = first.and_then(from_right).unwrap_or(back);
        cluster.from_right = back;
        cluster.x = x;
        cluster.shift = x - lefts[index];
        x += wide[index] + spacing;
        cluster.right = x;
    }
    true
}

pub(crate) struct SpanPaint {
    end: usize,
    color: Option<Hsla>,
    underline: Option<Option<Hsla>>,
}

pub(crate) struct Shaped {
    pub clusters: Vec<Cluster>,
    /// Some of it runs from right to left.
    pub mixed: bool,
    glyphs: Vec<Glyph>,
    /// Byte offsets where a line may start, and whether it must.
    breaks: Vec<(usize, bool)>,
    paints: Vec<SpanPaint>,
    pub font_size: Pixels,
    pub line_height: f32,
    pub baseline: f32,
    /// Where Chromium puts it in an `<input>` that is taller than its line.
    pub input_baseline: f32,
    ellipsis: Option<gpui::ShapedLine>,
    break_words: bool,
}

/// Clusters of one line and its width without trailing spaces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Line {
    pub start: usize,
    pub end: usize,
    pub width: f32,
    pub ellipsis: bool,
}

/// Chromium measures in 1/64 pixel units and rounds text up to one.
fn layout_unit(width: f32) -> f32 {
    (width * 64.).ceil() / 64.
}

impl Shaped {
    /// From where to where each cluster of a line is drawn, which starts at 0.
    pub(crate) fn places(&self, line: Range<usize>) -> Vec<(f32, f32)> {
        let clusters = &self.clusters[line];
        let first = clusters.first().map_or(0., |first| first.x);
        let mut places: Vec<_> = clusters
            .iter()
            .map(|cluster| (cluster.x - first, cluster.right - first))
            .collect();
        if self.mixed {
            let mut order: Vec<usize> = (0..clusters.len()).collect();
            let left = |index: &usize| clusters[*index].x - clusters[*index].shift;
            order.sort_by(|a, b| left(a).total_cmp(&left(b)));
            let mut x = 0.;
            for index in order {
                let (left, right) = places[index];
                places[index] = (x, x + right - left);
                x += right - left;
            }
        }
        places
    }

    /// From where to where the clusters of a line that are `chosen` are drawn. Next to each other in
    /// the text, they can still be apart.
    pub(crate) fn extents(
        &self,
        line: Range<usize>,
        chosen: impl Fn(&Cluster) -> bool,
    ) -> Vec<(f32, f32)> {
        let clusters = self.clusters[line.clone()].iter();
        let mut places = self.places(line);
        let mut of = clusters.map(chosen);
        places.retain(|_| of.next().unwrap_or(false));
        places.sort_by(|a, b| a.0.total_cmp(&b.0));
        places.dedup_by(|next, last| {
            let joined = next.0 - last.1 < 0.01;
            if joined {
                last.1 = next.1;
            }
            joined
        });
        places
    }

    fn line(&self, start: usize, end: usize) -> Line {
        let mut last = end;
        while last > start && self.clusters[last - 1].blank {
            last -= 1;
        }
        let width = if last > start {
            self.clusters[last - 1].right - self.clusters[start].x
        } else {
            0.
        };
        Line {
            start,
            // On the left of a line that is read from there they would push the others aside.
            end: if self.mixed { last } else { end },
            width: layout_unit(width),
            ellipsis: false,
        }
    }

    pub(crate) fn wrap(&self, width: Option<f32>, max_lines: Option<usize>) -> Vec<Line> {
        let mut lines = Vec::new();
        let count = self.clusters.len();
        let mut start = 0;
        // The last place this line could end, as a cluster index.
        let mut candidate = None;
        let mut breaks = self.breaks.iter().peekable();
        for index in 0..count {
            let cluster = &self.clusters[index];
            if let Some(&&(at, mandatory)) = breaks.peek()
                && cluster.start >= at
            {
                breaks.next();
                if mandatory {
                    lines.push(self.line(start, index));
                    start = index;
                    candidate = None;
                } else {
                    candidate = Some(index);
                }
            }
            let Some(width) = width else { continue };
            let too_wide = !cluster.blank
                && cluster.right - self.clusters[start].x > width + 1. / 64.
                && index > start;
            if too_wide && let Some(at) = candidate.take() {
                lines.push(self.line(start, at));
                start = at;
            }
            let still_too_wide = cluster.right - self.clusters[start].x > width + 1. / 64.;
            // At width zero the text is asked for its narrowest, which this must not affect.
            if self.break_words && still_too_wide && !cluster.blank && index > start && width > 0. {
                lines.push(self.line(start, index));
                start = index;
                candidate = None;
            }
        }
        if start < count || lines.is_empty() {
            lines.push(self.line(start, count));
        }
        if let Some(max) = max_lines {
            let hidden = lines.len() > max;
            lines.truncate(max);
            if let (Some(width), Some(last), Some(dots)) = (width, lines.last_mut(), &self.ellipsis)
                && hidden
            {
                self.cut(last, width, layout_unit(f32::from(dots.width())));
            }
        }
        lines
    }

    /// Makes room for an ellipsis at the end of `line`.
    fn cut(&self, line: &mut Line, width: f32, dots: f32) {
        // The line still ends where it would have wrapped.
        let mut end = line.end;
        while end > line.start && self.clusters[end - 1].blank {
            end -= 1;
        }
        let left = self.clusters[line.start].x;
        // As in a browser, the first letter always stays.
        while end > line.start + 1 && self.clusters[end - 1].right - left + dots > width {
            end -= 1;
        }
        line.end = end;
        line.ellipsis = true;
        let kept = if end > line.start {
            self.clusters[end - 1].right - left
        } else {
            0.
        };
        line.width = layout_unit(kept + dots);
    }

    /// The narrowest width that needs no more lines than `width` does.
    fn balanced(&self, width: f32) -> f32 {
        let lines = self.wrap(Some(width), None).len();
        if lines < 2 {
            return width;
        }
        let (mut low, mut high) = (width / 2., width);
        while high - low > 0.5 {
            let middle = (low + high) / 2.;
            if self.wrap(Some(middle), None).len() > lines {
                low = middle;
            } else {
                high = middle;
            }
        }
        high
    }
}

/// What [`Text`] keeps between measuring and painting.
pub struct TextLayout(Rc<RefCell<(Rc<Set>, Vec<Line>)>>);

impl Element for Text {
    type RequestLayoutState = TextLayout;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        self.id.clone()
    }

    fn a11y_role(&self) -> Option<gpui::Role> {
        self.id.is_some().then_some(gpui::Role::Label)
    }

    fn write_a11y_info(&self, node: &mut gpui::accesskit::Node) {
        let content: String = self.spans.iter().map(|span| span.text.as_ref()).collect();
        node.set_value(content);
        if let Some(live) = self.live.then_some(Live::Polite).or_else(live) {
            node.set_live(live);
        }
        #[cfg(test)]
        crate::aria::testing::note(node);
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
    ) -> (LayoutId, TextLayout) {
        let shaped = self.shape_once(&window.text_style(), window, cx);
        let layout = Rc::new(RefCell::new((shaped, Vec::new())));
        let (nowrap, max_lines, balance) = (self.nowrap, self.max_lines, self.balance);
        let scale = window.scale_factor();
        // GPUI rounds measured sizes up to device pixels, which makes a row of texts wider than
        // Chromium's. Rounding to the nearest one here cancels out on average. Text laid out again
        // at a width it reported gets its exact width back, or it would wrap.
        let reported = RefCell::new(Vec::<(f32, f32)>::new());
        let id = window.request_measured_layout(Style::default(), {
            let layout = layout.clone();
            move |known, available, _, _| -> Size<Pixels> {
                let mut layout = layout.borrow_mut();
                let (shaped, lines) = &mut *layout;
                let width = known.width.or(match available.width {
                    gpui::AvailableSpace::Definite(width) => Some(width),
                    // As narrow as possible: every break is taken.
                    gpui::AvailableSpace::MinContent => Some(px(0.)),
                    gpui::AvailableSpace::MaxContent => None,
                });
                let width = width.map(f32::from).map(|width| {
                    reported
                        .borrow()
                        .iter()
                        .find(|(rounded, _)| (rounded - width).abs() < 1e-3)
                        .map_or(width, |(_, exact)| exact.max(width))
                });
                *lines = if nowrap {
                    // Without wrapping only the ellipsis depends on the width.
                    let mut one = vec![shaped.line(0, shaped.clusters.len())];
                    if let (Some(width), Some(dots)) = (width, &shaped.ellipsis)
                        && one[0].width > width + 1. / 64.
                        && width > 0.
                    {
                        shaped.cut(&mut one[0], width, layout_unit(f32::from(dots.width())));
                    }
                    one
                } else {
                    let width = match width {
                        Some(width) if balance => Some(shaped.balanced(width)),
                        width => width,
                    };
                    shaped.wrap(width, max_lines)
                };
                let widest = lines.iter().map(|line| line.width).fold(0., f32::max);
                let rounded = (widest * scale).round() / scale;
                reported.borrow_mut().push((rounded, widest));
                size(px(rounded), px(shaped.line_height * lines.len() as f32))
            }
        });
        (id, TextLayout(layout))
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut TextLayout,
        _: &mut Window,
        _: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut TextLayout,
        _: &mut (),
        window: &mut Window,
        _: &mut App,
    ) {
        let layout = layout.0.borrow();
        let (shaped, lines) = &*layout;
        let style = window.text_style();
        // Most of a long text is out of sight. Letters may reach out of their line.
        let seen = window.content_mask().bounds;
        let nth = |y: Pixels| f32::from(y - bounds.top()) / shaped.line_height;
        let first = (nth(seen.top()) - 1.).max(0.) as usize;
        let last = (nth(seen.bottom()) + 2.).max(0.) as usize;
        without_font_smoothing(|| {
            for (nth, line) in lines.iter().enumerate().take(last).skip(first) {
                let free = f32::from(bounds.size.width) - line.width;
                let indent = match style.text_align {
                    TextAlign::Left => 0.,
                    TextAlign::Center => free / 2.,
                    TextAlign::Right => free,
                };
                let origin = bounds.origin
                    + point(
                        px(indent),
                        px(shaped.line_height * nth as f32 + shaped.baseline),
                    );
                paint_line(shaped, line, origin, &style, window);
            }
        });
    }
}

/// A label set letter by letter, without kerning, as inline blocks are.
#[cfg_attr(not(feature = "all"), allow(dead_code))]
pub(crate) struct Letters {
    letters: Vec<(Shaped, f32)>,
    pub(crate) width: f32,
}

#[cfg_attr(not(feature = "all"), allow(dead_code))]
impl Letters {
    /// `set` makes each letter's text.
    pub(crate) fn new(
        label: &str,
        style: &TextStyle,
        window: &mut Window,
        set: impl Fn(SharedString) -> Text,
    ) -> Rc<Self> {
        let mut width = 0.;
        let mut letters = Vec::new();
        for letter in label.graphemes(true) {
            let shaped = set(letter.to_string().into()).shape(style, window);
            let advance = shaped.clusters.last().map_or(0., |cluster| cluster.right);
            letters.push((shaped, width));
            // Chromium's boxes are whole 1/64 pixels.
            width += (advance * 64.).ceil() / 64.;
        }
        Rc::new(Self { letters, width })
    }

    pub(crate) fn len(&self) -> usize {
        self.letters.len()
    }

    /// The `nth` letter at its place, in a box that covers the label's.
    pub(crate) fn element(self: &Rc<Self>, nth: usize) -> impl IntoElement + use<> {
        let this = self.clone();
        drawing(move |bounds, window, _| {
            let Some((shaped, x)) = this.letters.get(nth) else {
                return;
            };
            let origin = bounds.origin + point(px(*x), px(shaped.baseline));
            let style = window.text_style();
            without_font_smoothing(|| {
                for line in shaped.wrap(None, None) {
                    paint_line(shaped, &line, origin, &style, window);
                }
            });
        })
        .cover()
    }
}

pub(crate) fn paint_line(
    shaped: &Shaped,
    line: &Line,
    origin: gpui::Point<Pixels>,
    style: &TextStyle,
    window: &mut Window,
) {
    let clusters = &shaped.clusters[line.start..line.end];
    let Some(first) = clusters.first() else {
        return;
    };
    // Baselines sit on device pixels, halfway ones on the lower. GPUI would take the upper.
    let scale = window.scale_factor();
    let y = (f32::from(origin.y) * scale + 0.5 + 1e-3).floor() / scale;
    let origin = point(origin.x, px(y));
    let places = shaped.mixed.then(|| shaped.places(line.start..line.end));
    // From the unwrapped line to this one.
    let moved = |index: usize| match &places {
        Some(places) => places[index].0 - clusters[index].x,
        None => -first.x,
    };
    // A sentence that is read from right to left has its end, and what stands for it, on the left.
    let dots = shaped.ellipsis.as_ref().filter(|_| line.ellipsis);
    let ends_left = places
        .as_ref()
        .is_some_and(|places| places.last() < places.first());
    let room = dots
        .filter(|_| ends_left)
        .map_or(px(0.), |dots| dots.width());
    let origin = origin + point(room, px(0.));
    let paint_at = |index: usize| {
        let at = shaped.paints.partition_point(|paint| paint.end <= index);
        shaped.paints.get(at)
    };
    for (nth, cluster) in clusters.iter().enumerate() {
        let moved = moved(nth);
        let color = paint_at(cluster.start)
            .and_then(|paint| paint.color)
            .unwrap_or(style.color);
        for glyph in &shaped.glyphs[cluster.glyphs.0..cluster.glyphs.1] {
            let at = origin + point(px(glyph.x + cluster.shift + moved), px(glyph.y));
            // A glyph that can't be drawn is left out, like a missing one.
            if glyph.emoji {
                paint_emoji(at, glyph, shaped.font_size, window);
            } else {
                window
                    .paint_glyph(at, glyph.font, glyph.id, shaped.font_size, color)
                    .ok();
            }
        }
    }
    if let Some(dots) = dots {
        let end = clusters.last().map_or(0., |last| last.right - first.x);
        let x = if ends_left { -room } else { px(end) };
        let color = clusters
            .last()
            .and_then(|last| paint_at(last.start)?.color)
            .unwrap_or(style.color);
        for run in &dots.runs {
            for glyph in &run.glyphs {
                let at = origin + point(x + glyph.position.x, glyph.position.y);
                window
                    .paint_glyph(at, run.font_id, glyph.id, shaped.font_size, color)
                    .ok();
            }
        }
    }
    paint_underlines(shaped, line, origin, style, window);
}

/// CoreText enlarges emoji below about 25px. Chromium asks for them in device pixels, so on a Retina
/// screen it hardly happens there, and GPUI asks in logical ones. This does as Chromium.
fn emoji_width(emoji: &str, size: Pixels, font: &Font, window: &Window) -> f32 {
    let scale = window.scale_factor();
    let run = TextRun {
        len: emoji.len(),
        font: font.clone(),
        color: Hsla::default(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = window
        .text_system()
        .shape_line(emoji.to_owned().into(), size * scale, &[run], None);
    f32::from(line.width()) / scale
}

fn paint_emoji(at: gpui::Point<Pixels>, glyph: &Glyph, size: Pixels, window: &mut Window) {
    type Images = HashMap<(FontId, GlyphId, u32), Option<([i32; 2], Arc<gpui::RenderImage>)>>;
    thread_local! {
        // shortcut: kept for good, at some 10 KB per emoji and size; drop old ones if an app shows
        // thousands of different ones.
        static IMAGES: RefCell<Images> = RefCell::default();
    }
    let scale = window.scale_factor();
    let key = (glyph.font, glyph.id, f32::from(size * scale).to_bits());
    let image = IMAGES.with_borrow_mut(|images| {
        images
            .entry(key)
            .or_insert_with(|| beui_enhance::emoji_image(glyph.font, glyph.id, size * scale))
            .clone()
    });
    let Some(([x, y], image)) = image else {
        window.paint_emoji(at, glyph.font, glyph.id, size).ok();
        return;
    };
    let pixel =
        |value: Pixels, by: i32| px(((f32::from(value) * scale).round() + by as f32) / scale);
    let bounds = Bounds::new(
        point(pixel(at.x, x), pixel(at.y, y)),
        image.size(0).map(|side| px(side.0 as f32 / scale)),
    );
    window
        .paint_image(bounds, bounds, Default::default(), image, 0, false)
        .ok();
}

fn paint_underlines(
    shaped: &Shaped,
    line: &Line,
    origin: gpui::Point<Pixels>,
    style: &TextStyle,
    window: &mut Window,
) {
    let mut start = 0;
    for paint in &shaped.paints {
        let (from, to) = (start, paint.end);
        start = paint.end;
        let color = match (paint.underline, &style.underline) {
            (Some(color), _) => color.or(paint.color).unwrap_or(style.color),
            (None, Some(inherited)) => inherited.color.or(paint.color).unwrap_or(style.color),
            (None, None) => continue,
        };
        let covered = shaped.extents(line.start..line.end, |cluster| {
            cluster.start >= from && cluster.end <= to
        });
        let thickness = (f32::from(shaped.font_size) / 16.).max(1.).round();
        let y = px((f32::from(shaped.font_size) * 0.1).round());
        for (left, right) in covered {
            window.paint_underline(
                origin + point(px(left), y),
                px(right - left),
                &UnderlineStyle {
                    thickness: px(thickness),
                    color: Some(color),
                    wavy: false,
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{frames, set, stage};
    use gpui::{TestAppContext, prelude::*};

    #[gpui::test]
    fn a_text_is_shaped_once_and_forgotten_when_it_is_gone(cx: &mut TestAppContext) {
        let page = |cx: &App| {
            let state = cx.global::<crate::testing::Test>().state;
            let words = if state == 1 {
                ["one", "one"]
            } else {
                ["one", "two"]
            };
            gpui::div().children(words.map(text)).into_any_element()
        };
        let cx = stage(page, cx);
        let kept = |cx: &mut gpui::VisualTestContext| {
            cx.update(|window, _| window.refresh());
            frames(cx, 1);
            cx.update(|_, cx| {
                let [now, last] = &*cx.global::<Kept>().0.borrow();
                assert!(now.is_empty(), "the frame is over");
                let texts = last.iter();
                let mut texts: Vec<_> = texts
                    .map(|(look, set)| (look.spans[0].text.clone(), Rc::as_ptr(set)))
                    .collect();
                texts.sort();
                texts
            })
        };
        let both = kept(cx);
        assert_eq!(both.len(), 2);
        assert_eq!(kept(cx), both);
        set(cx, 1);
        assert_eq!(kept(cx), both[..1]);
    }

    /// Only the text engine of an app sets letters from right to left.
    #[test]
    fn words_that_run_to_the_left_wrap_and_sit_side_by_side() {
        let text_system = beui_enhance::headless_text();
        let dispatcher = gpui::TestDispatcher::new(0);
        let mut cx = TestAppContext::build_with_text_system(dispatcher, None, text_system);
        cx.update(crate::init);
        let window = cx.open_window(size(px(100.), px(100.)), |_, _| gpui::Empty);
        let style = TextStyle {
            font_family: crate::font::SANS.into(),
            font_size: px(16.).into(),
            ..Default::default()
        };
        let mut shape = |content: &str| {
            let content = content.to_string();
            window
                .update(&mut cx, |_, window, _| text(content).shape(&style, window))
                .unwrap()
        };
        let word = "\u{5e9}\u{5dc}\u{5d5}\u{5dd} ";
        let whole = shape(&word.repeat(30));
        let wide = whole.wrap(None, None)[0].width;
        let lines = whole.wrap(Some(200.), None);
        assert!(lines.len() as f32 >= wide / 200., "{} lines", lines.len());
        for line in &lines {
            assert!(line.width > 0. && line.width <= 200.02, "{line:?}");
            let places = whole.places(line.start..line.end);
            // The first letter is on the right, and nothing is left free on the left.
            let end = places[0].1;
            assert!((end - line.width).abs() < 0.1, "{end} of {line:?}");
            assert_eq!(places.last().unwrap().0, 0.);
            assert!(places.is_sorted_by(|a, b| a.0 >= b.0));
        }

        let mixed = shape(&format!("ab {word}cd"));
        let places = mixed.places(0..mixed.clusters.len());
        let of = |letters: Range<usize>| places[letters].iter().map(|place| place.0);
        assert!(of(0..3).is_sorted(), "{places:?}");
        assert!(of(3..7).rev().is_sorted(), "{places:?}");
        assert!(places[6].0 > places[2].0 && places[8].0 > places[3].0);
        // What follows each other where the direction changes is apart.
        let marked = mixed.extents(0..mixed.clusters.len(), |cluster| {
            (2..5).contains(&cluster.start)
        });
        assert_eq!(marked.len(), 2, "{marked:?}");
    }
}

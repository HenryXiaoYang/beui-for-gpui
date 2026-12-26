use super::VISIBLE;
use crate::{
    Transform,
    aria::spoken,
    interaction::in_view,
    prelude::*,
    text::{Shaped, paint_line},
    vector::drawing,
};
use beui_enhance::without_font_smoothing;
use gpui::{
    AvailableSpace, Bounds, DefiniteLength, Element, GlobalElementId, InspectorElementId, LayoutId,
    Role, Style, TextAlign,
};
use std::{cell::RefCell, collections::HashMap, panic::Location, rc::Rc, time::Duration};
use unicode_segmentation::UnicodeSegmentation as _;

/// What a [`TextReveal`] brings in at a time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextRevealSplit {
    /// Word by word.
    #[default]
    Word,
    /// Letter by letter. Lines still only break between words.
    Char,
}

/// Text that rises into focus word by word when it first appears. Give it a new id to replay it.
/// With reduced motion the words only fade.
///
/// ```
/// # use beui::{prelude::*, text_animation::TextReveal};
/// # use std::time::Duration;
/// TextReveal::new("title", "Motion that feels considered.").type_3xl().semibold();
/// TextReveal::lines("lines", ["One line,", "then another."])
///     .stagger(Duration::from_millis(50));
/// ```
#[derive(IntoElement)]
pub struct TextReveal {
    id: ElementId,
    lines: Vec<SharedString>,
    role: Role,
    split: TextRevealSplit,
    stagger: f32,
    delay: f32,
    blur: f32,
    y_offset: DefiniteLength,
    spring: Transition,
    once: bool,
    while_in_view: bool,
    tracking: f32,
    balance: bool,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl TextReveal {
    /// `text` breaks into lines where it has to. `id` is unique among its siblings, and a new one
    /// plays the text again.
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self::lines(id, [text])
    }

    /// Puts each string on a line of its own.
    pub fn lines<L: Into<SharedString>>(
        id: impl Into<ElementId>,
        lines: impl IntoIterator<Item = L>,
    ) -> Self {
        Self {
            id: id.into(),
            lines: lines.into_iter().map(Into::into).collect(),
            role: Role::Label,
            split: TextRevealSplit::default(),
            stagger: 0.09,
            delay: 0.,
            blur: 12.,
            y_offset: gpui::relative(0.4),
            // Slower and heavier than beUI's other springs: a headline drifts in over a beat.
            spring: Transition::spring(140., 26., 1.2),
            once: true,
            while_in_view: false,
            tracking: 0.,
            balance: false,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// What it is to assistive technology, such as a heading. A label by default.
    pub fn role(mut self, role: Role) -> Self {
        self.role = role;
        self
    }

    /// Whether words or letters come in one after the other, [`TextRevealSplit::Word`] by default.
    pub fn split(mut self, split: TextRevealSplit) -> Self {
        self.split = split;
        self
    }

    /// Time between two words or characters, 90ms by default.
    pub fn stagger(mut self, stagger: Duration) -> Self {
        self.stagger = stagger.as_secs_f32();
        self
    }

    /// Time before the first word or letter comes in. None by default.
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay.as_secs_f32();
        self
    }

    /// How blurred each word or letter starts, 12px by default.
    pub fn blur(mut self, pixels: impl Into<Pixels>) -> Self {
        self.blur = f32::from(pixels.into());
        self
    }

    /// How far below its place each word or letter starts, in pixels or as a fraction of the line's
    /// height. 40% by default.
    pub fn y_offset(mut self, offset: impl Into<DefiniteLength>) -> Self {
        self.y_offset = offset.into();
        self
    }

    /// How words or letters rise to their place, a slow and heavy spring by default. Their fade and
    /// blur keep their own time.
    pub fn spring(mut self, spring: Transition) -> Self {
        self.spring = spring;
        self
    }

    /// Waits until the text is visible, instead of playing as soon as it is drawn.
    pub fn while_in_view(mut self, while_in_view: bool) -> Self {
        self.while_in_view = while_in_view;
        self
    }

    /// With [`while_in_view`](Self::while_in_view), whether it stays once it has played, as it
    /// does by default, or hides again out of view.
    pub fn once(mut self, once: bool) -> Self {
        self.once = once;
        self
    }

    /// Space between letters in em, 0 by default: CSS `letter-spacing`.
    pub fn tracking(mut self, em: f32) -> Self {
        self.tracking = em;
        self
    }

    /// CSS `text-wrap: balance`: lines of about the same width.
    pub fn balance(mut self) -> Self {
        self.balance = true;
        self
    }
}

/// Children follow the text and don't animate.
impl ParentElement for TextReveal {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for TextReveal {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Words with the space that follows each. Space at the start is a word of its own.
fn words(line: &str) -> Vec<&str> {
    let mut words = Vec::new();
    let mut start = 0;
    let mut spaced = false;
    for (at, c) in line.char_indices() {
        if spaced && !c.is_whitespace() {
            words.push(&line[start..at]);
            start = at;
        }
        spaced = c.is_whitespace();
    }
    if start < line.len() {
        words.push(&line[start..]);
    }
    words
}

/// Something that moves by itself, and how it looks now.
struct Unit {
    text: SharedString,
    opacity: f32,
    y: DefiniteLength,
    blur: f32,
}

impl RenderOnce for TextReveal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let whole = self.lines.join(" ");
        let mut root = div()
            .id(self.id.clone())
            .relative()
            .map(|this| match self.role {
                Role::Label => spoken(this, whole),
                role => this.role(role).aria_label(whole),
            });
        root.style().refine(&self.style);
        window.with_id(self.id, |window| {
            let reduced = motion::reduced_motion(cx);
            let view = self
                .while_in_view
                .then(|| in_view("in-view", VISIBLE, window, cx).once(self.once));
            let shown = view.as_ref().is_none_or(|view| view.seen(cx));
            // The same word or letter keeps its place when others come and go around it.
            let mut seen: HashMap<(SharedString, SharedString), usize> = HashMap::new();
            let mut nth = |line: SharedString, unit: SharedString| {
                let count = seen.entry((line, unit)).or_default();
                *count += 1;
                *count
            };
            let mut index = 0;
            let mut unit = |line: &SharedString, content: &str, window: &mut Window| {
                let content = SharedString::from(content.to_owned());
                let id = ElementId::from((content.clone(), nth(line.clone(), content.clone())));
                let delay = self.delay + index as f32 * self.stagger;
                index += 1;
                window.with_id(id, |window| {
                    let to = if shown { 1. } else { 0. };
                    if reduced {
                        let fade = Transition::tween(0.25, Ease::OUT).delay(delay * 0.3);
                        return Unit {
                            text: content,
                            opacity: animated_from("opacity", 0., to, fade, window, cx),
                            y: px(0.).into(),
                            blur: 0.,
                        };
                    }
                    let fade = Transition::tween(0.7, Ease::OUT).delay(delay);
                    let opacity = animated_from("opacity", 0., to, fade, window, cx);
                    let focus = Transition::tween(0.9, Ease::OUT).delay(delay);
                    let away = if shown { 0. } else { self.blur };
                    let blur = animated_from("blur", self.blur, away, focus, window, cx);
                    // `motion` animates the number in front of the unit.
                    let (start, percent) = match self.y_offset {
                        DefiniteLength::Fraction(fraction) => (fraction * 100., true),
                        DefiniteLength::Absolute(length) => {
                            (f32::from(length.to_pixels(window.rem_size())), false)
                        }
                    };
                    let rise = self.spring.delay(delay);
                    let away = if shown { 0. } else { start };
                    let y = animated_from("y", start, away, rise, window, cx);
                    Unit {
                        text: content,
                        opacity,
                        y: if percent {
                            gpui::relative(y / 100.)
                        } else {
                            px(y).into()
                        },
                        blur: blur.max(0.),
                    }
                })
            };
            let mut lines = Vec::new();
            for (number, line) in self.lines.iter().enumerate() {
                let boxes = window.with_id(("line", number), |window| {
                    words(line)
                        .into_iter()
                        .map(|word| match self.split {
                            TextRevealSplit::Word => vec![unit(line, word, window)],
                            TextRevealSplit::Char => word
                                .graphemes(true)
                                .map(|letter| unit(line, letter, window))
                                .collect(),
                        })
                        .collect()
                });
                lines.push(boxes);
            }
            root.children(view.map(|view| view.probe()))
                .child(Flow {
                    lines,
                    tracking: self.tracking,
                    balance: self.balance,
                })
                .children(self.children)
        })
    }
}

/// Lays out boxes of units that wrap like words, and draws each unit by itself.
struct Flow {
    lines: Vec<Vec<Vec<Unit>>>,
    tracking: f32,
    balance: bool,
}

struct Measured {
    /// The widths of each line's boxes.
    lines: Vec<Vec<f32>>,
    /// Every unit in order, with its place in its box.
    units: Vec<(Rc<Shaped>, f32)>,
    line_height: f32,
    /// How far GPUI may round a width it hands back.
    slack: f32,
    balance: bool,
}

/// A row of boxes: which of its line's they are, and how wide together.
#[derive(Clone, Debug, PartialEq)]
struct Row {
    boxes: std::ops::Range<usize>,
    width: f32,
}

fn wrap(boxes: &[f32], width: f32) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    for (nth, wide) in boxes.iter().enumerate() {
        match rows.last_mut() {
            Some(row) if row.width + wide <= width => {
                row.boxes.end += 1;
                row.width += wide;
            }
            _ => rows.push(Row {
                boxes: nth..nth + 1,
                width: *wide,
            }),
        }
    }
    rows
}

/// The rows of the narrowest width that needs no more of them than `width` does.
fn balance(boxes: &[f32], width: f32) -> Vec<Row> {
    let rows = wrap(boxes, width);
    if rows.len() < 2 {
        return rows;
    }
    let (mut low, mut high) = (0., width.min(boxes.iter().sum()));
    while high - low > 0.5 {
        let middle = (low + high) / 2.;
        if wrap(boxes, middle).len() > rows.len() {
            low = middle;
        } else {
            high = middle;
        }
    }
    wrap(boxes, high)
}

impl Measured {
    fn rows(&self, width: Option<f32>) -> Vec<Vec<Row>> {
        let width = width.map_or(f32::INFINITY, |width| width + self.slack);
        let set = if self.balance { balance } else { wrap };
        self.lines.iter().map(|line| set(line, width)).collect()
    }
}

impl Element for Flow {
    type RequestLayoutState = Rc<RefCell<Measured>>;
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
        let mut units = Vec::new();
        let mut lines = Vec::new();
        for line in &self.lines {
            let mut boxes = Vec::new();
            for unit_box in line {
                let mut width = 0.;
                for unit in unit_box {
                    let shaped = text(unit.text.clone())
                        .tracking(self.tracking)
                        .shape(&style, window);
                    let advance = shaped.clusters.last().map_or(0., |cluster| cluster.right);
                    units.push((Rc::new(shaped), width));
                    // Chromium's boxes are whole 1/64 pixels.
                    width += (advance * 64.).ceil() / 64.;
                }
                boxes.push(width);
            }
            lines.push(boxes);
        }
        let scale = window.scale_factor();
        let height = style
            .line_height
            .to_pixels(style.font_size, window.rem_size());
        let measured = Measured {
            lines,
            units,
            line_height: f32::from(height),
            slack: 0.5 / scale + 1. / 64.,
            balance: self.balance,
        };
        let measured = Rc::new(RefCell::new(measured));
        let id = window.request_measured_layout(Style::default(), {
            let measured = measured.clone();
            move |known, available, _, _| {
                let measured = measured.borrow();
                let width = known.width.or(match available.width {
                    AvailableSpace::Definite(width) => Some(width),
                    AvailableSpace::MinContent => Some(px(0.)),
                    AvailableSpace::MaxContent => None,
                });
                let rows = measured.rows(width.map(f32::from));
                let rows = rows.iter().flatten();
                let widest = rows.clone().map(|row| row.width).fold(0., f32::max);
                // GPUI rounds up, which would put what is centred off its place more often.
                size(widest, measured.line_height * rows.count() as f32)
                    .map(|side| px((side * scale).round() / scale))
            }
        });
        (id, measured)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        measured: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let measured = measured.borrow();
        let align = window.text_style().text_align;
        let line_height = px(measured.line_height);
        let mut shaped = measured.units.iter();
        let mut elements = Vec::new();
        let mut top = bounds.top();
        // Chromium draws each as a layer of its own, which sits on whole device pixels.
        let scale = window.scale_factor();
        let snap = |at: Pixels| px((f32::from(at) * scale).round() / scale);
        let rows = measured.rows(Some(f32::from(bounds.size.width)));
        for ((line, widths), rows) in self.lines.iter().zip(&measured.lines).zip(rows) {
            for row in rows {
                let free = f32::from(bounds.size.width) - row.width;
                let mut left = match align {
                    TextAlign::Left => 0.,
                    TextAlign::Center => free / 2.,
                    TextAlign::Right => free,
                };
                for nth in row.boxes {
                    for (unit, (shaped, x)) in line[nth].iter().zip(shaped.by_ref()) {
                        let origin = point(bounds.left() + px(left + x), top).map(snap);
                        let width = shaped.clusters.last().map_or(0., |cluster| cluster.right);
                        let space = size(px(width), line_height).map(AvailableSpace::Definite);
                        let mut element = unit.element(shaped.clone(), line_height);
                        element.prepaint_as_root(origin, space, window, cx);
                        elements.push(element);
                    }
                    left += widths[nth];
                }
                top += line_height;
            }
        }
        elements
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        elements: &mut Vec<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) {
        for element in elements {
            element.paint(window, cx);
        }
    }
}

impl Unit {
    fn element(&self, shaped: Rc<Shaped>, line_height: Pixels) -> AnyElement {
        let y = match self.y {
            DefiniteLength::Fraction(fraction) => f32::from(line_height) * fraction,
            DefiniteLength::Absolute(length) => f32::from(length.to_pixels(px(16.))),
        };
        let letters = drawing(move |bounds, window, _| {
            let style = window.text_style();
            let origin = bounds.origin + point(px(0.), px(shaped.baseline));
            without_font_smoothing(|| {
                for line in shaped.wrap(None, None) {
                    paint_line(&shaped, &line, origin, &style, window);
                }
            });
        });
        effect(letters.size_full())
            .transform(Transform::new().translate(0., y))
            .opacity(self.opacity)
            .blur(self.blur)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_keep_the_space_that_follows_them() {
        assert_eq!(words("Motion that  feels"), ["Motion ", "that  ", "feels"]);
        assert_eq!(words("  $ cd\t"), ["  ", "$ ", "cd\t"]);
        assert_eq!(words("   "), ["   "]);
        assert!(words("").is_empty());
    }

    fn rows(rows: Vec<Row>) -> Vec<usize> {
        rows.iter().map(|row| row.boxes.len()).collect()
    }

    #[test]
    fn boxes_wrap_and_balance() {
        let boxes = [30., 30., 30., 30.];
        assert_eq!(rows(wrap(&boxes, 100.)), [3, 1]);
        assert_eq!(rows(balance(&boxes, 100.)), [2, 2]);
        assert_eq!(rows(balance(&boxes, 200.)), [4]);
        // One that is wider than the line gets a line to itself.
        assert_eq!(rows(wrap(&[300., 10.], 100.)), [1, 1]);
        assert_eq!(wrap(&[], 100.), []);
    }
}

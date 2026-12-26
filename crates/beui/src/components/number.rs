//! Numbers that move when they change, and the formatting that goes with them.
//!
//! [`NumberTicker`] rolls each digit, [`AnimatedNumber`] counts, and [`DigitSwap`] trades
//! characters in fixed slots. [`NumberFormat`] and [`to_fixed`] write numbers as JavaScript does.

pub use crate::format::{NumberFormat, to_fixed};

use crate::{format::round, prelude::*};
use beui_enhance::without_font_smoothing;
use gpui::{Bounds, ContentMask, Point, TextStyle};
use std::{cell::Cell, rc::Rc, time::Duration};

type Format = Box<dyn FnOnce(f64) -> SharedString>;

/// Rolls every digit of a number to its new value.
///
/// ```
/// # use beui::{number::{NumberFormat, NumberTicker}, prelude::*};
/// const PRICE: NumberFormat = NumberFormat::new().decimals(2);
///
/// NumberTicker::new("price", 1234.5)
///     .decimals(2)
///     .format(|value| PRICE.format(value))
///     .prefix("$")
///     .type_2xl()
///     .semibold();
/// ```
#[derive(IntoElement)]
pub struct NumberTicker {
    id: ElementId,
    value: f64,
    pad: usize,
    decimals: usize,
    duration: f32,
    stagger: f32,
    start_on_view: bool,
    animate_on_mount: bool,
    prefix: SharedString,
    suffix: SharedString,
    blur: bool,
    grouped: bool,
    format: Option<Format>,
    tracking: f32,
    style: StyleRefinement,
}

impl NumberTicker {
    /// `value` is rounded to a whole number unless there are [`decimals`](Self::decimals). `id` is
    /// unique among its siblings: a new value under the same one rolls on from the last.
    pub fn new(id: impl Into<ElementId>, value: f64) -> Self {
        Self {
            id: id.into(),
            value,
            pad: 0,
            decimals: 0,
            duration: 0.9,
            stagger: 0.04,
            start_on_view: true,
            animate_on_mount: true,
            prefix: SharedString::default(),
            suffix: SharedString::default(),
            blur: false,
            grouped: false,
            format: None,
            tracking: 0.,
            style: StyleRefinement::default(),
        }
    }

    /// Fills up with zeros on the left to this many characters.
    pub fn pad(mut self, characters: usize) -> Self {
        self.pad = characters;
        self
    }

    /// Fraction digits to keep, 0 by default. The value is rounded to them before
    /// [`format`](Self::format) sees it.
    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = decimals;
        self
    }

    /// How long each digit rolls for: 0.9 seconds by default.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration.as_secs_f32();
        self
    }

    /// Time between one digit's start and the next one's on the first roll. 40ms by default.
    pub fn stagger(mut self, stagger: Duration) -> Self {
        self.stagger = stagger.as_secs_f32();
        self
    }

    /// Whether to show zeros until most of it is visible, and roll then. On by default.
    pub fn start_on_view(mut self, wait: bool) -> Self {
        self.start_on_view = wait;
        self
    }

    /// Whether the first value rolls in. On by default; when off only later changes roll.
    pub fn animate_on_mount(mut self, animate: bool) -> Self {
        self.animate_on_mount = animate;
        self
    }

    /// Still text before the number.
    pub fn prefix(mut self, prefix: impl Into<SharedString>) -> Self {
        self.prefix = prefix.into();
        self
    }

    /// Still text after the number.
    pub fn suffix(mut self, suffix: impl Into<SharedString>) -> Self {
        self.suffix = suffix.into();
        self
    }

    /// Blurs digits as they start to roll.
    pub fn blur(mut self, blur: bool) -> Self {
        self.blur = blur;
        self
    }

    /// Separates thousands with commas: beUI's `locale`, for American English.
    pub fn grouped(mut self, grouped: bool) -> Self {
        self.grouped = grouped;
        self
    }

    /// Writes the rounded value. The digits of the result roll and everything else stands still.
    pub fn format<S: Into<SharedString>>(
        mut self,
        format: impl FnOnce(f64) -> S + 'static,
    ) -> Self {
        self.format = Some(Box::new(|value| format(value).into()));
        self
    }

    /// Letter spacing in em. See [`tracking`](crate::text::tracking).
    pub fn tracking(mut self, em: f32) -> Self {
        self.tracking = em;
        self
    }

    fn text(&mut self) -> String {
        let factor = 10f64.powi(self.decimals as i32);
        let rounded = round(self.value * factor) / factor;
        let text = match self.format.take() {
            Some(format) => format(rounded).to_string(),
            None if self.grouped => NumberFormat::new().decimals(self.decimals).format(rounded),
            None => to_fixed(rounded, self.decimals),
        };
        let missing = self.pad.saturating_sub(text.chars().count());
        "0".repeat(missing) + &text
    }
}

impl Styled for NumberTicker {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NumberTicker {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let text = self.text();
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let view = crate::interaction::in_view("in-view", 0.6, window, cx);
            let armed = !self.start_on_view || !self.animate_on_mount || view.seen(cx);
            let count = text.chars().count();
            let entered = self.entered(armed, count, window, cx);
            let type_ = Type::new(&self.style, self.tracking, window);

            let mut row = Row::default();
            row.still(&type_, &self.prefix, window);
            for (nth, character) in text.chars().enumerate() {
                let Some(digit) = character.to_digit(10) else {
                    row.still(&type_, character.encode_utf8(&mut [0; 4]), window);
                    continue;
                };
                // Counted from the right, so that a growing number keeps its ones and tens.
                let place = ElementId::from(("place", count - 1 - nth));
                let delay = if entered {
                    0.
                } else {
                    nth as f32 * self.stagger
                };
                let digit = if armed { digit } else { 0 };
                window.with_id(place, |window| {
                    self.digit(digit as f32, delay, &type_, &mut row, window, cx)
                });
            }
            row.still(&type_, &self.suffix, window);

            let label = format!("{}{text}{}", self.prefix, self.suffix);
            root(id, label, row.element(type_, window), self.style).child(view.probe())
        })
    }
}

impl NumberTicker {
    /// Whether the first roll is over. Later ones start every digit at once.
    fn entered(&self, armed: bool, count: usize, window: &mut Window, cx: &mut App) -> bool {
        let entered = window.use_keyed_state("entered", cx, |_, _| !self.animate_on_mount);
        if armed && !*entered.read(cx) {
            let total = self.duration + count as f32 * self.stagger;
            let key = (count, self.duration, self.stagger);
            if motion::elapsed("entering", key, Some(total), window, cx) >= total {
                entered.update(cx, |entered, _| *entered = true);
            }
        }
        *entered.read(cx)
    }

    fn digit(
        &self,
        digit: f32,
        delay: f32,
        type_: &Type,
        row: &mut Row,
        window: &mut Window,
        cx: &mut App,
    ) {
        let reduce = motion::reduced_motion(cx);
        let transition = if reduce {
            Transition::NONE
        } else {
            Transition::tween(self.duration, Ease::OUT).delay(delay)
        };
        let from = if self.animate_on_mount { 0. } else { digit };
        let at = animated_from("roll", from, digit, transition, window, cx);
        let blur = if self.blur && !reduce {
            10. * (1. - self.focus(digit, delay, window, cx))
        } else {
            0.
        };
        // The blur reaches into the slot from the digits next to it.
        let reach = if blur > 0. { 1. } else { 0. };
        let first = (at.floor() - reach).max(0.) as u32;
        let last = (at.ceil() + reach).min(9.) as u32;
        let glyphs = (first..=last).filter_map(|n| {
            Some(Glyph {
                character: char::from_digit(n, 10)?,
                y: (n as f32 - at) * type_.cell,
                opacity: 1.,
                color: None,
            })
        });
        row.slot(type_, type_.ch, blur, glyphs.collect());
    }

    /// How sharp the digit is, from 0 when it has just changed to 1.
    fn focus(&self, digit: f32, delay: f32, window: &mut Window, cx: &mut App) -> f32 {
        let changed = window.use_keyed_state("changed", cx, |_, _| (digit, None));
        let now = motion::now(cx);
        let since = changed.update(cx, |(last, since), _| {
            if *last != digit {
                *last = digit;
                *since = Some(now + f64::from(delay));
            }
            *since
        });
        let Some(since) = since else { return 1. };
        let t = (now - since) as f32 / (self.duration * 0.75).min(0.32);
        // Not a number when the duration is 0.
        if t.is_nan() || t >= 1. {
            return 1.;
        }
        window.request_animation_frame();
        Ease::OUT.at(t)
    }
}

/// Counts to a number, starting from 0 and then from each value to the next.
///
/// A change halfway through a count starts the new one at the value it was counting to, as beUI
/// does.
///
/// ```
/// # use beui::{number::AnimatedNumber, prelude::*};
/// AnimatedNumber::new("users", 129_480.).type_4xl().semibold();
/// ```
#[derive(IntoElement)]
pub struct AnimatedNumber {
    id: ElementId,
    value: f64,
    duration: f32,
    format: Option<Format>,
    start_on_view: bool,
    tracking: f32,
    style: StyleRefinement,
}

impl AnimatedNumber {
    /// Counts to `value` once most of it is in view. `id` is unique among its siblings: a new value
    /// under the same one counts on from the last.
    pub fn new(id: impl Into<ElementId>, value: f64) -> Self {
        Self {
            id: id.into(),
            value,
            duration: 1.2,
            format: None,
            start_on_view: true,
            tracking: 0.,
            style: StyleRefinement::default(),
        }
    }

    /// How long each count takes: 1.2 seconds by default.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration.as_secs_f32();
        self
    }

    /// Writes the number of each frame, which is seldom whole. Rounds and groups by default.
    pub fn format<S: Into<SharedString>>(
        mut self,
        format: impl FnOnce(f64) -> S + 'static,
    ) -> Self {
        self.format = Some(Box::new(|value| format(value).into()));
        self
    }

    /// Whether to stay at 0 until most of it is visible. On by default.
    pub fn start_on_view(mut self, wait: bool) -> Self {
        self.start_on_view = wait;
        self
    }

    /// Letter spacing in em. See [`tracking`](crate::text::tracking).
    pub fn tracking(mut self, em: f32) -> Self {
        self.tracking = em;
        self
    }
}

impl Styled for AnimatedNumber {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for AnimatedNumber {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let view = crate::interaction::in_view("in-view", 0.6, window, cx);
            let shown = if !self.start_on_view || view.seen(cx) {
                // Where this count started, and where it ends.
                let trip = window.use_keyed_state("trip", cx, |_, _| (0f64, 0f64));
                let (from, to) = trip.update(cx, |trip, _| {
                    // By their bits, because NaN differs from itself and would count for ever.
                    if trip.1.to_bits() != self.value.to_bits() {
                        *trip = (trip.1, self.value);
                    }
                    *trip
                });
                let duration = if motion::reduced_motion(cx) {
                    0.
                } else {
                    self.duration
                };
                let elapsed = motion::elapsed("count", to.to_bits(), Some(duration), window, cx);
                if elapsed >= duration {
                    to
                } else {
                    from + (to - from) * f64::from(Ease::OUT.at(elapsed / duration))
                }
            } else {
                0.
            };
            let label = match self.format {
                Some(format) => format(shown),
                None => NumberFormat::new().format(round(shown)).into(),
            };
            let mut root = div()
                .id(id)
                .relative()
                .role(gpui::Role::Label)
                .aria_value(label.clone())
                .child(view.probe())
                .child(text(label).tabular().tracking(self.tracking));
            root.style().refine(&self.style);
            root
        })
    }
}

/// Where the next character of a [`DigitSwap`] comes from: from below, or from above.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DigitSwapDirection {
    /// It rises from below, and the old one leaves upwards.
    #[default]
    Up,
    /// It drops from above, and the old one leaves downwards.
    Down,
}

/// Characters in fixed slots, where each one that changes trades places with the next.
///
/// ```
/// # use beui::{number::{DigitSwap, DigitSwapDirection}, prelude::*};
/// # let revealed = true;
/// DigitSwap::new("card", if revealed { "4242 0806" } else { "•••• 0806" })
///     .direction(if revealed { DigitSwapDirection::Up } else { DigitSwapDirection::Down })
///     .mono();
/// ```
#[derive(IntoElement)]
pub struct DigitSwap {
    id: ElementId,
    value: SharedString,
    animation_key: Option<SharedString>,
    direction: DigitSwapDirection,
    duration: f32,
    stagger: f32,
    color: Option<Hsla>,
    suffix: (usize, Option<Hsla>),
    tracking: f32,
    style: StyleRefinement,
}

impl DigitSwap {
    /// `value` is there at once. `id` is unique among its siblings: a new value under the same one
    /// swaps the characters that differ, slot by slot from the left.
    pub fn new(id: impl Into<ElementId>, value: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            value: value.into(),
            animation_key: None,
            direction: DigitSwapDirection::default(),
            duration: 0.18,
            stagger: 0.006,
            color: None,
            suffix: (0, None),
            tracking: 0.,
            style: StyleRefinement::default(),
        }
    }

    /// Swaps every character when this changes, also those that stay the same.
    pub fn animation_key(mut self, key: impl Into<SharedString>) -> Self {
        self.animation_key = Some(key.into());
        self
    }

    /// Where new characters come from, [`DigitSwapDirection::Up`] by default. With reduced motion
    /// they fade in place.
    pub fn direction(mut self, direction: DigitSwapDirection) -> Self {
        self.direction = direction;
        self
    }

    /// How long each character takes: 180ms by default.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration.as_secs_f32();
        self
    }

    /// Time between one character's start and the next one's. 6ms by default.
    pub fn stagger(mut self, stagger: Duration) -> Self {
        self.stagger = stagger.as_secs_f32();
        self
    }

    /// Colors the characters. One that leaves keeps the color it had.
    pub fn glyph_color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Colors the last `characters` differently.
    pub fn suffix_color(mut self, characters: usize, color: impl Into<Hsla>) -> Self {
        self.suffix = (characters, Some(color.into()));
        self
    }

    /// Letter spacing in em. See [`tracking`](crate::text::tracking).
    pub fn tracking(mut self, em: f32) -> Self {
        self.tracking = em;
        self
    }
}

impl Styled for DigitSwap {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for DigitSwap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let type_ = Type::new(&self.style, self.tracking, window);
            let suffix = self.value.chars().count().saturating_sub(self.suffix.0);
            let mut row = Row::default();
            for (position, character) in self.value.chars().enumerate() {
                if character == ' ' {
                    row.width += unit(0.7 * type_.ch);
                    continue;
                }
                let color = if position >= suffix {
                    self.suffix.1.or(self.color)
                } else {
                    self.color
                };
                let width = if character.is_ascii_digit() {
                    type_.ch
                } else {
                    type_.width(character.encode_utf8(&mut [0; 4]), window)
                };
                let glyphs = window.with_id(("slot", position), |window| {
                    self.glyphs(character, position, color, &type_, window, cx)
                });
                row.slot(&type_, width, 0., glyphs);
            }
            root(id, self.value, row.element(type_, window), self.style)
        })
    }
}

impl DigitSwap {
    /// The character in a slot and those that are leaving it.
    fn glyphs(
        &self,
        character: char,
        position: usize,
        color: Option<Hsla>,
        type_: &Type,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<Glyph> {
        let reduce = motion::reduced_motion(cx);
        let transition = if reduce {
            Transition::tween(self.duration.min(0.12), Ease::OUT)
        } else {
            Transition::tween(self.duration, Ease::OUT).delay(position as f32 * self.stagger)
        };
        let from = match self.direction {
            _ if reduce => 0.,
            DigitSwapDirection::Up => 0.45,
            DigitSwapDirection::Down => -0.45,
        };
        let key = (character, self.animation_key.clone());
        let present = motion::presence_list("glyphs", &[key], transition, transition, window, cx);
        let glyphs = present.into_iter().map(|item| {
            let (character, key) = item.key;
            let key = format!("{character}-{}", key.unwrap_or_default());
            window.with_id(SharedString::from(key), |window| {
                let open = item.presence.open;
                let color = remembered("color", color, open, window, cx);
                let hidden = |y| [0., y];
                let start = if item.initial { [1., 0.] } else { hidden(from) };
                let target = if open { [1., 0.] } else { hidden(-from) };
                let [opacity, y] = animated_from("motion", start, target, transition, window, cx);
                Glyph {
                    character,
                    y: y * type_.cell,
                    opacity,
                    color,
                }
            })
        });
        glyphs.collect()
    }
}

/// `value` as it was when this was last `current`.
fn remembered<T: Clone + 'static>(
    id: &'static str,
    value: T,
    current: bool,
    window: &mut Window,
    cx: &mut App,
) -> T {
    let last = window.use_keyed_state(id, cx, |_, _| value.clone());
    if current {
        last.update(cx, |last, _| *last = value);
    }
    last.read(cx).clone()
}

/// Chromium lays out in 1/64 pixels.
fn unit(length: f32) -> f32 {
    (length * 64.).floor() / 64.
}

/// How a component's characters are set.
struct Type {
    style: TextStyle,
    size: f32,
    line_height: f32,
    /// How far down a line and a slot the baseline is.
    baselines: (f32, f32),
    /// A slot's height, 1.1em.
    cell: f32,
    /// A digit slot's width, CSS `1ch`.
    ch: f32,
    tracking: f32,
}

impl Type {
    fn new(style: &StyleRefinement, tracking: f32, window: &mut Window) -> Self {
        let mut text_style = window.text_style();
        text_style.refine(&style.text);
        let size = text_style.font_size.to_pixels(window.rem_size());
        let system = window.text_system();
        let font = system.resolve_font(&text_style.font());
        // A font without a zero gets half an em, as in CSS.
        let ch = system.ch_advance(font, size).unwrap_or(size / 2.);
        let cell = unit(f32::from(size) * 1.1);
        let line = text("0").shape(&text_style, window);
        let slot = TextStyle {
            line_height: px(cell).into(),
            ..text_style.clone()
        };
        let slot = text("0").shape(&slot, window);
        Self {
            style: text_style,
            size: size.into(),
            line_height: line.line_height,
            baselines: (line.baseline, slot.baseline),
            cell,
            ch: unit(ch.into()),
            tracking,
        }
    }

    fn text(&self, content: &str) -> crate::text::Text {
        text(content.to_string())
            .tabular()
            .tracking(self.tracking)
            .nowrap()
    }

    fn width(&self, content: &str, window: &mut Window) -> f32 {
        let shaped = self.text(content).shape(&self.style, window);
        shaped
            .clusters
            .last()
            .map_or(0., |last| (last.right * 64.).ceil() / 64.)
    }

    /// Paints text from its line's top left corner.
    fn paint(
        &self,
        content: &str,
        at: gpui::Point<Pixels>,
        line_height: f32,
        color: Hsla,
        window: &mut Window,
    ) {
        let style = TextStyle {
            line_height: px(line_height).into(),
            color,
            ..self.style.clone()
        };
        let shaped = self.text(content).shape(&style, window);
        for line in shaped.wrap(None, None) {
            let origin = at + point(px(0.), px(shaped.baseline));
            crate::text::paint_line(&shaped, &line, origin, &style, window);
        }
    }

    /// Paints `glyphs` in the middle of a slot, each at its own height.
    fn paint_slot(&self, glyphs: &[Glyph], slot: Bounds<Pixels>, window: &mut Window) {
        for glyph in glyphs {
            let content = glyph.character.encode_utf8(&mut [0; 4]).to_string();
            let left = (f32::from(slot.size.width) - self.width(&content, window)) / 2.;
            let top = (self.cell - self.size) / 2. + glyph.y;
            let color = glyph.color.unwrap_or(self.style.color);
            let at = slot.origin + point(px(left), px(top));
            self.paint(&content, at, self.size, alpha(color, glyph.opacity), window);
        }
    }
}

/// A character in a slot, `y` pixels below its place.
struct Glyph {
    character: char,
    y: f32,
    opacity: f32,
    color: Option<Hsla>,
}

/// Characters side by side on one baseline. It paints them itself: GPUI can't align text by its
/// baseline, and rounds the place of every element to a device pixel, which adds up along the row.
#[derive(Default)]
struct Row {
    items: Vec<RowItem>,
    width: f32,
}

struct RowItem {
    left: f32,
    width: f32,
    height: f32,
    baseline: f32,
    content: RowContent,
}

enum RowContent {
    Still(SharedString),
    Slot { glyphs: Vec<Glyph>, blur: f32 },
}

impl Row {
    fn still(&mut self, type_: &Type, content: &str, window: &mut Window) {
        if !content.is_empty() {
            self.push(RowItem {
                left: self.width,
                width: type_.width(content, window),
                height: type_.line_height,
                baseline: type_.baselines.0,
                content: RowContent::Still(content.to_string().into()),
            });
        }
    }

    fn slot(&mut self, type_: &Type, width: f32, blur: f32, glyphs: Vec<Glyph>) {
        self.push(RowItem {
            left: self.width,
            width,
            height: type_.cell,
            baseline: type_.baselines.1,
            content: RowContent::Slot { glyphs, blur },
        });
    }

    fn push(&mut self, item: RowItem) {
        self.width += item.width;
        self.items.push(item);
    }

    fn element(self, type_: Type, window: &Window) -> gpui::Div {
        let type_ = Rc::new(type_);
        let above = self
            .items
            .iter()
            .fold(0., |max: f32, item| max.max(item.baseline));
        let height = self.items.iter().fold(0., |max: f32, item| {
            max.max(above - item.baseline + item.height)
        });
        let row = div().relative().flex_none().w(px(self.width)).h(px(height));
        let mut blurred = Vec::new();
        let mut sharp = Vec::new();
        for item in self.items {
            let place = Bounds::new(
                point(px(item.left), px(above - item.baseline)),
                size(px(item.width), px(item.height)),
            );
            match item.content {
                RowContent::Slot { glyphs, blur } if blur > 0. => {
                    let type_ = type_.clone();
                    let column = gpui::canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            without_font_smoothing(|| type_.paint_slot(&glyphs, bounds, window))
                        },
                    );
                    // CSS clips the slot after it blurs the digits, which a content mask can't.
                    let slot = div()
                        .size_full()
                        .child(effect(column.size_full()).blur(blur));
                    let slot = div()
                        .absolute()
                        .left(place.origin.x)
                        .top(place.origin.y)
                        .w(place.size.width)
                        .h(place.size.height)
                        .child(effect(slot).clip());
                    blurred.push(slot);
                }
                content => sharp.push((place, content)),
            }
        }
        // GPUI moves what starts halfway between two device pixels, as a centred row can, to the
        // first one. Something a quarter further on then lands on the second one, and tells.
        let ahead = Rc::new(Cell::new(Point::default()));
        let probe = gpui::canvas(
            {
                let ahead = ahead.clone();
                move |bounds, _, _| ahead.set(bounds.origin)
            },
            |_, _, _, _| {},
        );
        let scale = window.scale_factor();
        let quarter = |length: f32| gpui::relative(0.25 / (length * scale).max(1.));
        let probe = probe
            .absolute()
            .left(quarter(self.width))
            .top(quarter(height))
            .size_0();
        let canvas = gpui::canvas(
            |_, _, _| {},
            move |mut bounds, _, window, _| {
                bounds.origin += (ahead.get() - bounds.origin) * 0.5;
                without_font_smoothing(|| {
                    for (place, content) in &sharp {
                        let place = Bounds::new(bounds.origin + place.origin, place.size);
                        match content {
                            RowContent::Still(content) => {
                                let height = place.size.height.into();
                                let color = type_.style.color;
                                type_.paint(content, place.origin, height, color, window);
                            }
                            RowContent::Slot { glyphs, .. } => {
                                let mask = ContentMask { bounds: place };
                                window.with_content_mask(Some(mask), |window| {
                                    type_.paint_slot(glyphs, place, window)
                                });
                            }
                        }
                    }
                })
            },
        );
        row.child(probe).child(canvas.cover()).children(blurred)
    }
}

/// The element of a component made of a row, read out as `label`.
fn root(
    id: ElementId,
    label: impl Into<SharedString>,
    row: gpui::Div,
    style: StyleRefinement,
) -> gpui::Stateful<gpui::Div> {
    let mut root = div()
        .id(id)
        .relative()
        .flex()
        .items_start()
        .role(gpui::Role::Label)
        .aria_value(label)
        .child(row);
    root.style().refine(&style);
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{TestAppContext, VisualTestContext};

    #[test]
    fn tickers_round_group_and_pad() {
        let ticker = |value| NumberTicker::new("n", value);
        assert_eq!(ticker(1234.6).text(), "1235");
        assert_eq!(ticker(1234.5).grouped(true).decimals(2).text(), "1,234.50");
        assert_eq!(ticker(7.).pad(3).text(), "007");
        assert_eq!(
            ticker(1.23456).decimals(2).format(|v| v.to_string()).text(),
            "1.23"
        );
    }

    struct Stage(Box<dyn Fn(&mut App) -> AnyElement>);

    impl gpui::Render for Stage {
        fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
            div().size_full().p_5().child((self.0)(cx))
        }
    }

    fn open(
        draw: impl Fn(&mut App) -> AnyElement + 'static,
        cx: &mut TestAppContext,
    ) -> &mut VisualTestContext {
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Stage(Box::new(draw)));
        cx.update(|window, _| window.activate_window());
        frames(cx, 2);
        cx
    }

    /// Returns in how many of the frames something waited for the next one.
    fn frames(cx: &mut VisualTestContext, count: usize) -> usize {
        let mut busy = 0;
        for _ in 0..count {
            cx.executor()
                .advance_clock(std::time::Duration::from_millis(16));
            busy += usize::from(cx.update(|window, cx| window.simulate_next_frame(cx)) > 0);
            cx.run_until_parked();
        }
        busy
    }

    fn redraw(cx: &mut VisualTestContext) {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }

    #[gpui::test]
    fn numbers_come_to_rest_after_every_change(cx: &mut TestAppContext) {
        let value = Rc::new(Cell::new(0.));
        let shown = value.clone();
        let cx = open(
            move |_| {
                let value = shown.get();
                div()
                    .child(NumberTicker::new("ticker", value).decimals(2).blur(true))
                    .child(AnimatedNumber::new("number", value))
                    .child(DigitSwap::new("swap", value.to_string()))
                    .into_any_element()
            },
            cx,
        );
        for next in [999.99, 1000., -5.25, 0., f64::NAN, f64::INFINITY, 1e300, 7.] {
            // Changes again on the way.
            value.set(next + 1.);
            redraw(cx);
            assert!(frames(cx, 5) > 0, "{next} doesn't move");
            value.set(next);
            redraw(cx);
            frames(cx, 200);
            assert_eq!(frames(cx, 10), 0, "{next} never comes to rest");
        }
    }

    #[gpui::test]
    fn a_count_ends_at_its_number(cx: &mut TestAppContext) {
        let last = Rc::new(Cell::new(0.));
        let seen = last.clone();
        let cx = open(
            move |_| {
                let seen = seen.clone();
                AnimatedNumber::new("number", 1234.5)
                    .format(move |value| {
                        seen.set(value);
                        value.to_string()
                    })
                    .into_any_element()
            },
            cx,
        );
        frames(cx, 30);
        assert!(last.get() > 0. && last.get() < 1234.5);
        frames(cx, 60);
        assert_eq!(last.get(), 1234.5);
    }

    #[gpui::test]
    fn odd_texts_draw(cx: &mut TestAppContext) {
        let cx = open(
            |_| {
                div()
                    .child(DigitSwap::new("empty", ""))
                    .child(DigitSwap::new("long", "12 é漢🙂".repeat(20)))
                    .child(NumberTicker::new("blank", 1.).format(|_| ""))
                    .child(
                        NumberTicker::new("still", 1.)
                            .duration(Duration::ZERO)
                            .stagger(Duration::ZERO)
                            .blur(true),
                    )
                    .child(AnimatedNumber::new("now", 1.).duration(Duration::ZERO))
                    .into_any_element()
            },
            cx,
        );
        frames(cx, 200);
        assert_eq!(frames(cx, 10), 0);
    }

    #[gpui::test]
    fn a_screen_reader_reads_the_number(cx: &mut TestAppContext) {
        let tree = crate::aria::testing::read(cx, || DigitSwap::new("digits", "42"));
        assert!(tree.contains(r#"Label ="42""#), "{tree}");
    }
}

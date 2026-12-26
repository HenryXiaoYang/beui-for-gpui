//! Loading indicators.

use crate::{
    Filter,
    prelude::*,
    vector::{Placement, Stroke, SvgPath, SvgPathBuilder, drawing},
};
use gpui::{Bounds, Point, Task};
use std::{
    f32::consts::{PI, TAU},
    time::Duration,
};

/// Which animation a [`Loader`] shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LoaderVariant {
    /// A quarter of a ring that goes round on a faint one.
    #[default]
    Spinner,
    /// Three dots in a row that hop one after the other.
    Dots,
    /// Four upright bars that grow and shrink one after the other.
    Bars,
    /// Three by three dots that light up from one corner to the opposite one.
    DotMatrix,
    /// Squares that light in the order of a dithering pattern.
    Dither,
    /// A shape that turns into another: circle, square, triangle, hexagon, diamond.
    Morph,
    /// A dot that goes round with a tail of smaller, fainter ones.
    Comet,
    /// Random letters that settle into [`Loader::word`].
    Scramble,
    /// Two drops that merge and part.
    Metaballs,
    /// Newton's cradle: five balls in a row, of which the outer ones swing in turn. It stands still
    /// with reduced motion.
    Newton,
    /// Two strands of dots that wind around each other.
    Helix,
    /// A number and bar that count to 100 over and over.
    Percent,
    /// The braille spinner of command line tools.
    Ascii,
    /// A line that turns, made of the characters `|`, `/`, `-` and `\`.
    AsciiLine,
    /// A full braille character with a gap that goes round.
    AsciiBraille,
    /// A block character that fills from the bottom and empties again.
    AsciiBlocks,
    /// A single braille dot that goes round.
    AsciiBounce,
}

impl LoaderVariant {
    fn glyphs(self) -> Option<&'static [&'static str]> {
        Some(match self {
            Self::Ascii => &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"],
            Self::AsciiLine => &["|", "/", "-", "\\"],
            Self::AsciiBraille => &["⣾", "⣽", "⣻", "⢿", "⡿", "⣟", "⣯", "⣷"],
            Self::AsciiBlocks => &[
                "▁", "▂", "▃", "▄", "▅", "▆", "▇", "█", "▇", "▆", "▅", "▄", "▃", "▂",
            ],
            Self::AsciiBounce => &["⠁", "⠂", "⠄", "⡀", "⢀", "⠠", "⠐", "⠈"],
            _ => return None,
        })
    }
}

/// An endless loading indicator in the text color. With reduced motion it only pulses.
///
/// Every frame of it draws the window again, except that the variants made of text only do so when
/// the text changes. Scrolled out of sight or in a covered window it draws nothing.
///
/// ```
/// # use beui::{loader::{Loader, LoaderVariant}, prelude::*};
/// Loader::new("saving").variant(LoaderVariant::Dots).size(24.).aria_label("Saving");
/// ```
#[derive(IntoElement)]
pub struct Loader {
    id: ElementId,
    variant: LoaderVariant,
    size: f32,
    speed: f32,
    label: SharedString,
    word: SharedString,
    style: StyleRefinement,
}

impl Loader {
    /// A 32px spinner that takes a second for each turn. `id` is unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            variant: LoaderVariant::default(),
            size: 32.,
            speed: 1.,
            label: "Loading".into(),
            word: "LOADING".into(),
            style: StyleRefinement::default(),
        }
    }

    /// The animation to show, [`LoaderVariant::Spinner`] by default. Another one starts from its
    /// beginning.
    pub fn variant(mut self, variant: LoaderVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Side of the square everything scales from, in pixels. 32 by default.
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = f32::from(size.into());
        self
    }

    /// How long a cycle takes: 1 second by default.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.speed = duration.as_secs_f32();
        self
    }

    /// What assistive technology announces. "Loading" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// The word [`LoaderVariant::Scramble`] resolves to. "LOADING" by default.
    pub fn word(mut self, word: impl Into<SharedString>) -> Self {
        self.word = word.into();
        self
    }
}

impl Styled for Loader {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Loader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.style.text.color.unwrap_or(cx.theme().foreground);
        let part = Part {
            size: self.size.max(0.),
            speed: self.speed.max(0.05),
            reduce: motion::reduced_motion(cx),
            color,
            t: 0.,
        };
        // Browsers drop fractions of a millisecond from an interval.
        let every = match self.variant {
            LoaderVariant::Percent => Some(PERCENT_TICK),
            LoaderVariant::Scramble => {
                let letters = self.word.chars().count().max(1);
                Some(part.speed / letters as f32 * 0.55 * 1000.)
            }
            variant => variant.glyphs().map(|glyphs| {
                let cycle = if part.reduce { 2.5 } else { 1. } * part.speed;
                cycle / glyphs.len() as f32 * 1000.
            }),
        };
        let every = every.map(|every| (f64::from(every) + 1e-3).floor().max(1.));
        let still = part.reduce
            && matches!(
                self.variant,
                LoaderVariant::Newton | LoaderVariant::Scramble
            );
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let restart = (self.variant, part.speed, part.reduce);
            let now = motion::now(cx);
            let clock = window.use_keyed_state("clock", cx, |_, _| (restart, now));
            let t = clock.update(cx, |clock, _| {
                if clock.0 != restart {
                    *clock = (restart, now);
                }
                now - clock.1
            });
            let part = Part { t, ..part };
            let tick = every.map_or(0, |every| ticks(t, every));
            let timer = window.use_keyed_state("timer", cx, |_, _| None::<Task<()>>);
            let sight = gpui::canvas(
                move |bounds: Bounds<Pixels>, window, cx| {
                    // Dots and balls leave the box a little.
                    let bounds = bounds.dilate(px(part.size / 2.));
                    if still || bounds.intersect(&window.content_mask().bounds).is_empty() {
                        return;
                    }
                    let Some(every) = every else {
                        return window.request_animation_frame();
                    };
                    let wait = (every * (tick + 1) as f64 / 1000. - t).max(0.001);
                    let view = window.current_view();
                    let task = cx.spawn(async move |cx| {
                        let wait = Duration::from_secs_f64(wait);
                        cx.background_executor().timer(wait).await;
                        cx.update(|cx| cx.notify(view));
                    });
                    timer.update(cx, |timer, _| *timer = Some(task));
                },
                |_, _, _, _| {},
            );
            let content = match self.variant {
                LoaderVariant::Spinner => part.spinner().into_any_element(),
                LoaderVariant::Dots => part.dots().into_any_element(),
                LoaderVariant::Bars => part.bars().into_any_element(),
                LoaderVariant::DotMatrix => part.dot_matrix().into_any_element(),
                LoaderVariant::Dither => part.dither().into_any_element(),
                LoaderVariant::Morph => part.morph().into_any_element(),
                LoaderVariant::Comet => part.comet().into_any_element(),
                LoaderVariant::Scramble => part
                    .scramble(self.word, tick, window, cx)
                    .into_any_element(),
                LoaderVariant::Metaballs => part.metaballs().into_any_element(),
                LoaderVariant::Newton => part.newton().into_any_element(),
                LoaderVariant::Helix => part.helix().into_any_element(),
                LoaderVariant::Percent => part.percent(tick).into_any_element(),
                variant => part
                    .ascii(variant.glyphs().unwrap_or(&[" "]), tick)
                    .into_any_element(),
            };
            let mut root = div()
                .id(id)
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .text_color(color)
                .when(!self.label.is_empty(), |this| {
                    this.announce(self.label, gpui::accesskit::Live::Polite)
                });
            root.style().refine(&self.style);
            root.child(sight.cover()).child(content)
        })
    }
}

#[derive(Clone, Copy)]
struct Part {
    size: f32,
    speed: f32,
    reduce: bool,
    color: Hsla,
    /// Seconds since the loop began.
    t: f64,
}

/// Progress through an endless loop that starts after `delay`.
fn cycle(t: f64, duration: f32, delay: f32) -> f32 {
    ((t - f64::from(delay)).max(0.) / f64::from(duration)).fract() as f32
}

/// Milliseconds between two numbers of [`LoaderVariant::Percent`].
const PERCENT_TICK: f32 = 40.;

/// How often a timer that fires `every` so many milliseconds has fired after `t` seconds. Forgives
/// rounding just before a tick.
fn ticks(t: f64, every: f64) -> usize {
    (t * 1000. / every + 1e-3) as usize
}

/// A `width` by `height` ellipse with its centre at the origin.
fn ellipse(builder: SvgPathBuilder, x: f32, y: f32, rx: f32, ry: f32) -> SvgPathBuilder {
    builder
        .move_to(x - rx, y)
        .arc_to(rx, ry, false, true, [x + rx, y])
        .arc_to(rx, ry, false, true, [x - rx, y])
        .close()
}

/// Paints a circle where it is, between device pixels too, which a quad would be moved off.
fn circle(center: Point<Pixels>, diameter: f32, color: Hsla, window: &mut Window) {
    let radius = diameter / 2.;
    if radius > 0. && color.a > 0. {
        ellipse(SvgPath::builder(), 0., 0., radius, radius)
            .build()
            .fill(Placement::at(center, 1.), color, window);
    }
}

fn offset(bounds: Bounds<Pixels>, x: f32, y: f32) -> Point<Pixels> {
    bounds.origin + point(px(x), px(y))
}

impl Part {
    fn wave<const N: usize>(&self, frames: [[f32; N]; 3], delay: f32) -> [f32; N] {
        let progress = cycle(self.t, self.speed, delay);
        motion::keyframes(&frames, &[], Ease::IN_OUT, progress)
    }

    /// The color as its opacity goes to `middle` and back. The browser runs these, and eases the
    /// loop as a whole.
    fn fade(&self, ends: f32, middle: f32, duration: f32, delay: f32) -> Hsla {
        let progress = Ease::IN_OUT.at(cycle(self.t, duration, delay));
        let opacity = motion::keyframes(&[ends, middle, ends], &[], Ease::LINEAR, progress);
        alpha(self.color, opacity)
    }

    /// The pulse of a part's opacity.
    fn pulse(&self, low: f32, delay: f32) -> Hsla {
        self.fade(low, 1., self.speed, delay)
    }

    /// The color of a loader that pulses as a whole with reduced motion.
    fn calm(&self) -> Hsla {
        if self.reduce {
            self.fade(1., 0.4, 1.4, 0.)
        } else {
            self.color
        }
    }

    fn turn(&self) -> f32 {
        if self.reduce {
            0.
        } else {
            360. * cycle(self.t, self.speed, 0.)
        }
    }

    fn square(
        &self,
        paint: impl FnOnce(Bounds<Pixels>, &mut Window, &mut App) + 'static,
    ) -> gpui::Canvas<()> {
        drawing(paint).size(px(self.size))
    }

    fn spinner(self) -> impl IntoElement {
        let turn = self.turn();
        let color = self.calm();
        self.square(move |bounds, window, _| {
            let half = self.size / 2.;
            let width = (self.size * 0.09).max(2.);
            let r = (self.size - width) / 2.;
            let at = Placement::at(bounds.center(), 1.).rotated(turn);
            let ring = ellipse(SvgPath::builder(), 0., 0., r, r).build();
            ring.stroke(Stroke::new(width), at, alpha(color, 0.2), window);
            if half > 0. {
                SvgPath::builder()
                    .move_to(0., -r)
                    .arc_to(r, r, false, true, [r, 0.])
                    .build()
                    .stroke(Stroke::round(width), at, color, window);
            }
        })
    }

    fn dots(self) -> impl IntoElement {
        let (dot, gap) = (self.size * 0.24, self.size * 0.14);
        drawing(move |bounds, window, _| {
            for i in 0..3 {
                let delay = i as f32 * self.speed * 0.16;
                let (y, color) = if self.reduce {
                    (0., self.pulse(0.4, delay))
                } else {
                    let up = -self.size * 0.3;
                    let [y] = self.wave([[0.], [up], [0.]], delay);
                    (y, self.pulse(0.5, delay))
                };
                let x = i as f32 * (dot + gap) + dot / 2.;
                circle(offset(bounds, x, dot / 2. + y), dot, color, window);
            }
        })
        .w(px(dot * 3. + gap * 2.))
        .h(px(dot))
    }

    fn bars(self) -> impl IntoElement {
        let (bar, gap) = (self.size * 0.16, self.size * 0.1);
        drawing(move |bounds, window, _| {
            for i in 0..4 {
                let delay = i as f32 * self.speed * 0.12;
                let (stretch, color) = if self.reduce {
                    (1., self.pulse(0.4, delay))
                } else {
                    (self.wave([[0.3], [1.], [0.3]], delay)[0], self.color)
                };
                // Browsers put the sides of a box on device pixels, which keeps thin bars sharp.
                let scale = window.scale_factor();
                let snap = |x: f32| (x * scale).round() / scale;
                let left = i as f32 * (bar + gap);
                let (left, bar) = (snap(left), snap(left + bar) - snap(left));
                let at = Placement::at(offset(bounds, left, self.size), 1.);
                // The caps are squashed with the bar.
                let (rx, ry) = (bar / 2., bar / 2. * stretch);
                let top = -self.size * stretch;
                SvgPath::builder()
                    .move_to(0., top + ry)
                    .arc_to(rx, ry, false, true, [bar, top + ry])
                    .line_to(bar, -ry)
                    .arc_to(rx, ry, false, true, [0., -ry])
                    .close()
                    .build()
                    .fill(at, color, window);
            }
        })
        .w(px(bar * 4. + gap * 3.))
        .h(px(self.size))
    }

    fn dot_matrix(self) -> impl IntoElement {
        let gap = self.size * 0.14;
        let dot = (self.size - gap * 2.) / 3.;
        self.square(move |bounds, window, _| {
            for i in 0..9 {
                let (x, y) = ((i % 3) as f32, (i / 3) as f32);
                // Lights in the order of the distance from the corner.
                let delay = (x + y) / 4. * self.speed;
                let (scale, color) = if self.reduce {
                    (1., self.pulse(0.3, delay))
                } else {
                    let [scale] = self.wave([[0.7], [1.], [0.7]], delay);
                    (scale, self.pulse(0.2, delay))
                };
                let at = offset(
                    bounds,
                    x * (dot + gap) + dot / 2.,
                    y * (dot + gap) + dot / 2.,
                );
                circle(at, dot * scale, color, window);
            }
        })
    }

    fn dither(self) -> impl IntoElement {
        /// The order of an ordered dither's thresholds.
        const BAYER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
        let gap = (self.size * 0.05).max(1.);
        let cell = ((self.size - gap * 3.) / 4.).max(0.);
        self.square(move |bounds, window, _| {
            for (i, order) in BAYER.into_iter().enumerate() {
                let delay = f32::from(order) / 16. * self.speed;
                let color = self.pulse(if self.reduce { 0.3 } else { 0.1 }, delay);
                let (x, y) = ((i % 4) as f32, (i / 4) as f32);
                let at = offset(bounds, x * (cell + gap), y * (cell + gap));
                let cell = Bounds::new(at, size(px(cell), px(cell)));
                window.paint_quad(gpui::fill(cell, color));
            }
        })
    }

    fn morph(self) -> impl IntoElement {
        // Every shape comes twice, to hold still before it turns into the next.
        const TURN: [f32; 11] = [0., 0., 72., 72., 144., 144., 216., 216., 288., 288., 360.];
        const SCALE: [f32; 11] = [1., 1., 0.88, 0.88, 1., 1., 0.88, 0.88, 1., 1., 1.];
        let color = self.calm();
        let progress = if self.reduce {
            0.
        } else {
            cycle(self.t, self.speed * 5., 0.)
        };
        self.square(move |bounds, window, _| {
            let at = |frames: &[f32]| motion::keyframes(frames, &[], Ease::IN_OUT, progress);
            let shapes: [_; 11] = std::array::from_fn(|i| Outline(i / 2 % 5));
            let mut path = SvgPath::builder();
            for i in 0..MORPH_POINTS {
                let [x, y] = motion::keyframes(
                    &shapes.map(|shape| shape.point(i)),
                    &[],
                    Ease::IN_OUT,
                    progress,
                );
                path = if i == 0 {
                    path.move_to(x, y)
                } else {
                    path.line_to(x, y)
                };
            }
            let place = Placement::at(bounds.center(), self.size / 100. * at(&SCALE));
            path.close()
                .build()
                .fill(place.rotated(at(&TURN)), color, window);
        })
    }

    fn comet(self) -> impl IntoElement {
        let turn = self.turn();
        let color = self.calm();
        self.square(move |bounds, window, _| {
            let head = self.size * 0.2;
            let r = (self.size - head) / 2.;
            for i in 0..6 {
                let i = i as f32;
                let (sin, cos) = (turn - i * 15.).to_radians().sin_cos();
                let at = bounds.center() + point(px(sin * r), px(-cos * r));
                let color = alpha(color, 1. - i * 0.16);
                circle(at, head * (1. - i * 0.13), color, window);
            }
        })
    }

    fn metaballs(self) -> impl IntoElement {
        let unit = self.size / 100.;
        let duration = self.speed * 1.6;
        let (x, color) = if self.reduce {
            (40., self.fade(0.4, 1., duration, 0.))
        } else {
            let progress = cycle(self.t, duration, 0.);
            let x = motion::keyframes(&[30., 70., 30.], &[], Ease::IN_OUT, progress);
            (x, self.color)
        };
        let drops = self.square(move |bounds, window, _| {
            for x in [x, 100. - x] {
                circle(
                    offset(bounds, x * unit, self.size / 2.),
                    30. * unit,
                    color,
                    window,
                );
            }
        });
        // Blurring runs the drops together, and the steep alpha gives them an edge again.
        effect(drops).blur(5. * unit).filter(Filter::ColorMatrix([
            [1., 0., 0., 0., 0.],
            [0., 1., 0., 0., 0.],
            [0., 0., 1., 0., 0.],
            [0., 0., 0., 20., -8.],
        ]))
    }

    fn newton(self) -> impl IntoElement {
        let d = self.size * 0.2;
        let out = d * 1.1;
        // Only the end balls move, so the impact seems to jump the still ones.
        let progress = cycle(self.t, self.speed * 1.5, 0.);
        let slide = |frames: [f32; 4], times: [f32; 4]| {
            if self.reduce {
                0.
            } else {
                motion::keyframes(&frames, &times, Ease::IN_OUT, progress)
            }
        };
        let first = slide([0., -out, 0., 0.], [0., 0.28, 0.5, 1.]);
        let last = slide([0., 0., out, 0.], [0., 0.5, 0.78, 1.]);
        drawing(move |bounds, window, _| {
            for i in 0..5 {
                let x = match i {
                    0 => first,
                    4 => last,
                    _ => 0.,
                };
                let at = offset(bounds, (i as f32 + 0.5) * d + x, d / 2.);
                circle(at, d, self.color, window);
            }
        })
        .w(px(d * 5.))
        .h(px(d))
    }

    fn helix(self) -> impl IntoElement {
        const ROWS: usize = 7;
        self.square(move |bounds, window, _| {
            let dot = self.size * 0.14;
            let swing = self.size * 0.32;
            for row in 0..ROWS {
                let y = row as f32 / (ROWS - 1) as f32 * (self.size - dot) + dot / 2.;
                let delay = row as f32 / ROWS as f32 * self.speed;
                let (near, far) = ([1., 1.], [-1., 0.5]);
                for (frames, ends, middle) in
                    [([near, far, near], 1., 0.45), ([far, near, far], 0.45, 1.)]
                {
                    let ([side, scale], color) = if self.reduce {
                        ([0., 1.], self.pulse(0.4, delay))
                    } else {
                        let color = self.fade(ends, middle, self.speed, delay);
                        (self.wave(frames, delay), color)
                    };
                    let at = offset(bounds, self.size / 2. + side * swing, y);
                    circle(at, dot * scale, color, window);
                }
            }
        })
    }

    fn ascii(self, glyphs: &'static [&'static str], tick: usize) -> impl IntoElement {
        div()
            .mono()
            .type_px(self.size, self.size)
            .child(text(glyphs[tick % glyphs.len()]).tabular().nowrap())
    }

    fn scramble(
        self,
        word: SharedString,
        tick: usize,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let letters = word.chars().count();
        let due = if self.reduce { 0 } else { tick };
        let state = window.use_keyed_state("scramble", cx, |_, _| (0, word.clone()));
        let (shown, mut now) = state.read(cx).clone();
        if due == 0 {
            now = word;
        } else if shown != due {
            now = scrambled(&word, (due - 1) % (letters + 4), || crate::env::random(cx)).into();
        }
        state.update(cx, |state, _| *state = (due, now.clone()));
        div()
            .mono()
            .medium()
            .type_ratio(self.size * 0.42)
            .child(text(now).tracking(0.2).tabular().nowrap())
    }

    fn percent(self, tick: usize) -> impl IntoElement {
        let percent = percent_at(tick, self.speed * if self.reduce { 2. } else { 1. });
        let label = self.size * 0.42;
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(self.size * 0.14))
            .w(px(self.size * 1.4))
            .child(
                div()
                    .mono()
                    .medium()
                    .type_px(label, label)
                    .child(text(format!("{percent}%")).tabular().nowrap()),
            )
            .child(
                div()
                    .w_full()
                    .h(px((self.size * 0.1).max(3.)))
                    .rounded_full()
                    .bg(alpha(self.color, 0.15))
                    .child(
                        div()
                            .h_full()
                            .w(gpui::relative(percent as f32 / 100.))
                            .rounded_full()
                            .bg(self.color),
                    ),
            )
    }
}

/// Counts to 100 in `duration` seconds and starts over at the next tick of 40ms.
fn percent_at(tick: usize, duration: f32) -> u32 {
    let at = |tick: usize| (tick as f32 * 0.04 / duration * 100. + 0.5).floor() as u32;
    let mut length = (0.995 * duration / 0.04).floor().max(1.) as usize;
    while at(length) < 100 {
        length += 1;
    }
    match tick {
        0 => 0,
        tick => at((tick - 1) % length + 1).min(100),
    }
}

/// `word` with all but its first `revealed` letters replaced.
fn scrambled(word: &str, revealed: usize, mut random: impl FnMut() -> f32) -> String {
    const GLYPHS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789<>/*#@";
    word.chars()
        .enumerate()
        .map(|(i, letter)| {
            if i < revealed {
                letter
            } else {
                let at = (random() * GLYPHS.len() as f32) as usize;
                char::from(GLYPHS[at.min(GLYPHS.len() - 1)])
            }
        })
        .collect()
}

const MORPH_POINTS: usize = 24;

/// One of the shapes of [`LoaderVariant::Morph`], all made of the same number of points.
#[derive(Clone, Copy)]
struct Outline(usize);

impl Outline {
    /// The `i`th point, from the centre of a box 100 wide.
    fn point(self, i: usize) -> [f32; 2] {
        let angle = i as f32 / MORPH_POINTS as f32 * TAU - PI / 2.;
        let polygon = |sides: f32, phase: f32| {
            let segment = TAU / sides;
            let local = (angle - phase).rem_euclid(segment) - segment / 2.;
            (PI / sides).cos() / local.cos()
        };
        let radius = match self.0 {
            1 => polygon(4., PI / 4.),
            2 => polygon(3., 0.),
            3 => polygon(6., 0.),
            4 => polygon(4., 0.),
            _ => 1.,
        };
        let (sin, cos) = angle.sin_cos();
        [cos, sin].map(|v| v * 46. * radius.min(1.05))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Render, TestAppContext, VisualTestContext};
    use std::{cell::Cell, rc::Rc, time::Duration};

    #[test]
    fn percent_reaches_100_and_starts_over() {
        let shown: Vec<_> = [0, 1, 24, 25, 26].map(|tick| percent_at(tick, 1.)).into();
        assert_eq!(shown, [0, 4, 96, 100, 4]);
        assert_eq!(percent_at(1, 0.05), 80);
        assert_eq!(percent_at(2, 0.05), 100);
    }

    #[test]
    fn scramble_keeps_what_is_revealed() {
        assert_eq!(scrambled("LOAD", 2, || 0.), "LOAA");
        assert_eq!(scrambled("LOAD", 9, || 0.), "LOAD");
        assert_eq!(scrambled("é", 0, || 0.999_999_9), "@");
        assert_eq!(scrambled("", 0, || 0.), "");
    }

    #[test]
    fn loops_wait_for_their_delay_once() {
        assert_eq!(cycle(0.1, 1., 0.2), 0.);
        assert!((cycle(2.7, 1., 0.2) - 0.5).abs() < 1e-5);
    }

    #[test]
    fn timers_fire_on_time() {
        for tick in 0..200 {
            assert_eq!(ticks(tick as f64 * 0.04, 40.), tick);
        }
        assert_eq!(ticks(0.079, 40.), 1);
    }

    struct Page(Rc<dyn Fn() -> AnyElement>);

    impl Render for Page {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let page = div().size_full().child((self.0)());
            crate::interaction::browser_focus(page, window, cx)
        }
    }

    fn stage(
        cx: &mut TestAppContext,
        draw: impl Fn() -> AnyElement + 'static,
    ) -> &mut VisualTestContext {
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(move |_, _| Page(Rc::new(draw)));
        cx.simulate_resize(size(px(400.), px(400.)));
        cx.update(|window, _| window.activate_window());
        frames(cx, 2);
        cx
    }

    /// Lets frames of 16ms pass, and says how many asked for another one.
    fn frames(cx: &mut VisualTestContext, count: usize) -> usize {
        (0..count)
            .filter(|_| {
                cx.executor().advance_clock(Duration::from_millis(16));
                let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
                cx.run_until_parked();
                asked > 0
            })
            .count()
    }

    /// Draws a loader at this height and counts how often.
    fn loader(
        cx: &mut TestAppContext,
        variant: LoaderVariant,
        top: f32,
    ) -> (&mut VisualTestContext, Rc<Cell<usize>>) {
        let drawn = Rc::new(Cell::new(0));
        let count = drawn.clone();
        let cx = stage(cx, move || {
            count.set(count.get() + 1);
            let loader = Loader::new("loader").variant(variant);
            div().pt(px(top)).child(loader).into_any_element()
        });
        // The window was larger at first.
        frames(cx, 10);
        drawn.set(0);
        (cx, drawn)
    }

    #[gpui::test]
    fn it_moves_in_every_frame_while_in_sight(cx: &mut TestAppContext) {
        let (cx, drawn) = loader(cx, LoaderVariant::Spinner, 0.);
        assert_eq!(frames(cx, 10), 10);
        assert_eq!(drawn.get(), 10);
    }

    #[gpui::test]
    fn out_of_sight_it_rests(cx: &mut TestAppContext) {
        for variant in [LoaderVariant::Spinner, LoaderVariant::Percent] {
            let (cx, drawn) = loader(cx, variant, 900.);
            assert_eq!((frames(cx, 30), drawn.get()), (0, 0), "{variant:?}");
        }
    }

    #[gpui::test]
    fn text_is_only_drawn_when_it_changes(cx: &mut TestAppContext) {
        let (cx, drawn) = loader(cx, LoaderVariant::AsciiLine, 0.);
        // A second, in which four glyphs show.
        assert_eq!(frames(cx, 63), 0);
        assert_eq!(drawn.get(), 4);
    }

    #[gpui::test]
    fn an_empty_word_is_nothing(cx: &mut TestAppContext) {
        let cx = stage(cx, || {
            let loader = Loader::new("loader").variant(LoaderVariant::Scramble);
            loader
                .word("")
                .size(0.)
                .duration(Duration::ZERO)
                .into_any_element()
        });
        frames(cx, 10);
    }

    #[gpui::test]
    fn a_screen_reader_hears_the_loader(cx: &mut TestAppContext) {
        let tree = crate::aria::testing::read(cx, || Loader::new("loader").aria_label("Saving"));
        assert_eq!(tree, "Label =\"Saving\" polite\n");
    }
}

//! QR Code.

mod canvas;
mod encode;

use crate::{prelude::*, vector::drawing};
use canvas::Canvas;
use gpui::Role;
use std::rc::Rc;

/// How a code builds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum QrCodeVariant {
    /// Every piece flies in on a curved path.
    #[default]
    Swarm,
    /// Pieces pop in place behind a spreading ring.
    Ripple,
    /// Pieces drop into place behind a bar sweeping down.
    Scan,
    /// Pieces condense out of rising smoke, from the bottom row up.
    Smoke,
}

type OnSettled = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// A QR code of rounded dots that builds itself piece by piece. Hiding it plays the build
/// backwards, from wherever it is.
///
/// Cameras need a light `paper` and a dark `ink`, so the colors don't follow the theme.
///
/// The default size is right for up to 331 bytes. A longer text needs a larger square, or cameras
/// can't read the code, and one of more than 2,331 bytes has no code, which leaves the paper empty.
/// For text that isn't your own, ask [`smallest_size`](Self::smallest_size) first.
///
/// ```
/// # use beui::{prelude::*, qr_code::{AnimatedQrCode, QrCodeVariant}};
/// AnimatedQrCode::new("site", "https://beui.dev")
///     .variant(QrCodeVariant::Scan);
/// ```
#[derive(IntoElement)]
pub struct AnimatedQrCode {
    id: ElementId,
    value: SharedString,
    shown: bool,
    variant: QrCodeVariant,
    size: f32,
    origin: Option<(f32, f32)>,
    ink: Hsla,
    paper: Hsla,
    aria_label: Option<SharedString>,
    on_settled: Option<OnSettled>,
    style: StyleRefinement,
}

impl AnimatedQrCode {
    /// `value` is the text or address the code holds.
    pub fn new(id: impl Into<ElementId>, value: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            value: value.into(),
            shown: true,
            variant: QrCodeVariant::default(),
            size: 296.,
            origin: None,
            ink: rgb(0x0a0a0a).into(),
            paper: rgb(0xffffff).into(),
            aria_label: None,
            on_settled: None,
            style: StyleRefinement::default(),
        }
    }

    /// The least [`size`](Self::size) at which readers make out the code of `value`, or `None` if
    /// no QR code can hold that much.
    ///
    /// ```
    /// # use beui::qr_code::AnimatedQrCode;
    /// let room = |value: &str| AnimatedQrCode::smallest_size(value);
    /// assert_eq!(room("https://beui.dev"), Some(116.));
    /// assert_eq!(room(&"x".repeat(331)), Some(292.));
    /// assert_eq!(room(&"x".repeat(2331)), Some(724.));
    /// assert_eq!(room(&"x".repeat(2332)), None);
    /// ```
    pub fn smallest_size(value: &str) -> Option<f32> {
        let code = encode::encode(value)?;
        Some((code.size + QUIET * 2) as f32 * READABLE_CELL)
    }

    /// Whether the code is drawn, as by default. Turning it on builds the code and turning it off
    /// takes it down. One that starts on is there at once.
    pub fn shown(mut self, shown: bool) -> Self {
        self.shown = shown;
        self
    }

    /// How the code builds and comes apart, [`QrCodeVariant::Swarm`] by default. With reduced
    /// motion it fades instead.
    pub fn variant(mut self, variant: QrCodeVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Side of the square in pixels, with the empty margin a code needs. 296 by default. A
    /// narrower parent shrinks it.
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = f32::from(size.into());
        self
    }

    /// Where swarm pieces fly from and where the ripple starts, as fractions of the square. The
    /// middle of the bottom edge for a swarm and the centre for a ripple by default.
    pub fn origin(mut self, x: f32, y: f32) -> Self {
        self.origin = Some((x, y));
        self
    }

    /// Color of the dots.
    pub fn ink(mut self, ink: impl Into<Hsla>) -> Self {
        self.ink = ink.into();
        self
    }

    /// Color behind the dots. Keep it light so that cameras can read the code.
    pub fn paper(mut self, paper: impl Into<Hsla>) -> Self {
        self.paper = paper.into();
        self
    }

    /// What assistive technology reads in place of "QR code for" and the value.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Called when a build or its reverse finishes, with whether the code is now there.
    pub fn on_settled(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_settled = Some(Rc::new(handler));
        self
    }
}

impl Styled for AnimatedQrCode {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Empty modules around the code on every side.
const QUIET: usize = 2;
/// Side of a module in pixels from which on both ZBar and Apple's Vision read codes of a few hundred
/// bytes, and ZBar all of them. The gaps between the dots are too wide in smaller ones.
const READABLE_CELL: f32 = 4.;
/// Milliseconds between the first and the last piece starting.
const SPREAD: f32 = 600.;
/// Milliseconds one piece takes.
const PIECE_IN: f32 = 500.;
const TOTAL: f32 = SPREAD + PIECE_IN;
/// Taking the code down runs this much faster than building it.
const EXIT_RATE: f32 = 1.6;
/// Time constant of the clock turning around after a press on the way, in milliseconds.
const TURN: f32 = 90.;
/// How long the plain fade takes that replaces all of it with reduced motion.
const REDUCED: f32 = 200.;
/// Random part of a piece's start in milliseconds, so that the order isn't mechanical.
const JITTER: f32 = 70.;

/// A fixed random number for `n`, from 0 to 1.
fn hash(n: i32) -> f32 {
    let mut t = (n as u32 ^ 0x9e37_79b9).wrapping_mul(0x85eb_ca6b);
    t ^= t >> 13;
    t = t.wrapping_mul(0xc2b2_ae35);
    (f64::from(t ^ (t >> 16)) / 4_294_967_296.) as f32
}

/// A dot, or a whole finder eye.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Piece {
    eye: bool,
    x: f32,
    y: f32,
    side: f32,
    /// How far its centre is from the origin, from 0 to 1.
    distance: f32,
    random: f32,
}

/// Where everything is once the code is there, in pixels of the full-size square.
#[derive(Debug, PartialEq)]
struct Layout {
    size: f32,
    cell: f32,
    dot: f32,
    radius: f32,
    pieces: Vec<Piece>,
    origin: [f32; 2],
    /// The largest distance from the origin, so that the ring meets each piece as it starts.
    reach: f32,
}

impl Layout {
    fn new(value: &str, size: f32, origin: (f32, f32)) -> Self {
        let code = encode::encode(if value.is_empty() { " " } else { value });
        let n = code.as_ref().map_or(21, |code| code.size);
        let cell = (size / (n + QUIET * 2) as f32).floor().max(2.);
        let gap = (cell * 0.12).round().max(1.);
        let dot = cell - gap;
        let start = ((size - n as f32 * cell) / 2.).round();
        let [ox, oy] = [origin.0 * size, origin.1 * size];
        let piece = |eye, x: usize, y: usize, side: f32, seed| {
            let [x, y] = [x, y].map(|at| start + at as f32 * cell);
            Piece {
                eye,
                x,
                y,
                side,
                distance: (x + side / 2. - ox).hypot(y + side / 2. - oy),
                random: hash(seed),
            }
        };
        let mut pieces = Vec::new();
        if let Some(code) = code {
            let (eye, far) = (cell * 7. - gap, n - 7);
            pieces.push(piece(true, 0, 0, eye, -1));
            pieces.push(piece(true, far, 0, eye, -2));
            pieces.push(piece(true, 0, far, eye, -3));
            for (x, y) in (0..n).flat_map(|y| (0..n).map(move |x| (x, y))) {
                let in_eye = (y < 7 && (x < 7 || x >= far)) || (y >= far && x < 7);
                if code.dark(x, y) && !in_eye {
                    pieces.push(piece(false, x, y, dot, (y * n + x) as i32));
                }
            }
        }
        let reach = pieces.iter().map(|p| p.distance).fold(1., f32::max);
        for piece in &mut pieces {
            piece.distance /= reach;
        }
        Self {
            size,
            cell,
            dot,
            radius: dot * 0.32,
            pieces,
            origin: [ox, oy],
            reach,
        }
    }

    /// How far down the square a piece's centre is, from 0 to 1.
    fn down(&self, piece: &Piece) -> f32 {
        ((piece.y + piece.side / 2.) / self.size).clamp(0., 1.)
    }

    /// How far a piece has come at `clock`: 0 before it starts, 1 once it has landed.
    fn progress(&self, piece: &Piece, variant: QrCodeVariant, clock: f32) -> f32 {
        let jittered = |order: f32| order * (SPREAD - JITTER) + piece.random * JITTER;
        let start = match variant {
            QrCodeVariant::Swarm => jittered(piece.distance),
            QrCodeVariant::Ripple => piece.distance * SPREAD,
            QrCodeVariant::Scan => self.down(piece) * SPREAD,
            QrCodeVariant::Smoke => jittered(1. - self.down(piece)),
        };
        ((clock - start) / PIECE_IN).clamp(0., 1.)
    }
}

/// How far into the build it is, which can turn around at any time.
#[derive(Clone, Copy, Debug)]
struct Clock {
    /// Milliseconds, from 0 to [`TOTAL`].
    at: f32,
    /// How fast it runs and which way. Eased towards its goal, so that every piece slows, stops
    /// and turns back.
    rate: f32,
    shown: bool,
    /// When it last moved, in seconds of the app's clock.
    last: f64,
}

impl Clock {
    fn new(shown: bool, now: f64) -> Self {
        Self {
            at: if shown { TOTAL } else { 0. },
            rate: 0.,
            shown,
            last: now,
        }
    }

    /// Where it is going, and how fast it wants to go there.
    fn goal(&self) -> (f32, f32) {
        if self.shown {
            (TOTAL, 1.)
        } else {
            (0., -EXIT_RATE)
        }
    }

    fn running(&self) -> bool {
        self.at != self.goal().0
    }

    /// Moves it to `now`. Returns whether it arrived.
    fn advance(&mut self, now: f64, reduce: bool) -> bool {
        if !self.running() {
            return false;
        }
        // The limit keeps a long stall from skipping to the end.
        let passed = ((now - self.last) * 1000.).clamp(0., 250.) as f32;
        self.last = now;
        self.rate += (self.goal().1 - self.rate) * (1. - (-passed / TURN).exp());
        let speed = if reduce { TOTAL / REDUCED } else { 1. };
        self.at = (self.at + passed * self.rate * speed).clamp(0., TOTAL);
        !self.running()
    }

    /// Sends it to the other end.
    fn turn(&mut self, shown: bool, now: f64) {
        if self.shown == shown {
            return;
        }
        self.shown = shown;
        self.last = now;
        // From rest it runs at full speed, since each piece already eases out of rest.
        if self.at == 0. || self.at == TOTAL {
            self.rate = self.goal().1;
        }
    }
}

impl RenderOnce for AnimatedQrCode {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let now = motion::now(cx);
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let clock = window.use_keyed_state("clock", cx, |_, _| Clock::new(self.shown, now));
            let (clock, arrived) = clock.update(cx, |clock, _| {
                let arrived = clock.advance(now, reduce).then_some(clock.shown);
                clock.turn(self.shown, now);
                (*clock, arrived)
            });
            if clock.running() {
                window.request_animation_frame();
            }
            if let Some((shown, on_settled)) = arrived.zip(self.on_settled) {
                window.defer(cx, move |window, cx| on_settled(shown, window, cx));
            }

            let origin = self.origin.unwrap_or(match self.variant {
                QrCodeVariant::Ripple => (0.5, 0.5),
                _ => (0.5, 1.),
            });
            let made_of = (self.value.clone(), self.size, origin);
            let layout = window.use_keyed_state("layout", cx, |_, _| None);
            let layout = layout.update(cx, |layout, _| match layout {
                Some((last, layout)) if *last == made_of => Rc::clone(layout),
                _ => {
                    let new = Rc::new(Layout::new(&self.value, self.size, origin));
                    *layout = Some((made_of, new.clone()));
                    new
                }
            });

            let mut root = div()
                .id(id)
                .relative()
                .flex_none()
                .w(px(self.size))
                .max_w_full()
                .aspect_square()
                .rounded_2xl()
                .bg(self.paper);
            if self.shown {
                let label = self
                    .aria_label
                    .unwrap_or_else(|| format!("QR code for {}", self.value).into());
                root = root.role(Role::Image).aria_label(label);
            }
            root.style().refine(&self.style);
            let radius = root.style().corner_radii.top_left;
            let radius = radius.map_or(px(16.), |radius| radius.to_pixels(window.rem_size()));
            let (variant, ink) = (self.variant, self.ink);
            let code = drawing(move |bounds, window, _| {
                let mut canvas = Canvas::new(bounds, &layout, ink);
                if reduce {
                    canvas.rest(clock.at / TOTAL, window);
                } else {
                    canvas.build(clock.at, variant, window);
                }
            });
            let code = effect(code.size_full()).rounded(radius);
            // Pieces fly in from outside, and the scan bar and the smoke reach the corners.
            let clips = clock.at > 0. && clock.at < TOTAL && !reduce;
            root.child(box_shadow(radius, [ring(1., theme.border)]))
                .child(if clips { code.clip() } else { code })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f64 = 0.016;

    /// Runs `clock` until it arrives, and returns how many frames that took.
    fn run(clock: &mut Clock, reduce: bool) -> usize {
        (1..1000)
            .find(|_| clock.advance(clock.last + FRAME, reduce))
            .expect("arrives")
    }

    #[test]
    fn a_build_takes_its_time_and_the_way_back_less() {
        let mut clock = Clock::new(false, 0.);
        assert!(!clock.running());
        clock.turn(true, 0.);
        assert_eq!(run(&mut clock, false), 69);
        clock.turn(false, clock.last);
        assert_eq!(run(&mut clock, false), 43);
        clock.turn(true, clock.last);
        assert_eq!(run(&mut clock, true), 13);
    }

    #[test]
    fn turning_around_slows_down_first() {
        let mut clock = Clock::new(false, 0.);
        clock.turn(true, 0.);
        for _ in 0..30 {
            clock.advance(clock.last + FRAME, false);
        }
        let turned_at = clock.at;
        clock.turn(false, clock.last);
        clock.advance(clock.last + FRAME, false);
        assert!(clock.at > turned_at);
        run(&mut clock, false);
        assert_eq!(clock.at, 0.);
    }

    #[test]
    fn dots_are_on_whole_pixels_inside_the_square() {
        for (value, size) in [("", 296.), ("https://beui.dev", 200.), ("a", 501.)] {
            let layout = Layout::new(value, size, (0.5, 1.));
            assert!(layout.pieces.iter().filter(|piece| piece.eye).count() == 3);
            for piece in &layout.pieces {
                assert_eq!((piece.x.fract(), piece.y.fract()), (0., 0.));
                assert!(piece.x > 0. && piece.x + piece.side < size);
                assert!((0. ..=1.).contains(&piece.distance));
            }
        }
    }

    #[test]
    fn too_much_text_leaves_the_paper_empty() {
        assert!(
            Layout::new(&"a".repeat(3000), 296., (0.5, 1.))
                .pieces
                .is_empty()
        );
    }
}

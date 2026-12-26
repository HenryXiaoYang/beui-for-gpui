//! A split-flap display like an old departure board.

use crate::{Transform, prelude::*};
use gpui::Length;
use std::{rc::Rc, time::Duration};

/// The order of the flaps on every tile, like the drum of a real board.
pub const SPLIT_FLAP_CHARACTERS: &str = " ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789:.,-/!?&'+";

/// Where the text of a [`SplitFlap`] sits when it is shorter than the board.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SplitFlapAlign {
    /// The empty tiles are on the right.
    #[default]
    Left,
    /// Empty tiles are on both sides. If their number is odd, the right has one more.
    Center,
    /// The empty tiles are on the left.
    Right,
}

type OnSettled = Rc<dyn Fn(&mut Window, &mut App)>;

/// A row of tiles whose flaps turn forward through the alphabet until they show the text, one
/// tile after another. The tiles scale with the text size.
///
/// The lower half keeps the old letter until the new flap comes down on it. In beUI it shows the
/// new one for a moment while the upper half falls.
///
/// ```
/// # use beui::{prelude::*, split_flap::SplitFlap};
/// SplitFlap::new("destination", "Lisbon").length(8).initial_value("").type_lg();
/// ```
#[derive(IntoElement)]
pub struct SplitFlap {
    id: ElementId,
    value: SharedString,
    length: Option<usize>,
    align: SplitFlapAlign,
    initial_value: Option<SharedString>,
    characters: SharedString,
    max_flips: usize,
    flip_duration: f32,
    stagger: f32,
    delay: f32,
    sound: bool,
    on_settled: Option<OnSettled>,
    style: StyleRefinement,
    tile_style: StyleRefinement,
}

impl SplitFlap {
    /// `value` is shown in upper case.
    pub fn new(id: impl Into<ElementId>, value: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            value: value.into(),
            length: None,
            align: SplitFlapAlign::default(),
            initial_value: None,
            characters: SPLIT_FLAP_CHARACTERS.into(),
            max_flips: 10,
            flip_duration: 0.08,
            stagger: 0.03,
            delay: 0.,
            sound: false,
            on_settled: None,
            style: StyleRefinement::default(),
            tile_style: StyleRefinement::default(),
        }
    }

    /// Number of tiles. Shorter text is padded and longer text is cut. The length of the text by
    /// default.
    pub fn length(mut self, tiles: usize) -> Self {
        self.length = Some(tiles);
        self
    }

    /// Where a text that is shorter than the [`length`](Self::length) sits, on the left by default.
    pub fn align(mut self, align: SplitFlapAlign) -> Self {
        self.align = align;
        self
    }

    /// What the tiles show at first, before they flip to the value. The value itself by default,
    /// so nothing flips as it appears.
    pub fn initial_value(mut self, value: impl Into<SharedString>) -> Self {
        self.initial_value = Some(value.into());
        self
    }

    /// The order of the flaps. A tile only turns forward through it. [`SPLIT_FLAP_CHARACTERS`] by
    /// default; other characters appear in a single flip.
    pub fn characters(mut self, characters: impl Into<SharedString>) -> Self {
        self.characters = characters.into();
        self
    }

    /// Most flaps a tile turns per change; it skips the rest. 10 by default.
    pub fn max_flips(mut self, flips: usize) -> Self {
        self.max_flips = flips;
        self
    }

    /// How long one flap takes to fall: 80ms by default.
    pub fn flip_duration(mut self, flip_duration: Duration) -> Self {
        self.flip_duration = flip_duration.as_secs_f32();
        self
    }

    /// Time between the starts of neighbouring tiles. 30ms by default.
    pub fn stagger(mut self, stagger: Duration) -> Self {
        self.stagger = stagger.as_secs_f32();
        self
    }

    /// Time before the first tile starts, to cascade several rows.
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay.as_secs_f32();
        self
    }

    /// Plays a soft click as flaps land.
    pub fn sound(mut self, sound: bool) -> Self {
        self.sound = sound;
        self
    }

    /// Called each time every tile has settled on a new value.
    pub fn on_settled(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_settled = Some(Rc::new(handler));
        self
    }

    /// Changes every tile's size, background, text color or corners.
    pub fn tile_style(mut self, style: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        self.tile_style = style(self.tile_style);
        self
    }
}

impl Styled for SplitFlap {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Shortest gap between two clicks, so a whole row landing at once reads as a rattle instead of
/// one loud burst.
const SOUND_GAP: f64 = 0.028;
/// The bottom half picks up the falling flap mid-swing, so it starts fast and keeps accelerating
/// until it hits the stop.
const SWING: Ease = Ease(0.3, 0.3, 0.8, 0.6);
/// Flaps before the last one turn in this share of the time, like a drum that is spinning.
const SPIN_PACE: f64 = 0.7;
/// The last flap's landing, bounce included, takes this many falls.
const LAND_STRETCH: f64 = 1.9;
/// How far the last flap kicks back up off the stop, in degrees.
const BOUNCE: f32 = 14.;
/// Each flap's speed varies by up to this share, so a row never turns in lockstep.
const JITTER: f64 = 0.14;

fn jitter(tile: usize, step: usize) -> f64 {
    let noise = (tile as f64 * 12.9898 + step as f64 * 78.233).sin() * 43758.5453;
    1. + ((noise - noise.floor()) * 2. - 1.) * JITTER
}

fn layout(text: &str, length: usize, align: SplitFlapAlign) -> Vec<char> {
    let letters: Vec<char> = text.to_uppercase().chars().take(length).collect();
    let space = length - letters.len();
    let before = match align {
        SplitFlapAlign::Left => 0,
        SplitFlapAlign::Center => space / 2,
        SplitFlapAlign::Right => space,
    };
    let mut tiles = vec![' '; before];
    tiles.extend(letters);
    tiles.resize(length, ' ');
    tiles
}

/// The next flap on the way, skipping ahead so that at most `max_flips` are left.
fn next_character(from: char, to: char, drum: &[char], max_flips: usize) -> char {
    let size = drum.len();
    let find = |letter: char| drum.iter().position(|c| *c == letter);
    let Some(target) = find(to) else { return to };
    let current = find(from);
    let distance = current.map_or(size, |current| (target + size - current) % size);
    if distance > max_flips {
        drum[(target + size + 1 - max_flips) % size]
    } else {
        // An unknown letter counts as the one before the first.
        drum[current.map_or(0, |current| current + 1) % size]
    }
}

/// `characters` without repeats, on which a tile would go round for ever.
fn letters(characters: &str) -> Vec<char> {
    let mut letters = Vec::new();
    for letter in characters.chars() {
        if !letters.contains(&letter) {
            letters.push(letter);
        }
    }
    letters
}

/// How tiles turn, the same for all of a board.
struct Drum {
    letters: Vec<char>,
    max_flips: usize,
    flip_duration: f64,
    still: bool,
}

/// One tile between two frames.
struct Tile {
    index: usize,
    shown: char,
    goal: char,
    flip: Option<Flip>,
}

struct Flip {
    stage: Stage,
    /// When the stage began, and how long it lasts. Timers count whole milliseconds.
    since: f64,
    duration: f64,
    falling: Turn,
    landing: Turn,
    step: usize,
    to: char,
    last: bool,
}

/// One movement. A browser times it from the frame that first shows it, so the falling flap can
/// still be on its way when the next stage begins.
#[derive(Clone, Copy, Default)]
struct Turn {
    since: f64,
    duration: f64,
}

impl Turn {
    fn at(self, now: f64) -> f32 {
        ((now - self.since) / self.duration.max(1e-6)).clamp(0., 1.) as f32
    }
}

/// How long a timer set for `seconds` runs.
fn timer(seconds: f64) -> f64 {
    (seconds * 1000. + 1e-3).floor().max(0.) / 1000.
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    Waiting,
    /// The old top half falls.
    Falling,
    /// The new bottom half swings down.
    Landing,
}

/// What to draw of a tile.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pose {
    top: char,
    bottom: char,
    top_shade: f32,
    bottom_shade: f32,
    falling: Option<Flap>,
    landing: Option<Flap>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Flap {
    letter: char,
    top: bool,
    degrees: f32,
    shade: f32,
}

impl Tile {
    fn new(index: usize, shown: char) -> Self {
        Self {
            index,
            shown,
            goal: shown,
            flip: None,
        }
    }

    /// Moves on to `now` and says how many flaps landed on the way. A new goal never stops a
    /// flip: it steers the flips that come after it. `frame` is when the coming frame shows.
    fn advance(&mut self, goal: char, delay: f64, drum: &Drum, now: f64, frame: f64) -> usize {
        self.goal = goal;
        if drum.still {
            self.flip = None;
            let landed = usize::from(self.shown != goal);
            self.shown = goal;
            return landed;
        }
        let mut landed = 0;
        if self.flip.is_none() && self.shown != goal {
            self.flip = Some(Flip {
                stage: Stage::Waiting,
                since: now,
                duration: timer(delay),
                falling: Turn::default(),
                landing: Turn::default(),
                step: 0,
                to: self.shown,
                last: false,
            });
        }
        while let Some(flip) = &mut self.flip {
            let end = flip.since + flip.duration;
            // Half a millisecond early still counts, as sums of seconds are never exact.
            if now + 5e-4 < end {
                break;
            }
            match flip.stage {
                Stage::Falling => {
                    let pace = drum.flip_duration * jitter(self.index, flip.step);
                    flip.stage = Stage::Landing;
                    flip.landing = Turn {
                        since: frame,
                        duration: pace * if flip.last { LAND_STRETCH } else { SPIN_PACE },
                    };
                    (flip.since, flip.duration) = (end, timer(flip.landing.duration));
                }
                Stage::Waiting | Stage::Landing => {
                    let mut step = 0;
                    if flip.stage == Stage::Landing {
                        self.shown = flip.to;
                        step = flip.step + 1;
                        landed += 1;
                    }
                    if self.shown == self.goal {
                        self.flip = None;
                        break;
                    }
                    let to =
                        next_character(self.shown, self.goal, &drum.letters, drum.max_flips.max(1));
                    let last = to == self.goal;
                    let pace = drum.flip_duration * jitter(self.index, step);
                    let falling = Turn {
                        since: frame,
                        duration: pace * if last { 1. } else { SPIN_PACE },
                    };
                    *flip = Flip {
                        stage: Stage::Falling,
                        since: end,
                        duration: timer(falling.duration),
                        falling,
                        landing: Turn::default(),
                        step,
                        to,
                        last,
                    };
                }
            }
        }
        landed
    }

    fn pose(&self, now: f64) -> Pose {
        let rest = Pose {
            top: self.shown,
            bottom: self.shown,
            top_shade: 0.,
            bottom_shade: 0.,
            falling: None,
            landing: None,
        };
        let flip = match &self.flip {
            Some(flip) if flip.stage != Stage::Waiting => flip,
            _ => return rest,
        };
        let fall = flip.falling.at(now);
        let t = Ease::IN.at(fall);
        Pose {
            top: flip.to,
            top_shade: 0.3 * (1. - t),
            bottom_shade: 0.25 * t,
            falling: (fall < 1.).then_some(Flap {
                letter: self.shown,
                top: true,
                degrees: -90. * t,
                shade: 0.4 * t,
            }),
            landing: (flip.stage == Stage::Landing).then(|| {
                let (degrees, shade) = landing(flip.landing.at(now), flip.last);
                Flap {
                    letter: flip.to,
                    top: false,
                    degrees,
                    shade,
                }
            }),
            ..rest
        }
    }
}

/// The angle and shade of a landing flap. The last one of a run bounces off the stop once.
fn landing(t: f32, last: bool) -> (f32, f32) {
    if !last {
        let left = 1. - SWING.at(t);
        return (90. * left, 0.4 * left);
    }
    if t < 0.55 {
        let left = 1. - SWING.at(t / 0.55);
        (90. * left, 0.4 * left)
    } else if t < 0.75 {
        let t = (t - 0.55) / 0.2;
        (BOUNCE * Ease::OUT.at(t), 0.08 * t)
    } else {
        let t = (t - 0.75) / 0.25;
        (BOUNCE * (1. - Ease::IN.at(t)), 0.08 * (1. - t))
    }
}

struct Board {
    tiles: Vec<Tile>,
    text: Vec<char>,
    /// Tiles are on their way to a text that has not been reported yet.
    pending: bool,
    clicked: f64,
}

impl RenderOnce for SplitFlap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let now = motion::now(cx);
        let frame = crate::env::frame_time(now, cx);
        let length = self
            .length
            .unwrap_or_else(|| self.value.to_uppercase().chars().count());
        let text = layout(&self.value, length, self.align);
        let initial = self.initial_value.as_ref().unwrap_or(&self.value);
        let initial = layout(initial, length, self.align);
        let drum = Drum {
            letters: letters(&self.characters),
            max_flips: self.max_flips,
            flip_duration: f64::from(self.flip_duration.max(0.)),
            still: motion::reduced_motion(cx),
        };
        let id = self.id.clone();
        let board = window.with_id(id.clone(), |window| {
            window.use_keyed_state("board", cx, |_, _| Board {
                tiles: Vec::new(),
                text: initial.clone(),
                pending: false,
                clicked: f64::MIN,
            })
        });
        let (poses, moving, click, settled) = board.update(cx, |board, _| {
            if board.text != text {
                board.text.clone_from(&text);
                board.pending = true;
            }
            board.tiles.truncate(length);
            for (index, letter) in initial.iter().enumerate().skip(board.tiles.len()) {
                board.tiles.push(Tile::new(index, *letter));
            }
            let mut landed = 0;
            for (tile, goal) in board.tiles.iter_mut().zip(&text) {
                let delay = self.delay + tile.index as f32 * self.stagger;
                landed += tile.advance(*goal, delay.into(), &drum, now, frame);
            }
            let click = landed > 0 && now - board.clicked >= SOUND_GAP;
            if click {
                board.clicked = now;
            }
            let moving = board.tiles.iter().any(|tile| tile.flip.is_some());
            let settled = board.pending && !moving;
            if settled {
                board.pending = false;
            }
            let poses: Vec<Pose> = board.tiles.iter().map(|tile| tile.pose(now)).collect();
            (poses, moving, click, settled)
        });
        if moving {
            window.request_animation_frame();
        }
        if click && self.sound {
            crate::sounds::TICK.play_with(0.5, 1., cx);
        }
        if let Some(on_settled) = self.on_settled.filter(|_| settled) {
            // The caller may change what is being drawn.
            window.defer(cx, move |window, cx| on_settled(window, cx));
        }

        let font_size = self.style.text.font_size;
        let font_size = font_size.unwrap_or(window.text_style().font_size);
        let em = f32::from(font_size.to_pixels(window.rem_size()));
        let mut tile = div()
            .absolute()
            .top_0()
            .w(px(em))
            .h(px(1.4 * em))
            .rounded(px(0.14 * em))
            .bg(theme.muted)
            .text_color(theme.foreground);
        tile.style().refine(&self.tile_style);
        let tile_style = tile.style().clone();

        let mut root = div()
            .id(id)
            .flex()
            .flex_none()
            .mono()
            .semibold()
            .type_px(em, em)
            .role(gpui::Role::Label)
            .aria_value(self.value);
        root.style().refine(&self.style);
        // A flex row would round the width of every tile and gap to a device pixel, and the board
        // would drift by their sum.
        let rem = window.rem_size();
        let pixels = |length: Option<Length>, default: f32| match length {
            Some(Length::Definite(length)) => {
                f32::from(length.to_pixels(font_size.to_pixels(rem).into(), rem))
            }
            _ => default * em,
        };
        let gap = root.style().gap.width.take().map(Length::Definite);
        let (width, height) = (
            pixels(tile_style.size.width, 1.),
            pixels(tile_style.size.height, 1.4),
        );
        let pitch = width + pixels(gap, 0.1);
        let total = (pitch * length as f32 - pitch + width).max(0.);
        root.child(
            div()
                .relative()
                .flex_none()
                .w(px(total))
                .h(px(height))
                .children(poses.into_iter().enumerate().map(|(index, pose)| {
                    let mut tile = div();
                    *tile.style() = tile_style.clone();
                    let tile = tile.left(px(pitch * index as f32));
                    draw(tile, &tile_style, pose, em, theme.background)
                })),
        )
    }
}

/// The upper or lower half of a tile showing `letter`, darkened by `shade`.
fn half(style: &StyleRefinement, letter: char, top: bool, shade: f32) -> gpui::Div {
    let corners = &style.corner_radii;
    let radii = |div: gpui::Div| {
        let mut div = div;
        let to = &mut div.style().corner_radii;
        if top {
            (to.top_left, to.top_right) = (corners.top_left, corners.top_right);
        } else {
            (to.bottom_left, to.bottom_right) = (corners.bottom_left, corners.bottom_right);
        }
        div
    };
    let place = |div: gpui::Div| {
        let div = div.absolute().left_0().right_0();
        if top { div.top_0() } else { div.bottom_0() }
    };
    let mut face = radii(place(div()).h(gpui::relative(0.5)).overflow_hidden());
    face.style().background = style.background.clone();
    face.child(
        place(div())
            .h(gpui::relative(2.))
            .flex()
            .items_center()
            .justify_center()
            .when(letter != ' ', |this| {
                this.child(text(letter.to_string()).nowrap())
            }),
    )
    .when(shade > 0., |this| {
        this.child(radii(div().cover()).bg(gpui::black().opacity(shade)))
    })
}

fn draw(
    tile: gpui::Div,
    style: &StyleRefinement,
    pose: Pose,
    em: f32,
    background: Hsla,
) -> gpui::Div {
    let flaps = [pose.falling, pose.landing]
        .into_iter()
        .flatten()
        .map(|flap| {
            // The hinge is the middle of the tile, which is also where the viewer looks at.
            let origin = if flap.top { 1. } else { 0. };
            let turn = Transform::new().perspective(4. * em).rotate_x(flap.degrees);
            let place = div().absolute().left_0().right_0().h(gpui::relative(0.5));
            let place = if flap.top {
                place.top_0()
            } else {
                place.bottom_0()
            };
            let face = half(style, flap.letter, flap.top, flap.shade)
                .relative()
                .size_full();
            place.child(
                effect(div().size_full().child(face))
                    .origin(0.5, origin)
                    .transform(turn)
                    .backface_hidden(),
            )
        });
    tile.child(half(style, pose.top, true, pose.top_shade))
        .child(half(style, pose.bottom, false, pose.bottom_shade))
        .children(flaps)
        // The gap between the two halves of the drum.
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px(0.68 * em))
                .h(px(0.04 * em))
                .bg(alpha(background, 0.7)),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Render, TestAppContext, VisualTestContext};
    use std::{cell::Cell, time::Duration};

    fn drum(max_flips: usize) -> Drum {
        Drum {
            letters: SPLIT_FLAP_CHARACTERS.chars().collect(),
            max_flips,
            flip_duration: 0.08,
            still: false,
        }
    }

    fn run(tile: &mut Tile, goal: char, drum: &Drum, from: f64, to: f64) -> Vec<char> {
        let mut seen = vec![tile.shown];
        let mut now = from;
        while now < to {
            tile.advance(goal, 0., drum, now, now);
            if seen.last() != Some(&tile.shown) {
                seen.push(tile.shown);
            }
            now += 0.016;
        }
        seen
    }

    #[test]
    fn text_is_padded_cut_and_aligned() {
        let show =
            |text, length, align| layout(text, length, align).into_iter().collect::<String>();
        assert_eq!(show("oslo", 6, SplitFlapAlign::Left), "OSLO  ");
        assert_eq!(show("oslo", 7, SplitFlapAlign::Center), " OSLO  ");
        assert_eq!(show("oslo", 6, SplitFlapAlign::Right), "  OSLO");
        assert_eq!(show("oslo", 2, SplitFlapAlign::Right), "OS");
        assert_eq!(show("", 0, SplitFlapAlign::Center), "");
        assert_eq!(show("é", 2, SplitFlapAlign::Left), "É ");
    }

    #[test]
    fn flaps_only_turn_forward_and_skip_what_is_far() {
        let drum: Vec<char> = SPLIT_FLAP_CHARACTERS.chars().collect();
        assert_eq!(next_character('A', 'C', &drum, 10), 'B');
        assert_eq!(next_character('+', 'A', &drum, 10), ' ');
        assert_eq!(next_character(' ', 'Z', &drum, 10), 'Q');
        assert_eq!(next_character('A', 'B', &drum, 1), 'B');
        assert_eq!(next_character('A', '€', &drum, 10), '€');
        assert_eq!(next_character('€', 'A', &drum, 60), ' ');
        assert_eq!(next_character('A', 'B', &[], 10), 'B');
    }

    #[test]
    fn a_tile_turns_through_the_alphabet_and_stops() {
        let drum = drum(10);
        let mut tile = Tile::new(0, 'A');
        let seen = run(&mut tile, 'D', &drum, 0., 2.);
        assert_eq!(seen, ['A', 'B', 'C', 'D']);
        assert!(tile.flip.is_none());
        assert_eq!(tile.pose(2.), Tile::new(0, 'D').pose(0.));
    }

    #[test]
    fn a_new_goal_steers_a_running_tile() {
        let drum = drum(10);
        let mut tile = Tile::new(0, 'A');
        run(&mut tile, 'D', &drum, 0., 0.13);
        assert_eq!(run(&mut tile, 'B', &drum, 0.13, 6.).last(), Some(&'B'));
    }

    #[test]
    fn a_late_frame_catches_up() {
        let drum = drum(10);
        let mut tile = Tile::new(3, 'A');
        tile.advance('F', 0.1, &drum, 0., 0.);
        assert_eq!(tile.advance('F', 0.1, &drum, 60., 60.), 5);
        assert_eq!((tile.shown, tile.flip.is_none()), ('F', true));
    }

    #[test]
    fn a_flap_first_shown_late_still_falls_as_the_next_one_lands() {
        let drum = drum(10);
        let mut tile = Tile::new(0, 'A');
        tile.advance('Z', 0., &drum, 0.005, 0.016);
        let fall = tile.flip.as_ref().map_or(0., |flip| flip.duration);
        assert_eq!(fall, timer(0.08 * SPIN_PACE * jitter(0, 0)));
        tile.advance('Z', 0., &drum, 0.005 + fall, 0.016 + fall);
        let pose = tile.pose(0.01 + fall);
        assert!(pose.falling.is_some() && pose.landing.is_some());
        assert_eq!(tile.pose(0.04 + fall).falling, None);
    }

    #[test]
    fn landing_ends_flat() {
        for last in [false, true] {
            assert_eq!(landing(0., last), (90., 0.4));
            let (degrees, shade) = landing(1., last);
            assert!(degrees.abs() < 1e-3 && shade.abs() < 1e-3);
        }
        assert!((landing(0.75, true).0 - BOUNCE).abs() < 1e-3);
    }

    #[test]
    fn repeated_letters_do_not_trap_a_tile() {
        let mut tile = Tile::new(0, 'A');
        let drum = Drum {
            letters: letters("ABAC"),
            flip_duration: 0.,
            ..drum(10)
        };
        run(&mut tile, 'C', &drum, 0., 1.);
        assert_eq!(tile.shown, 'C');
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

    #[gpui::test]
    fn it_settles_once_for_each_text(cx: &mut TestAppContext) {
        let text = Rc::new(Cell::new("a"));
        let settled = Rc::new(Cell::new(0));
        let (now, count) = (text.clone(), settled.clone());
        let cx = stage(cx, move || {
            let count = count.clone();
            SplitFlap::new("board", now.get())
                .on_settled(move |_, _| count.set(count.get() + 1))
                .into_any_element()
        });
        let show = |next, wait, cx: &mut VisualTestContext| {
            text.set(next);
            cx.update(|window, _| window.refresh());
            frames(cx, wait)
        };
        assert_eq!((show("a", 60, cx), settled.get()), (0, 0));
        // Longer, then something else on the way, then nothing at all.
        show("departures", 10, cx);
        assert!(show("OSLO", 200, cx) < 199, "it comes to rest");
        assert_eq!(settled.get(), 1);
        show("", 10, cx);
        assert_eq!((show("", 10, cx), settled.get()), (0, 2));
    }

    #[gpui::test]
    fn a_screen_reader_reads_the_board(cx: &mut TestAppContext) {
        let tree = crate::aria::testing::read(cx, || SplitFlap::new("board", "OSLO"));
        assert_eq!(tree, "Label =\"OSLO\"\n");
    }
}

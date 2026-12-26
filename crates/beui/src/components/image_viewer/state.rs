//! Which image is open, and where the picture is on its way between a thumbnail and the viewer.

use super::LightboxImage;
use crate::{motion::Animatable as _, prelude::*};
use gpui::{Bounds, Point, Size};

/// `x, y, width, height` in the window.
pub(super) type Rect = [f32; 4];

pub(super) fn rect(bounds: Bounds<Pixels>) -> Rect {
    [
        bounds.origin.x,
        bounds.origin.y,
        bounds.size.width,
        bounds.size.height,
    ]
    .map(f32::from)
}

pub(super) fn covers([x, y, w, h]: Rect, at: Point<Pixels>) -> bool {
    let (left, top) = (f32::from(at.x), f32::from(at.y));
    (x..x + w).contains(&left) && (y..y + h).contains(&top)
}

/// `rect` made smaller or larger around its centre.
fn scaled([x, y, w, h]: Rect, scale: f32) -> Rect {
    let (dx, dy) = (w * (1. - scale) / 2., h * (1. - scale) / 2.);
    [x + dx, y + dy, w * scale, h * scale]
}

#[derive(Default)]
pub(super) struct State {
    /// The open image of an uncontrolled viewer.
    pub value: Option<SharedString>,
    /// The open image, or the last one while the viewer leaves.
    pub shown: Option<LightboxImage>,
    pub open: bool,
    /// The image that the viewer opened with. Its thumbnail is the one it grows from and shrinks
    /// into, also after paging to another.
    pub origin: Option<SharedString>,
    /// Where the thumbnails are laid out, and how much a press shrinks them.
    pub thumbs: Vec<(SharedString, Rect, f32)>,
    pub trip: Trip,
    /// Where the picture is.
    pub at: Option<Rect>,
    pub frame_opacity: f32,
    pub thumb_opacity: f32,
    pub index: usize,
    pub forward: bool,
    pub zoomed: bool,
    pub pan: Pan,
    pub slides: Vec<Slide>,
}

/// One way between the thumbnail and the viewer.
#[derive(Default)]
pub(super) struct Trip {
    pub count: usize,
    pub from: Option<Rect>,
    /// How visible the side was that this trip leaves behind. `None` when it leaves none, and the
    /// picture only changes its size.
    fades: Option<f32>,
    /// It leads nowhere, or has got there.
    done: bool,
}

/// An image that is in the frame or sliding through it.
#[derive(Clone)]
pub(super) struct Slide {
    pub image: LightboxImage,
    /// The side it came from or leaves to: 1 is right.
    pub enters: f32,
    pub leaves: f32,
    pub zoomed: bool,
}

/// How far a zoomed image is dragged.
#[derive(Default)]
pub(super) struct Pan {
    pub target: [f32; 2],
    pub at: [f32; 2],
    /// How far it can go in each direction.
    pub limit: [f32; 2],
    /// It was dragged past that and springs back.
    pub rebounds: [bool; 2],
    /// How often it has come to rest after that.
    pub rests: [usize; 2],
    /// Where it was when it was pressed, and whether that has become a drag.
    grab: Option<([f32; 2], bool)>,
}

impl State {
    /// Takes over what the caller wants to show. Returns whether anything is left to draw.
    pub fn show(&mut self, image: Option<(usize, LightboxImage)>) -> bool {
        let open = image.is_some();
        if let Some((index, image)) = image {
            let paged = self
                .shown
                .as_ref()
                .is_some_and(|shown| shown.id != image.id);
            if paged {
                self.forward = index >= self.index;
                self.zoomed = false;
                self.pan = Pan {
                    limit: self.pan.limit,
                    ..Pan::default()
                };
            }
            self.index = index;
            if self.shown.is_none() {
                self.origin = Some(image.id.clone());
                self.forward = true;
            }
            self.shown = Some(image);
        }
        if open != self.open {
            self.open = open;
            let left = if open {
                self.thumb_opacity
            } else {
                self.frame_opacity
            };
            self.trip = Trip {
                count: self.trip.count + 1,
                from: self.at,
                fades: Some(left),
                done: false,
            };
            if !open {
                self.pan.target = [0.; 2];
                self.pan.grab = None;
            }
        }
        self.shown.is_some()
    }

    fn thumb(&self) -> Option<Rect> {
        let origin = self.origin.as_ref()?;
        let (_, rect, scale) = self.thumbs.iter().find(|(id, ..)| id == origin)?;
        Some(scaled(*rect, *scale))
    }

    /// Moves the picture to `progress` of its trip, where `frame` is its place in the viewer.
    pub fn advance(&mut self, progress: f32, frame: Option<Rect>, morphs: bool) {
        let thumb = self.thumb().filter(|_| morphs);
        self.trip.done = progress >= 1.;
        let to = if self.open { frame } else { thumb };
        if self.open && self.trip.from.is_none() {
            self.trip.from = thumb;
        }
        let Some(((from, to), fades)) = self.trip.from.zip(to).zip(self.trip.fades) else {
            // Nothing to grow from or to shrink into.
            self.trip.done |= self.trip.from.zip(to).is_none();
            (self.frame_opacity, self.thumb_opacity) = (1., if morphs { 0. } else { 1. });
            self.at = match self.trip.from.zip(to) {
                Some((from, to)) => Some(from.between(&to, progress)),
                None => frame,
            };
            return;
        };
        self.at = Some(from.between(&to, progress));
        let (arrives, leaves) = crossfade(progress);
        (self.frame_opacity, self.thumb_opacity) = if self.open {
            (arrives, leaves * fades)
        } else {
            (leaves * fades, arrives)
        };
    }

    /// Glides to a frame of another shape, for an image with other proportions.
    pub fn reframe(&mut self) {
        if self.at.is_some() {
            self.trip = Trip {
                count: self.trip.count + 1,
                from: self.at,
                fades: None,
                done: false,
            };
        }
    }

    /// Whether the picture has got where it was going.
    pub fn arrived(&self) -> bool {
        self.trip.done
    }

    pub fn finish(&mut self) {
        *self = Self {
            value: self.value.take(),
            thumbs: std::mem::take(&mut self.thumbs),
            trip: Trip {
                count: self.trip.count,
                ..Trip::default()
            },
            thumb_opacity: 1.,
            ..Self::default()
        };
    }

    pub fn toggle_zoom(&mut self) {
        self.zoomed = !self.zoomed;
        self.pan = Pan {
            limit: self.pan.limit,
            ..Pan::default()
        };
    }
}

/// How visible the arriving and the leaving side are, as `motion` crossfades shared layouts.
fn crossfade(progress: f32) -> (f32, f32) {
    let arrives = (progress / 0.5).clamp(0., 1.);
    let leaves = ((progress - 0.5) / 0.45).clamp(0., 1.);
    ((1. - (1. - arrives).powi(2)).sqrt(), 1. - leaves)
}

/// Where the picture rests in a `stage`: as large as fits with its own proportions.
pub(super) fn frame(stage: Bounds<Pixels>, view: Size<Pixels>, ratio: f32) -> Rect {
    let [x, y, w, h] = rect(stage);
    let width = ((f32::from(view.height) - 160.) * ratio).clamp(0., w);
    let height = (width / ratio).min(h);
    [x + (w - width) / 2., y + (h - height) / 2., width, height]
}

impl Pan {
    /// How far an image `size` large can be dragged on a stage when it is twice that.
    pub fn measure(&mut self, size: [f32; 2], stage: Size<Pixels>) {
        let stage = [f32::from(stage.width), f32::from(stage.height)];
        self.limit = std::array::from_fn(|i| ((size[i] * 2. - stage[i]) / 2.).max(0.));
        if self.grab.is_none() {
            self.target = self.clamp(self.target);
        }
    }

    fn clamp(&self, at: [f32; 2]) -> [f32; 2] {
        std::array::from_fn(|i| at[i].clamp(-self.limit[i], self.limit[i]))
    }

    pub fn step(&mut self, by: [f32; 2]) {
        self.target = self.clamp([self.at[0] + by[0], self.at[1] + by[1]]);
        self.rebounds = [false; 2];
    }

    pub fn press(&mut self) {
        self.grab = Some((self.at, false));
        self.target = self.at;
        self.rebounds = [false; 2];
    }

    pub fn drag(&mut self, offset: Point<Pixels>) {
        let (limit, Some((from, dragging))) = (self.limit, &mut self.grab) else {
            return;
        };
        *dragging |= offset.magnitude() >= 3.;
        if *dragging {
            let offset = [f32::from(offset.x), f32::from(offset.y)];
            self.target = std::array::from_fn(|i| {
                let at = from[i] + offset[i];
                let edge = at.clamp(-limit[i], limit[i]);
                edge + (at - edge) * 0.08
            });
        }
    }

    pub fn release(&mut self) {
        self.grab = None;
        self.target = self.clamp(self.target);
        self.rebounds = [true; 2];
    }

    /// Moves one direction to where its spring has come. `motion` ends a rebound within a pixel of
    /// the edge, and the rest is a jump.
    pub fn move_to(&mut self, axis: usize, at: f32) {
        let rests = self.rebounds[axis] && (at - self.target[axis]).abs() <= 1.;
        self.rebounds[axis] &= !rests;
        self.rests[axis] += rests as usize;
        self.at[axis] = if rests { self.target[axis] } else { at };
    }
}

/// Whether a press that moved this far pages, and to which side.
pub(super) fn swipe(offset: Point<Pixels>) -> Option<isize> {
    let (dx, dy) = (f32::from(offset.x), f32::from(offset.y));
    (dx.abs() > 50. && dx.abs() > dy.abs() * 1.5).then_some(if dx < 0. { 1 } else { -1 })
}

#[cfg(test)]
mod tests {
    use super::*;

    const THUMB: Rect = [10., 10., 40., 50.];
    const FRAME: Rect = [100., 0., 400., 500.];

    fn image(id: &'static str) -> LightboxImage {
        LightboxImage::new(id, "https://example.com/a.png", id, 4., 5.)
    }

    fn state() -> State {
        let mut state = State::default();
        state.finish();
        state.thumbs.push(("a".into(), THUMB, 1.));
        state
    }

    #[test]
    fn the_trip_turns_round_where_it_is() {
        let mut state = state();
        assert!(state.show(Some((0, image("a")))));
        state.advance(0., None, true);
        state.advance(0.5, Some(FRAME), true);
        assert_eq!(state.at, Some([55., 5., 220., 275.]));
        assert_eq!((state.frame_opacity, state.thumb_opacity), (1., 1.));
        state.advance(0.725, Some(FRAME), true);
        assert!((state.thumb_opacity - 0.5).abs() < 1e-3);
        let halfway = state.at;
        state.show(None);
        state.advance(0., Some(FRAME), true);
        assert_eq!(state.at, halfway);
        assert_eq!((state.frame_opacity, state.thumb_opacity), (1., 0.));
        // The thumbnail moves meanwhile.
        state.thumbs[0].1 = [0., 90., 40., 50.];
        state.advance(1., Some(FRAME), true);
        assert_eq!(state.at, Some([0., 90., 40., 50.]));
        assert!(state.arrived());
    }

    #[test]
    fn it_returns_to_the_thumbnail_it_came_from() {
        let mut state = state();
        state.show(Some((0, image("a"))));
        state.advance(1., Some(FRAME), true);
        state.show(Some((1, image("b"))));
        assert!(state.forward);
        state.show(None);
        state.advance(1., Some(FRAME), true);
        assert_eq!(state.at, Some(THUMB));
    }

    #[test]
    fn it_opens_in_place_without_a_thumbnail() {
        let mut state = state();
        state.thumbs.clear();
        state.show(Some((0, image("a"))));
        state.advance(0., Some(FRAME), true);
        assert_eq!((state.at, state.frame_opacity), (Some(FRAME), 1.));
    }

    #[test]
    fn a_pan_gives_way_a_little_and_comes_back() {
        let mut pan = Pan::default();
        pan.measure([300., 100.], gpui::size(px(400.), px(400.)));
        assert_eq!(pan.limit, [100., 0.]);
        pan.press();
        pan.drag(point(px(1.), px(1.)));
        assert_eq!(pan.target, [0., 0.]);
        pan.drag(point(px(200.), px(-50.)));
        assert_eq!(pan.target, [108., -4.]);
        pan.release();
        assert_eq!(pan.target, [100., 0.]);
        pan.move_to(0, 101.5);
        pan.move_to(1, -0.9);
        assert_eq!((pan.at, pan.rebounds), ([101.5, 0.], [true, false]));
        pan.move_to(0, 100.9);
        assert_eq!((pan.at, pan.rebounds), ([100., 0.], [false; 2]));
        pan.step([-40., 40.]);
        assert_eq!(pan.target, [60., 0.]);
    }

    #[test]
    fn only_sideways_swipes_page() {
        let swipe = |x, y| swipe(point(px(x), px(y)));
        assert_eq!(swipe(-60., 10.), Some(1));
        assert_eq!(swipe(60., 10.), Some(-1));
        assert_eq!(swipe(60., 50.), None);
        assert_eq!(swipe(50., 0.), None);
    }

    #[test]
    fn the_frame_keeps_its_proportions() {
        let stage = Bounds::new(point(px(24.), px(76.)), gpui::size(px(752.), px(488.)));
        let view = gpui::size(px(800.), px(640.));
        assert_eq!(frame(stage, view, 0.8), [208., 80., 384., 480.]);
        assert_eq!(frame(stage, view, 4.), [24., 226., 752., 188.]);
    }
}

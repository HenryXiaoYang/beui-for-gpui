//! Where the cards are, in the folder, in the overlay and on the way between them.

use crate::{Effect, Transform, motion::Animatable as _};
use gpui::{
    App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId, Pixels, Window,
};

/// A card's size in the folder.
pub(super) const CARD: [f32; 2] = [96., 160.];

/// How a card lies in the folder.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Fan {
    /// Its middle, from where all cards are laid out.
    pub x: f32,
    pub y: f32,
    pub rotate: f32,
    pub scale: f32,
    pub opacity: f32,
}

impl Fan {
    /// The card at `index` of `count`, with the fan opened by `open` of the way.
    pub fn new(index: usize, count: usize, open: f32) -> Self {
        let offset = index as f32 - (count as f32 - 1.) / 2.;
        let distance = offset.abs();
        let (scale, opacity): (f32, f32) = match distance {
            0. => (1.04, 1.),
            1. => (0.95, 0.78),
            _ => (0.88, 0.58),
        };
        let y = 8. - (2. - distance).max(0.) * 8.;
        let (x, rotate) = (offset * 44., offset * 6.);
        let toward = |closed: f32, opened: f32| closed.between(&opened, open);
        Self {
            x: toward(x, x * 1.4),
            y: toward(y, y - 8.),
            rotate: toward(rotate, rotate * 1.3),
            scale: toward(scale, scale * 1.02),
            opacity: toward(opacity, (opacity + 0.18).min(1.)),
        }
    }
}

/// What a card looks like in the window.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Pose {
    pub center: [f32; 2],
    pub size: [f32; 2],
    pub rotate: f32,
    pub opacity: f32,
}

impl Pose {
    /// How a card lies in the folder whose cards are laid out around `middle`.
    pub fn resting(middle: [f32; 2], fan: Fan) -> Self {
        Self {
            center: [middle[0] + fan.x, middle[1] + fan.y],
            size: CARD.map(|side| side * fan.scale),
            rotate: fan.rotate,
            opacity: fan.opacity,
        }
    }

    pub fn laid_out(bounds: Bounds<Pixels>) -> Self {
        let center = bounds.center();
        Self {
            center: [center.x, center.y].map(f32::from),
            size: [bounds.size.width, bounds.size.height].map(f32::from),
            rotate: 0.,
            opacity: 1.,
        }
    }

    /// On the way to `to`, all but the opacity.
    pub fn toward(self, to: Self, progress: f32) -> Self {
        Self {
            center: self.center.between(&to.center, progress),
            size: self.size.between(&to.size, progress),
            rotate: self.rotate.between(&to.rotate, progress),
            opacity: to.opacity,
        }
    }

    /// On the way back into the folder, from this place in the overlay.
    ///
    /// `motion` sets off from the upright box around a card that is still turned, and stretches the
    /// card's own offset in the folder along with its size, so it starts a little beside where it
    /// was. `began` is how the card lay when it set off, and `now` how it lies. Its opacity goes with
    /// the trip, unless the fan is opening meanwhile and `fanning` it already.
    pub fn back(
        self,
        middle: [f32; 2],
        (began, now): (Fan, Fan),
        fanning: bool,
        progress: f32,
    ) -> Self {
        let (sin, cos) = self.rotate.to_radians().abs().sin_cos();
        let [width, height] = self.size;
        let size = [width * cos + height * sin, width * sin + height * cos];
        let stretch = [0, 1].map(|i| size[i] / (CARD[i] * began.scale));
        let left = 1. - progress;
        let (began, own) = ([began.x, began.y], [now.x, now.y]);
        Self {
            center: std::array::from_fn(|i| {
                let start = self.center[i] - middle[i] - began[i] * stretch[i];
                middle[i] + own[i] + start * left
            }),
            size: [0, 1].map(|i| CARD[i] * now.scale * stretch[i].between(&1., progress)),
            rotate: self.rotate.between(&now.rotate, progress),
            opacity: if fanning {
                now.opacity
            } else {
                self.opacity.between(&now.opacity, progress)
            },
        }
    }

    /// The same as part of something that is scaled around `origin`.
    pub fn scaled(self, origin: [f32; 2], scale: f32) -> Self {
        Self {
            center: std::array::from_fn(|i| origin[i] + (self.center[i] - origin[i]) * scale),
            size: self.size.map(|side| side * scale),
            ..self
        }
    }

    /// Shows what is laid out in `bounds` like this.
    fn transform(self, bounds: Bounds<Pixels>) -> Transform {
        let own = Self::laid_out(bounds);
        let ratio = |i: usize| self.size[i] / own.size[i].max(1.);
        Transform::new()
            .translate(
                self.center[0] - own.center[0],
                self.center[1] - own.center[1],
            )
            .rotate(self.rotate)
            .scale_xy(ratio(0), ratio(1))
    }
}

/// How visible the arriving and the leaving copy are, as `motion` crossfades shared layouts.
pub(super) fn crossfade(progress: f32) -> (f32, f32) {
    let arrives = (progress / 0.5).clamp(0., 1.);
    let leaves = ((progress - 0.5) / 0.45).clamp(0., 1.);
    ((1. - (1. - arrives).powi(2)).sqrt(), 1. - leaves)
}

/// How many cards the overlay shows in a row.
pub(super) fn columns(view: f32) -> usize {
    match view {
        1024.0.. => 5,
        640.0.. => 3,
        _ => 2,
    }
}

type Place = Box<dyn FnOnce(Pose, &mut Window, &mut App) -> Pose>;

/// Shows `card` where `place` says, which is given where it is laid out.
pub(super) fn placed(
    card: Effect,
    place: impl FnOnce(Pose, &mut Window, &mut App) -> Pose + 'static,
) -> Placed {
    Placed {
        card: Some(card),
        place: Some(Box::new(place)),
    }
}

pub(super) struct Placed {
    card: Option<Effect>,
    place: Option<Place>,
}

impl Element for Placed {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let card = self.card.get_or_insert_with(|| crate::effect(gpui::Empty));
        card.request_layout(None, None, window, cx)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some((card, place)) = self.card.take().zip(self.place.take()) {
            let pose = place(Pose::laid_out(bounds), window, cx);
            let mut card = card.transform(pose.transform(bounds)).opacity(pose.opacity);
            card.prepaint(None, None, bounds, &mut (), window, cx);
            self.card = Some(card);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(card) = &mut self.card {
            card.paint(None, None, bounds, &mut (), &mut (), window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f32, b: f32) {
        assert!((a - b).abs() < 0.03, "{a} is not {b}");
    }

    #[test]
    fn the_fan_opens_as_in_the_original() {
        let first = Fan::new(0, 5, 1.);
        near(first.x, -123.2);
        near(first.rotate, -15.6);
        near(first.scale, 0.8976);
        near(first.opacity, 0.76);
        let middle = Fan::new(2, 5, 0.);
        assert_eq!((middle.x, middle.y, middle.scale), (0., -8., 1.04));
        assert_eq!(Fan::new(1, 5, 1.).y, -8.);
        assert_eq!(Fan::new(0, 1, 0.).opacity, 1.);
    }

    /// Against what Chrome shows 16ms after closing.
    #[test]
    fn cards_set_off_beside_their_place_in_the_overlay() {
        let grid = Pose {
            center: [-254.667, -42.667],
            size: [160., 213.333],
            rotate: 0.,
            opacity: 1.,
        };
        let (began, now) = (Fan::new(0, 5, 0.), Fan::new(0, 5, 0.0582));
        let pose = grid.back([0.; 2], (began, now), true, 0.0582);
        near(pose.center[0], -172.931);
        near(pose.center[1], -44.061);
        near(pose.size[0] / 96., 1.62276);
        near(pose.size[1] / 160., 1.30843);
        assert_eq!(pose.opacity, now.opacity);
        // Turned round halfway, with the fan still open.
        let halfway = Pose {
            center: [-208.15, -27.571],
            size: [160. * 0.83673, 213.333 * 0.884375],
            rotate: -5.5197,
            opacity: 1.,
        };
        let open = Fan::new(0, 5, 1.);
        let pose = halfway.back([0.; 2], (open, open), false, 0.0582);
        near(pose.center[0], -115.371);
        near(pose.size[0] / 96., 1.53756);
        near(pose.rotate, -6.10652);
        near(pose.opacity, 0.986);
        assert_eq!(
            halfway.back([0.; 2], (open, open), false, 1.),
            Pose::resting([0.; 2], open)
        );
    }

    #[test]
    fn a_press_scales_the_cards_around_the_button() {
        let pose = Pose {
            center: [10., 30.],
            size: [50., 80.],
            rotate: 5.,
            opacity: 0.5,
        };
        let pressed = pose.scaled([20., 20.], 0.5);
        assert_eq!((pressed.center, pressed.size), ([15., 25.], [25., 40.]));
    }

    #[test]
    fn narrow_windows_have_fewer_columns() {
        assert_eq!([1024., 1023., 640., 639.].map(columns), [5, 3, 3, 2]);
    }
}

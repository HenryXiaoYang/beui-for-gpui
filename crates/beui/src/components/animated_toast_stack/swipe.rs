//! Swiping a toast away.

use crate::{
    interaction::{DragEvent, DragPhase},
    overlay::Side,
};
use gpui::Axis;

/// A press becomes a drag after this many pixels, and picks its direction after this many.
const START: f64 = 3.;
const LOCK: f32 = 10.;
/// A swipe this far (px) or this fast (px/s) dismisses.
const DISTANCE: f32 = 48.;
const SPEED: f32 = 500.;

/// Where a toast has been dragged to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Slide {
    #[default]
    Rest,
    Held {
        from: [f32; 2],
        at: [f32; 2],
        dragging: bool,
        axis: Option<Axis>,
    },
    /// Springs back after it was let go.
    Settling {
        from: [f32; 2],
        velocity: [f32; 2],
        since: f64,
    },
}

/// `motion`'s spring for something let go outside of its bounds: stiffness 200, damping 40. Its
/// position and speed after `t` seconds, on the way to 0.
fn settle(from: f32, velocity: f32, t: f32) -> (f32, f32) {
    let root = 200f32.sqrt();
    let (slow, fast) = (root - 20., -root - 20.);
    let a = (velocity - fast * from) / (slow - fast);
    let (a, b) = (a * (slow * t).exp(), (from - a) * (fast * t).exp());
    (a + b, slow * a + fast * b)
}

impl Slide {
    /// `None` once it is back.
    pub fn at(&self, now: f64) -> Option<[f32; 2]> {
        match *self {
            Self::Rest => None,
            Self::Held { at, .. } => Some(at),
            Self::Settling {
                from,
                velocity,
                since,
            } => {
                let t = (now - since) as f32;
                let axes = [0, 1].map(|i| settle(from[i], velocity[i], t));
                let settled = |(x, speed): &(f32, f32)| x.abs() <= 1. && speed.abs() <= 10.;
                (t <= 0. || !axes.iter().all(settled)).then(|| axes.map(|(x, _)| x))
            }
        }
    }

    /// Follows a drag. Returns where to throw the toast if this ends it with a swipe.
    pub fn drag(&mut self, event: &DragEvent, directions: &[Side], now: f64) -> Option<[f32; 2]> {
        let allowed = |side| directions.contains(&side);
        let horizontal = allowed(Side::Left) || allowed(Side::Right);
        let vertical = allowed(Side::Top) || allowed(Side::Bottom);
        let offset = [f32::from(event.offset.x), f32::from(event.offset.y)];
        match event.phase {
            DragPhase::Start => {
                let at = self.at(now).unwrap_or_default();
                *self = Self::Held {
                    from: at,
                    at,
                    dragging: false,
                    axis: match (horizontal, vertical) {
                        (true, false) => Some(Axis::Horizontal),
                        (false, true) => Some(Axis::Vertical),
                        _ => None,
                    },
                };
                None
            }
            DragPhase::Move => {
                let Self::Held {
                    from,
                    at,
                    dragging,
                    axis,
                } = self
                else {
                    return None;
                };
                *dragging |= event.offset.magnitude() >= START;
                if !*dragging {
                    return None;
                }
                let Some(axis) = *axis else {
                    if offset[1].abs() > LOCK {
                        *axis = Some(Axis::Vertical);
                    } else if offset[0].abs() > LOCK {
                        *axis = Some(Axis::Horizontal);
                    }
                    return None;
                };
                // Pulls freely toward a direction that dismisses, barely against one that doesn't.
                let (i, sides) = match axis {
                    Axis::Horizontal => (0, [Side::Left, Side::Right]),
                    Axis::Vertical => (1, [Side::Top, Side::Bottom]),
                };
                let to = from[i] + offset[i];
                let side = sides[usize::from(to > 0.)];
                at[i] = to * if allowed(side) { 0.4 } else { 0.04 };
                None
            }
            DragPhase::End => {
                let Self::Held { at, dragging, .. } = *self else {
                    return None;
                };
                let velocity = [f32::from(event.velocity.x), f32::from(event.velocity.y)];
                *self = Self::Settling {
                    from: at,
                    // One that is off its place already starts back from rest.
                    velocity: if dragging && at == [0., 0.] {
                        velocity
                    } else {
                        [0., 0.]
                    },
                    since: now,
                };
                if !dragging {
                    return None;
                }
                let i = usize::from(offset[0].abs() < offset[1].abs());
                let forward = offset[i] >= 0.;
                let side = match (i, forward) {
                    (0, false) => Side::Left,
                    (0, true) => Side::Right,
                    (_, false) => Side::Top,
                    (_, true) => Side::Bottom,
                };
                let far = offset[i].abs() >= DISTANCE || velocity[i].abs() >= SPEED;
                if !allowed(side) || !far {
                    return None;
                }
                let mut to = [0., 0.];
                to[i] = [120., 48.][i] * if forward { 1. } else { -1. };
                Some(to)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, px};

    const ALL: [Side; 3] = [Side::Left, Side::Right, Side::Bottom];

    fn swipe(
        steps: &[(f32, f32)],
        velocity: f32,
        directions: &[Side],
    ) -> (Slide, Option<[f32; 2]>) {
        let mut slide = Slide::Rest;
        let event = |phase, (x, y): (f32, f32)| DragEvent {
            phase,
            position: point(px(x), px(y)),
            offset: point(px(x), px(y)),
            velocity: point(px(velocity), px(0.)),
        };
        slide.drag(&event(DragPhase::Start, (0., 0.)), directions, 0.);
        for step in steps {
            slide.drag(&event(DragPhase::Move, *step), directions, 0.);
        }
        let before = slide;
        let to = slide.drag(
            &event(DragPhase::End, steps.last().copied().unwrap_or_default()),
            directions,
            0.,
        );
        (before, to)
    }

    #[test]
    fn a_long_swipe_throws_it_and_a_short_one_does_not() {
        let (at, to) = swipe(&[(12., 0.), (60., 4.)], 0., &ALL);
        assert_eq!(at.at(0.), Some([24., 0.]));
        assert_eq!(to, Some([120., 0.]));
        assert_eq!(swipe(&[(12., 0.), (40., 0.)], 0., &ALL).1, None);
        assert_eq!(
            swipe(&[(12., 0.), (40., 0.)], 600., &ALL).1,
            Some([120., 0.])
        );
        assert_eq!(swipe(&[(0., 12.), (0., 50.)], 0., &ALL).1, Some([0., 48.]));
    }

    #[test]
    fn it_resists_a_direction_that_does_not_dismiss() {
        let (at, to) = swipe(&[(0., -12.), (0., -100.)], 0., &ALL);
        assert_eq!(at.at(0.), Some([0., -4.]));
        assert_eq!(to, None);
    }

    #[test]
    fn a_click_is_not_a_drag() {
        let (at, to) = swipe(&[(1., 1.)], 900., &ALL);
        assert_eq!((at.at(0.), to), (Some([0., 0.]), None));
    }

    #[test]
    fn it_springs_back() {
        let slide = Slide::Settling {
            from: [24., 0.],
            velocity: [0., 0.],
            since: 0.,
        };
        // Printed by `motion` one frame after letting go at 24.
        assert!((slide.at(0.016).unwrap()[0] - 23.7424).abs() < 0.3);
        assert_eq!(slide.at(2.), None);
    }
}

//! Dots that swell and give way around a point, which drifts by itself or follows the pointer.

use crate::{prelude::*, shader};
use gpui::{Bounds, Entity, HoverListenerMode, Point, canvas};

/// Between the dots.
const GAP: f32 = 10.;
/// The time beUI's frames take. It moves the point by a share of its way in each.
const FRAME: f64 = 0.016;

/// `uniforms[0]` is the point, the reach of its influence and the opacity of the dots' color,
/// `uniforms[1]` that color, `uniforms[2]` where the dots start and how many there are.
const DOTS: &str = "
fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let point = uniforms[0].xy;
    let radius = uniforms[0].z;
    let origin = uniforms[2].xy;
    let last = uniforms[2].zw - 1.0;
    let nearest = round((p - origin) / 10.0);
    // A dot is pushed 9px away at most.
    var reach = 0.0;
    if (distance(p, point) < radius + 12.0) { reach = 2.0; }
    var clear = 1.0;
    for (var y = -reach; y <= reach; y += 1.0) {
        for (var x = -reach; x <= reach; x += 1.0) {
            let cell = nearest + vec2<f32>(x, y);
            if (any(cell < vec2<f32>(0.0)) || any(cell > last)) { continue; }
            let anchor = origin + cell * 10.0;
            let away = anchor - point;
            let length = length(away);
            let near = max(0.0, 1.0 - length / radius);
            let influence = near * near * (3.0 - 2.0 * near);
            var center = anchor;
            if (length > 0.0) { center += away / length * influence * influence * 9.0; }
            let dot = 0.65 + influence * 0.85;
            let covered = clamp((dot - distance(p, center)) / px + 0.5, 0.0, 1.0);
            clear *= 1.0 - covered * (0.17 + influence * 0.72);
        }
    }
    let alpha = (1.0 - clear) * uniforms[1].a;
    return vec4<f32>(uniforms[1].rgb * alpha, alpha);
}
";

#[derive(Default)]
struct Drift {
    /// Where the point is, from the middle of the field.
    at: [f32; 2],
    size: [f32; 2],
    /// The pointer in the window, while it is over the field.
    pointer: Option<Point<Pixels>>,
    seen: Option<f64>,
    /// When it first showed. The drift starts from there.
    since: Option<f64>,
}

impl Drift {
    /// Moves on to `now` and returns the point from the corner of the field.
    fn step(&mut self, bounds: Bounds<Pixels>, now: f64, reduce: bool) -> [f32; 2] {
        let size = [bounds.size.width, bounds.size.height].map(f32::from);
        if self.size != size {
            (self.size, self.at) = (size, [0.; 2]);
        }
        let drifted = now - *self.since.get_or_insert(now);
        if !reduce {
            let target = match self.pointer {
                Some(pointer) => {
                    let from = pointer - bounds.center();
                    [f32::from(from.x), f32::from(from.y)]
                }
                None => [
                    (drifted / 1.7).sin() as f32 * size[0] * 0.12,
                    (drifted / 2.1).cos() as f32 * size[1] * 0.1,
                ],
            };
            let share: f32 = if self.pointer.is_some() { 0.16 } else { 0.045 };
            let frames = self.seen.map_or(1., |seen| (now - seen) / FRAME) as f32;
            let share = 1. - (1. - share).powf(frames);
            for (at, target) in self.at.iter_mut().zip(target) {
                *at += (target - *at) * share;
            }
        }
        self.seen = Some(now);
        [0, 1].map(|i| size[i] / 2. + self.at[i])
    }
}

pub(super) struct Dither {
    drift: Entity<Drift>,
    interactive: bool,
}

impl Dither {
    pub(super) fn new(interactive: bool, window: &mut Window, cx: &mut App) -> Self {
        Self {
            drift: window.use_keyed_state("drift", cx, |_, _| Drift::default()),
            interactive: interactive && !motion::reduced_motion(cx),
        }
    }

    pub(super) fn element(self, cx: &App) -> impl IntoElement + use<> {
        let color = gpui::Rgba::from(cx.theme().foreground);
        let color = [color.r, color.g, color.b, color.a];
        let Self { drift, interactive } = self;
        let (moved, left) = (drift.clone(), drift.clone());
        let dots = canvas(
            move |bounds, window, cx| {
                let reduce = motion::reduced_motion(cx);
                let now = motion::now(cx);
                // Out of sight it rests.
                let seen = !bounds.intersect(&window.content_mask().bounds).is_empty();
                if seen && !reduce {
                    window.request_animation_frame();
                }
                drift.update(cx, |drift, _| drift.step(bounds, now, reduce))
            },
            move |bounds, [x, y], window, _| {
                let size = [bounds.size.width, bounds.size.height].map(f32::from);
                let count = size.map(|size| (size / GAP).ceil() + 1.);
                let start = [0, 1].map(|i| (size[i] - (count[i] - 1.) * GAP) / 2.);
                let radius = size[0].min(size[1]) * 0.38;
                shader(DOTS)
                    .uniforms([
                        [x, y, radius, 0.],
                        color,
                        [start[0], start[1], count[0], count[1]],
                    ])
                    .paint_at(bounds, window);
            },
        );
        div()
            .id("dither")
            .cover()
            .child(dots.cover())
            .when(interactive, |this| {
                this.hover_listener_mode(HoverListenerMode::InputModalityIndependent)
                    .on_mouse_move(move |event, _, cx| {
                        moved.update(cx, |drift, _| drift.pointer = Some(event.position));
                    })
                    .on_hover(move |hovered, _, cx| {
                        if !hovered {
                            left.update(cx, |drift, _| drift.pointer = None);
                        }
                    })
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_point_moves_as_far_at_any_frame_rate() {
        let field = Bounds::new(point(px(10.), px(10.)), size(px(200.), px(200.)));
        let after = |frames: usize| {
            let mut drift = Drift {
                pointer: Some(point(px(160.), px(60.))),
                seen: Some(0.),
                size: [200.; 2],
                ..Drift::default()
            };
            (1..=frames).fold([0.; 2], |_, frame| {
                drift.step(field, 0.32 * frame as f64 / frames as f64, false)
            })
        };
        let (slow, fast) = (after(10), after(40));
        assert!((slow[0] - fast[0]).abs() < 0.01, "{slow:?} {fast:?}");
        assert!(slow[0] > 140. && slow[1] < 60., "{slow:?} is near 150, 50");
    }

    #[test]
    fn reduced_motion_keeps_it_in_the_middle() {
        let field = Bounds::new(point(px(10.), px(10.)), size(px(200.), px(100.)));
        assert_eq!(Drift::default().step(field, 5., true), [100., 50.]);
    }
}

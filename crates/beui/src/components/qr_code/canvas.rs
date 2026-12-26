//! Draws a code at one moment of its build.

use super::{Layout, Piece, QrCodeVariant, SPREAD, hash};
use crate::{
    color::alpha,
    vector::{Placement, Stroke, SvgPath, SvgPathBuilder},
};
use gpui::{
    Background, Bounds, Hsla, Pixels, Rgba, Window, linear_color_stop, linear_gradient, point, px,
    size,
};
use std::{
    collections::BTreeMap,
    f32::consts::{FRAC_PI_2, PI, TAU},
};

/// How far a swarm path bows outward, as a share of its length, and what a piece adds to that.
const BEND: f32 = 0.14;
const BEND_SPREAD: f32 = 0.12;
/// How much longer a piece gets at top speed on the longest flight. It gets thinner to match.
const STRETCH: f32 = 1.3;
/// Share of that an eye takes, which would turn into a long bar.
const EYE_STRETCH: f32 = 0.2;
/// How far a scan piece drops, and how far a smoke piece rises, in modules.
const DROP: f32 = 1.6;
const SMOKE_DRIFT: f32 = 1.;
/// Height of the soft trail behind the scan bar in pixels.
const SCAN_TRAIL: f32 = 28.;
const PUFFS: i32 = 90;
/// Life of one puff in milliseconds, and over how long they are released.
const PUFF_LIFE: f32 = 560.;
const SMOKE_EMIT: f32 = SPREAD * 0.9;
/// Width of the band that puffs rise from, as a share of the square.
const SMOKE_BAND: f32 = 0.75;
/// A puff's radius at both ends of its life in modules, and its peak opacity.
const PUFF_START: f32 = 1.4;
const PUFF_END: f32 = 3.6;
const PUFF_ALPHA: f32 = 0.22;

const OMEGA: f32 = 7.;

/// A critically damped spring that starts at rest and lands exactly at 1.
fn settle(t: f32) -> f32 {
    let at = |t: f32| 1. - (1. + OMEGA * t) * (-OMEGA * t).exp();
    at(t) / at(1.)
}

/// Speed of `settle`, from 0 to 1.
fn speed_at(t: f32) -> f32 {
    OMEGA * t * (1. - OMEGA * t).exp()
}

/// Moves, turns and stretches a shape around its own origin.
#[derive(Clone, Copy)]
struct Pose {
    at: [f32; 2],
    /// Radians.
    angle: f32,
    scale: [f32; 2],
}

impl Pose {
    fn at(x: f32, y: f32) -> Self {
        Self {
            at: [x, y],
            angle: 0.,
            scale: [1., 1.],
        }
    }

    fn map(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        let (sin, cos) = self.angle.sin_cos();
        let (x, y) = (x * self.scale[0], y * self.scale[1]);
        [
            self.at[0] + x * cos - y * sin,
            self.at[1] + x * sin + y * cos,
        ]
    }
}

pub(super) struct Canvas<'a> {
    layout: &'a Layout,
    ink: Hsla,
    bounds: Bounds<Pixels>,
    scale: f32,
    /// Shapes of the same layer and opacity, from 0 to 255, are drawn as one path.
    shapes: BTreeMap<(usize, u8), SvgPathBuilder>,
    layer: usize,
}

impl<'a> Canvas<'a> {
    pub fn new(bounds: Bounds<Pixels>, layout: &'a Layout, ink: Hsla) -> Self {
        Self {
            layout,
            ink,
            bounds,
            scale: f32::from(bounds.size.width) / layout.size,
            shapes: BTreeMap::new(),
            layer: 0,
        }
    }

    /// The whole code in place.
    pub fn rest(&mut self, opacity: f32, window: &mut Window) {
        for piece in &self.layout.pieces {
            self.piece(piece, Pose::at(piece.x, piece.y), false, opacity);
        }
        self.paint(window);
    }

    /// The code `clock` milliseconds into its build.
    pub fn build(&mut self, clock: f32, variant: QrCodeVariant, window: &mut Window) {
        let layout = self.layout;
        let mut moving = Vec::new();
        for piece in &layout.pieces {
            let t = layout.progress(piece, variant, clock);
            if t >= 1. {
                self.piece(piece, Pose::at(piece.x, piece.y), false, 1.);
            } else if t > 0. {
                moving.push((piece, t));
            }
        }
        self.paint(window);
        self.wavefront(clock / SPREAD, variant, window);
        let mut solid = false;
        for &(piece, t) in &moving {
            let k = settle(t);
            match variant {
                QrCodeVariant::Swarm => {
                    let opacity = (t * 6.).min(1.);
                    // Only these overlap, which shows while they fade in.
                    if opacity < 1. || !solid {
                        self.layer += 1;
                    }
                    solid = opacity == 1.;
                    self.fly(piece, t, opacity);
                }
                QrCodeVariant::Ripple => self.pop(piece, t),
                QrCodeVariant::Scan => {
                    let pose = Pose::at(piece.x, piece.y - (1. - k) * layout.cell * DROP);
                    self.piece(piece, pose, false, t * 3.);
                }
                QrCodeVariant::Smoke => {
                    let pose = Pose::at(piece.x, piece.y + (1. - k) * layout.cell * SMOKE_DRIFT);
                    self.piece(piece, pose, false, k.powf(1.4));
                }
            }
        }
        self.paint(window);
        if variant == QrCodeVariant::Smoke {
            self.smoke(&moving, clock, window);
        }
    }

    /// What each piece waits for, drawn faintly while it moves.
    fn wavefront(&self, q: f32, variant: QrCodeVariant, window: &mut Window) {
        if q <= 0. || q >= 1. {
            return;
        }
        let size = self.layout.size;
        let fade = (PI * q).sin();
        match variant {
            QrCodeVariant::Ripple => {
                let ([x, y], r) = (self.layout.origin, q * self.layout.reach);
                let ring = SvgPath::builder()
                    .move_to(x - r, y)
                    .arc_to(r, r, false, true, [x + r, y])
                    .arc_to(r, r, false, true, [x - r, y])
                    .close()
                    .build();
                let color = alpha(self.ink, 0.22 * fade);
                ring.stroke(Stroke::new(1.5), self.place(), color, window);
            }
            QrCodeVariant::Scan => {
                let y = q * size;
                let ink = |opacity: f32| alpha(self.ink, opacity * fade);
                let trail = linear_gradient(
                    180.,
                    linear_color_stop(ink(0.), 0.),
                    linear_color_stop(ink(0.08), 1.),
                );
                self.band(y - SCAN_TRAIL, SCAN_TRAIL, trail, window);
                self.band(y - 1., 1.5, ink(0.3).into(), window);
            }
            QrCodeVariant::Swarm | QrCodeVariant::Smoke => {}
        }
    }

    fn band(&self, y: f32, height: f32, color: Background, window: &mut Window) {
        SvgPath::builder()
            .move_to(0., y)
            .line_to(self.layout.size, y)
            .line_to(self.layout.size, y + height)
            .line_to(0., y + height)
            .close()
            .build()
            .fill(self.place(), color, window);
    }

    /// Grows in place from a round seed.
    fn pop(&mut self, piece: &Piece, t: f32) {
        let k = settle(t);
        let half = piece.side / 2.;
        let mut pose = Pose::at(piece.x + half, piece.y + half);
        if piece.eye {
            pose.scale = [k, k];
            self.piece(piece, pose, true, t * 4.);
        } else {
            let side = piece.side * k;
            let radius = side / 2. + (self.layout.radius - side / 2.) * k;
            self.rounded(
                pose,
                [-side / 2., -side / 2., side, side],
                radius,
                false,
                t * 4.,
            );
        }
    }

    /// Flies from the origin, bowing away from the centre line, so that the paths fan out like a
    /// fountain instead of crossing.
    fn fly(&mut self, piece: &Piece, t: f32, opacity: f32) {
        let k = settle(t);
        let half = piece.side / 2.;
        let [ox, oy] = self.layout.origin;
        let (cx, cy) = (piece.x + half, piece.y + half);
        let (dx, dy) = (cx - ox, cy - oy);
        let side = if dx < 0. { 1. } else { -1. };
        let bend = (BEND + BEND_SPREAD * piece.random) * side;
        let (qx, qy) = (ox + dx / 2. + dy * bend, oy + dy / 2. - dx * bend);
        let u = 1. - k;
        let angle = (u * (qy - oy) + k * (cy - qy)).atan2(u * (qx - ox) + k * (cx - qx));
        let rest = (angle / FRAC_PI_2).round() * FRAC_PI_2;
        // Longer flights are faster, and stretch more.
        let speed = speed_at(t) * piece.distance;
        let along = 1. + STRETCH * speed * if piece.eye { EYE_STRETCH } else { 1. };
        let mut pose = Pose {
            at: [
                u * u * ox + 2. * u * k * qx + k * k * cx,
                u * u * oy + 2. * u * k * qy + k * k * cy,
            ],
            // Faces its heading in flight and turns square as it settles.
            angle: rest + (angle - rest) * u * u,
            scale: [1., 1.],
        };
        if piece.eye {
            pose.scale = [along, 1. / along];
            self.piece(piece, pose, true, opacity);
        } else {
            let (l, w) = (piece.side * along, piece.side / along);
            let radius = self.layout.radius;
            let radius = radius + (w / 2. - radius) * (speed * 2.).min(1.);
            self.rounded(pose, [-l / 2., -w / 2., l, w], radius, false, opacity);
        }
    }

    /// Smoke rising from the bottom, and a haze where each piece is gathering.
    fn smoke(&self, moving: &[(&Piece, f32)], clock: f32, window: &mut Window) {
        let &Layout { size, cell, .. } = self.layout;
        let mut puffs = Vec::new();
        // In the order of the rows, so that puffs drawn together are near each other.
        for &(piece, t) in moving {
            let k = settle(t);
            let half = piece.side / 2.;
            let haze = if piece.eye { half * 1.3 } else { cell * 1.6 } * (1.4 - k);
            puffs.push([
                piece.x + half,
                piece.y + half + (1. - k) * cell * SMOKE_DRIFT,
                haze,
                0.35 * (t * 4.).min(1.) * (1. - k),
            ]);
        }
        for i in 0..PUFFS {
            let u = (clock - i as f32 / PUFFS as f32 * SMOKE_EMIT) / PUFF_LIFE;
            if u <= 0. || u >= 1. {
                continue;
            }
            let [h1, h2, h3] = [1, 2, 3].map(|part| hash(i * 3 + part));
            // Rises fast, then slows and spreads as it cools.
            let rise = size * (0.55 + 0.6 * h2) * (1. - (1. - u) * (1. - u));
            let curl = (h3 * TAU + u * 4.).sin() * cell * 2.4 * u;
            puffs.push([
                size / 2. + (h1 - 0.5) * size * SMOKE_BAND + curl,
                size + cell * 2. - rise,
                cell * (PUFF_START + (PUFF_END - PUFF_START) * u),
                PUFF_ALPHA * (u * 6.).min(1.) * (1. - u).powf(1.5),
            ]);
        }
        let ink = Rgba::from(self.ink);
        // One shader takes 200 values. Their order doesn't matter, as all have the same color.
        for puffs in puffs.chunks(198) {
            let edge = |side: fn(&[f32; 4]) -> f32| puffs.iter().map(side);
            let left = edge(|p| p[0] - p[2]).fold(size, f32::min).max(0.).floor();
            let top = edge(|p| p[1] - p[2]).fold(size, f32::min).max(0.).floor();
            let right = edge(|p| p[0] + p[2]).fold(0., f32::max).min(size).ceil();
            let bottom = edge(|p| p[1] + p[2]).fold(0., f32::max).min(size).ceil();
            if right <= left || bottom <= top {
                continue;
            }
            let scale = self.scale;
            let mut uniforms = vec![
                [ink.r, ink.g, ink.b, ink.a],
                [puffs.len() as f32, 0., 0., 0.],
            ];
            uniforms.extend(puffs.iter().map(|&[x, y, radius, opacity]| {
                [
                    (x - left) * scale,
                    (y - top) * scale,
                    radius * scale,
                    opacity,
                ]
            }));
            let bounds = Bounds::new(
                self.bounds.origin + point(px(left * scale), px(top * scale)),
                size_of(right - left, bottom - top, scale),
            );
            crate::shader(SMOKE)
                .uniforms(uniforms)
                .paint_at(bounds, window);
        }
    }

    fn place(&self) -> Placement {
        Placement::at(self.bounds.origin, self.scale)
    }

    /// Draws the collected shapes.
    fn paint(&mut self, window: &mut Window) {
        let place = self.place();
        for ((_, opacity), shapes) in std::mem::take(&mut self.shapes) {
            let color = alpha(self.ink, f32::from(opacity) / 255.);
            shapes.build().fill(place, color, window);
        }
    }

    /// A piece with its top left corner, or its centre, at the pose.
    fn piece(&mut self, piece: &Piece, pose: Pose, centred: bool, opacity: f32) {
        let &Layout { cell, radius, .. } = self.layout;
        let from = if centred { -piece.side / 2. } else { 0. };
        let mut square = |inset: f32, radius: f32, hole| {
            let side = piece.side - inset * 2.;
            let rect = [from + inset, from + inset, side, side];
            self.rounded(pose, rect, radius, hole, opacity);
        };
        if piece.eye {
            // A ring and a core with concentric corners.
            square(0., cell * 2., false);
            square(cell, cell, true);
            square(cell * 2., radius, false);
        } else {
            square(0., radius, false);
        }
    }

    /// Adds a rounded rectangle. A hole runs the other way around, which cuts it out of the shape
    /// it is in.
    fn rounded(&mut self, pose: Pose, rect: [f32; 4], radius: f32, hole: bool, opacity: f32) {
        let [x, y, w, h] = rect;
        let r = radius.min(w / 2.).min(h / 2.).max(0.);
        // From a corner to the control points of the cubic closest to a quarter of a circle.
        let c = r * 0.447_715_24;
        let (right, bottom) = (x + w, y + h);
        // The end of each side, then the corner after it.
        let corners = [
            [
                [right - r, y],
                [right - c, y],
                [right, y + c],
                [right, y + r],
            ],
            [
                [right, bottom - r],
                [right, bottom - c],
                [right - c, bottom],
                [right - r, bottom],
            ],
            [
                [x + r, bottom],
                [x + c, bottom],
                [x, bottom - c],
                [x, bottom - r],
            ],
            [[x, y + r], [x, y + c], [x + c, y], [x + r, y]],
        ];
        let map = |[px, py]: [f32; 2]| pose.map([if hole { x + right - px } else { px }, py]);
        let opacity = (opacity.clamp(0., 1.) * 255.).round() as u8;
        let shapes = self.shapes.entry((self.layer, opacity)).or_default();
        let [sx, sy] = map([x + r, y]);
        let mut path = std::mem::take(shapes).move_to(sx, sy);
        for [end, a, b, to] in corners {
            let [ex, ey] = map(end);
            path = path.line_to(ex, ey).cubic_to(map(a), map(b), map(to));
        }
        *shapes = path.close();
    }
}

fn size_of(width: f32, height: f32, scale: f32) -> gpui::Size<Pixels> {
    size(px(width * scale), px(height * scale))
}

/// Soft discs of one color over each other: `x`, `y`, radius and opacity each.
const SMOKE: &str = "
fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let ink = uniforms[0];
    var clear = 1.0;
    for (var i = 0; i < i32(uniforms[1].x); i++) {
        let puff = uniforms[2 + i];
        let d = distance(p, puff.xy) / puff.z;
        clear *= 1.0 - max(1.0 - d, 0.0) * puff.w * ink.a;
    }
    return vec4<f32>(ink.rgb, 1.0) * (1.0 - clear);
}";

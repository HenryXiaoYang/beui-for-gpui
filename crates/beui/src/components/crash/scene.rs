//! Drawing in the units of an SVG `viewBox`, and what the designs have in common.

use crate::{
    motion::{self, Ease, keyframes},
    prelude::*,
    text::paint_line,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use beui_enhance::without_font_smoothing;
use gpui::{Background, FontWeight, linear_color_stop, linear_gradient};

/// The stages are 400 by 280 units.
pub(super) const W: f32 = 400.;
pub(super) const H: f32 = 280.;
/// The size of every miniature.
pub(super) const MINI: [f32; 2] = [88., 48.];
/// The miniature's replay starts once the ticket's figures are in.
pub(super) const REPLAY: Transition = Transition::tween(0.6, Ease::OUT);
pub(super) const REPLAY_DELAY: f32 = 0.3;
/// A burst spreads from the crash.
pub(super) const BURST_SECONDS: f32 = 0.45;
/// The parachute drifts down slowly.
const CHUTE_SECONDS: f32 = 2.2;

/// A place on the stage to draw from: moved, turned and sized like nested SVG groups.
#[derive(Clone, Copy)]
pub(super) struct Pen {
    origin: gpui::Point<Pixels>,
    scale: f32,
    rotate: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Anchor {
    Middle,
    End,
}

/// A text on the stage.
pub(super) struct Label {
    pub text: String,
    pub at: [f32; 2],
    pub anchor: Anchor,
    /// Whether `at` is the middle of the letters' height instead of their baseline.
    pub level: bool,
    pub weight: FontWeight,
    pub color: Hsla,
}

impl From<Placement> for Pen {
    fn from(place: Placement) -> Self {
        Self {
            origin: place.origin,
            scale: place.scale,
            rotate: place.rotate,
        }
    }
}

impl Pen {
    /// Moves the origin.
    pub(super) fn at(self, x: f32, y: f32) -> Self {
        let (sin, cos) = self.rotate.to_radians().sin_cos();
        let (x, y) = (x * self.scale, y * self.scale);
        Self {
            origin: self.origin + point(px(x * cos - y * sin), px(x * sin + y * cos)),
            ..self
        }
    }

    pub(super) fn turned(self, degrees: f32) -> Self {
        Self {
            rotate: self.rotate + degrees,
            ..self
        }
    }

    pub(super) fn sized(self, factor: f32) -> Self {
        Self {
            scale: self.scale * factor,
            ..self
        }
    }

    /// Turns and sizes around a point.
    pub(super) fn around(self, [x, y]: [f32; 2], degrees: f32, factor: f32) -> Self {
        self.at(x, y).turned(degrees).sized(factor).at(-x, -y)
    }

    fn placement(self) -> Placement {
        Placement::at(self.origin, self.scale).rotated(self.rotate)
    }

    pub(super) fn fill(self, path: &SvgPath, color: impl Into<Background>, window: &mut Window) {
        path.fill(self.placement(), color, window);
    }

    pub(super) fn stroke(
        self,
        path: &SvgPath,
        stroke: Stroke,
        color: impl Into<Background>,
        window: &mut Window,
    ) {
        path.stroke(stroke, self.placement(), color, window);
    }

    /// A stroke whose width is in pixels, however large the drawing is.
    pub(super) fn hairline(
        self,
        path: &SvgPath,
        mut stroke: Stroke,
        color: Hsla,
        window: &mut Window,
    ) {
        stroke.width /= self.scale;
        self.stroke(path, stroke, color, window);
    }

    /// Writes a label in 10px type, or larger on a stage wider than its units.
    pub(super) fn write(self, label: Label, window: &mut Window) {
        let size = (10. * self.scale).max(10.);
        let mut style = window.text_style();
        style.font_size = px(size).into();
        style.line_height = px(0.).into();
        style.font_weight = label.weight;
        style.color = label.color;
        let shaped = text(label.text).tabular().shape(&style, window);
        let from = self.at(label.at[0], label.at[1]).origin;
        let down = if label.level { 0.32 * size } else { 0. };
        for line in shaped.wrap(None, None) {
            let back = match label.anchor {
                Anchor::Middle => line.width / 2.,
                Anchor::End => line.width,
            };
            let origin = from + point(px(-back), px(down));
            without_font_smoothing(|| paint_line(&shaped, &line, origin, &style, window));
        }
    }
}

/// A sheet over the whole stage, `width` units wide. Sheets that fade cost a render pass each.
pub(super) fn sheet(
    width: f32,
    opacity: f32,
    paint: impl FnOnce(Pen, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let canvas = drawing(move |bounds, window, cx| {
        // Browsers put the corner of a picture on a device pixel.
        let zoom = window.scale_factor();
        let pen = Pen {
            origin: bounds.origin.map(|at| (at * zoom).round() / zoom),
            scale: bounds.size.width / px(width),
            rotate: 0.,
        };
        paint(pen, window, cx);
    });
    let canvas = div().cover().child(canvas.size_full());
    if opacity >= 1. {
        canvas.into_any_element()
    } else {
        let opacity = opacity.max(0.);
        effect(canvas.size_full())
            .opacity(opacity)
            .into_any_element()
    }
}

/// A miniature's own sheet.
pub(super) fn miniature(paint: impl FnOnce(Pen, &mut Window, &mut App) + 'static) -> AnyElement {
    let [width, height] = MINI;
    div()
        .relative()
        .w(px(width))
        .h(px(height))
        .child(sheet(width, 1., paint))
        .into_any_element()
}

pub(super) fn line(from: [f32; 2], to: [f32; 2]) -> SvgPath {
    SvgPath::builder()
        .move_to(from[0], from[1])
        .line_to(to[0], to[1])
        .build()
}

pub(super) fn polyline(points: impl IntoIterator<Item = [f32; 2]>) -> SvgPath {
    let mut path = SvgPath::builder();
    for (nth, [x, y]) in points.into_iter().enumerate() {
        path = if nth == 0 {
            path.move_to(x, y)
        } else {
            path.line_to(x, y)
        };
    }
    path.build()
}

pub(super) fn ellipse([x, y]: [f32; 2], rx: f32, ry: f32) -> SvgPath {
    SvgPath::builder()
        .move_to(x + rx, y)
        .arc_to(rx, ry, false, true, [x - rx, y])
        .arc_to(rx, ry, false, true, [x + rx, y])
        .close()
        .build()
}

pub(super) fn circle(at: [f32; 2], radius: f32) -> SvgPath {
    ellipse(at, radius, radius)
}

pub(super) fn rect([x, y]: [f32; 2], width: f32, height: f32, radius: f32) -> SvgPath {
    let r = radius.min(width / 2.).min(height / 2.);
    let (right, bottom) = (x + width, y + height);
    if r <= 0. {
        return SvgPath::builder()
            .move_to(x, y)
            .line_to(right, y)
            .line_to(right, bottom)
            .line_to(x, bottom)
            .close()
            .build();
    }
    SvgPath::builder()
        .move_to(x + r, y)
        .line_to(right - r, y)
        .arc_to(r, r, false, true, [right, y + r])
        .line_to(right, bottom - r)
        .arc_to(r, r, false, true, [right - r, bottom])
        .line_to(x + r, bottom)
        .arc_to(r, r, false, true, [x, bottom - r])
        .line_to(x, y + r)
        .arc_to(r, r, false, true, [x + r, y])
        .close()
        .build()
}

/// `color` that is clear at the fraction `from` of a path's width and full at `to`.
pub(super) fn fade_in(color: Hsla, from: f32, to: f32) -> Background {
    linear_gradient(
        90.,
        linear_color_stop(alpha(color, 0.), from),
        linear_color_stop(color, to),
    )
}

/// Wraps scenery that streams past into a loop `span` long.
pub(super) fn wrap(value: f64, span: f64) -> f32 {
    value.rem_euclid(span) as f32
}

/// JavaScript's `Number(value.toPrecision(12))`, which drops the noise of adding fractions.
pub(super) fn clean(value: f64) -> f64 {
    format!("{value:.11e}").parse().unwrap_or(value)
}

/// A step of 1, 2 or 5 times a power of ten, at least `min`.
pub(super) fn nice_at_least(min: f64) -> f64 {
    let power = 10f64.powf(min.log10().floor());
    let unit = [1., 2., 5., 10.]
        .into_iter()
        .find(|unit| unit * power >= min)
        .unwrap_or(10.);
    clean(unit * power)
}

/// Keyframes as the browser itself plays them, such as those of an opacity: eased once from end to
/// end, where `motion` eases each step.
pub(super) fn browser_frames(frames: &[f32], times: &[f32], ease: Ease, t: f32) -> f32 {
    keyframes(frames, times, Ease::LINEAR, ease.at(t.clamp(0., 1.)))
}

/// How far down its fall a parachute is.
#[derive(Clone, Copy)]
pub(super) struct Fall {
    pub y: f32,
    pub rotate: f32,
    pub opacity: f32,
}

/// Follows a parachute that opened when this was first called with `id`.
pub(super) fn fall(
    id: impl Into<ElementId>,
    [from, to]: [f32; 2],
    swing: [f32; 5],
    window: &mut Window,
    cx: &mut App,
) -> Fall {
    let seconds = motion::elapsed(id, (), Some(CHUTE_SECONDS), window, cx);
    let t = (seconds / CHUTE_SECONDS).min(1.);
    Fall {
        y: from + (to - from) * Ease::OUT.at(t),
        rotate: keyframes(&swing, &[], Ease::IN_OUT, t),
        opacity: browser_frames(&[0., 1., 1., 0.], &[0., 0.08, 0.7, 1.], Ease::CSS_OUT, t),
    }
}

/// The parachute that opens at a cash out: a scalloped canopy, three lines and the player. Its own
/// `size` grows as it opens. It swings around its middle: `motion` replaces the origin at the top of
/// the canopy that beUI asks for.
pub(super) fn parachute(pen: Pen, fall: Fall, size: f32, color: Hsla, window: &mut Window) {
    let pen = pen
        .at(0., fall.y)
        .around([0., CHUTE_CENTER], fall.rotate, size);
    canopy(pen, color, window);
}

/// The middle of the parachute, which is 11 units above its lines' top and 13.5 below.
pub(super) const CHUTE_CENTER: f32 = 1.25;

pub(super) fn canopy(pen: Pen, color: Hsla, window: &mut Window) {
    let canopy = "M-9,0Q-9,-11 0,-11Q9,-11 9,0Q6,-3 3,0Q0,-3 -3,0Q-6,-3 -9,0Z";
    pen.fill(&SvgPath::parse(canopy), color, window);
    let lines = SvgPath::parse("M-9,0L0,10M0,0L0,10M9,0L0,10");
    pen.stroke(&lines, Stroke::new(0.75), alpha(color, 0.6), window);
    pen.fill(&circle([0., 11.5], 2.), color, window);
}

/// A piece thrown out by the crash.
pub(super) struct Shred {
    pub from: [f32; 2],
    pub to: [f32; 2],
    pub spin: f32,
}

/// The burst of a crash: a ring that grows to `radius`, and pieces of `path`, whose middle is
/// `center`.
pub(super) struct Burst {
    pub seconds: f32,
    pub from: f32,
    pub radius: f32,
    pub path: &'static str,
    pub center: [f32; 2],
    pub shreds: Vec<Shred>,
    pub color: Hsla,
}

impl Burst {
    pub(super) fn paint(self, pen: Pen, window: &mut Window) {
        let t = Ease::OUT.at((self.seconds / BURST_SECONDS).min(1.));
        if t >= 1. {
            return;
        }
        let radius = self.from + (self.radius - self.from) * t;
        let ring = circle([0., 0.], radius);
        let color = alpha(self.color, 0.7 * (1. - t));
        pen.hairline(&ring, Stroke::new(2.), color, window);
        let path = SvgPath::parse(self.path);
        for shred in &self.shreds {
            let [x, y] = std::array::from_fn(|i| shred.from[i] + (shred.to[i] - shred.from[i]) * t);
            let pen = pen.at(x, y).around(self.center, shred.spin * t, 1.);
            pen.fill(&path, alpha(self.color, 1. - t), window);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_are_round_numbers() {
        assert_eq!(nice_at_least(0.3), 0.5);
        assert_eq!(nice_at_least(0.2), 0.2);
        assert_eq!(nice_at_least(2.0001), 5.);
        assert_eq!(nice_at_least(70.), 100.);
        assert_eq!(clean(0.1 + 0.2), 0.3);
    }

    #[test]
    fn pens_nest_like_groups() {
        let pen = Pen {
            origin: point(px(10.), px(20.)),
            scale: 2.,
            rotate: 0.,
        };
        // Turning around a point leaves it where it is.
        let turned = pen.around([3., 4.], 90., 5.).at(3., 4.).origin;
        let still = pen.at(3., 4.).origin;
        assert!((turned.x - still.x).abs() < px(1e-3));
        assert!((turned.y - still.y).abs() < px(1e-3));
        let below = pen.turned(90.).at(1., 0.).origin;
        assert!((below.x - px(10.)).abs() < px(1e-3) && (below.y - px(22.)).abs() < px(1e-3));
    }
}

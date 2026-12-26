//! The marks, from beUI's `paint.ts`. Dots of one opacity are filled as one path, so there are a
//! few dozen paths for thousands of dots.

use super::simulation::{Particle, Simulation, noise};
use crate::{
    prelude::*,
    shared::xy::label_stride,
    text::paint_line,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use beui_enhance::without_font_smoothing;
use gpui::{FillOptions, FillRule, Path, PathBuilder, PathStyle, Point};
use std::{
    f32::consts::{FRAC_PI_4, FRAC_PI_8},
    rc::Rc,
};

/// Opacity steps per color.
const SHADES: usize = 12;
/// How many layers of light add up. Squares in one layer cover each other instead.
const GLOWS: usize = 4;
const NICE_YEAR_STEPS: [usize; 7] = [1, 2, 5, 10, 20, 50, 100];
const LABEL: f32 = 11.;
/// The top of the em box, as a part of its height, for the mono font.
const EM_ASCENT: f32 = 1020. / 1320.;

/// Dots that share a color, by their opacity.
struct Shades(Vec<Option<PathBuilder>>);

impl Shades {
    fn path(&mut self, shade: usize) -> &mut PathBuilder {
        if self.0.len() <= shade {
            self.0.resize_with(shade + 1, || None);
        }
        self.0[shade].get_or_insert_with(|| {
            PathBuilder::fill().with_style(PathStyle::Fill(FillOptions {
                fill_rule: FillRule::NonZero,
            }))
        })
    }

    fn build(self, color: Hsla, steps: f32) -> impl Iterator<Item = (Path, Hsla)> {
        let shades = self.0.into_iter().enumerate();
        shades.filter_map(move |(shade, path)| {
            Some((path?.build().ok()?, color.opacity(shade as f32 / steps)))
        })
    }
}

fn square(path: &mut PathBuilder, center: Point<Pixels>, r: f32) {
    let at = |x: f32, y: f32| center + point(px(x), px(y));
    path.move_to(at(-r, -r));
    path.line_to(at(r, -r));
    path.line_to(at(r, r));
    path.line_to(at(-r, r));
    path.close();
}

fn circle(path: &mut PathBuilder, center: Point<Pixels>, r: f32) {
    let at = |angle: f32, r: f32| {
        let (sin, cos) = angle.sin_cos();
        center + point(px(r * cos), px(r * sin))
    };
    path.move_to(at(0., r));
    let reach = r / FRAC_PI_8.cos();
    for step in 0..8 {
        let from = step as f32 * FRAC_PI_4;
        path.curve_to(at(from + FRAC_PI_4, r), at(from + FRAC_PI_8, reach));
    }
    path.close();
}

pub(super) struct Ink {
    pub text: Hsla,
    pub selected: Hsla,
    /// Whether light adds up where the stream is dense, so the thick of it glows on dark themes.
    pub glows: bool,
}

/// The dots' paths, where they were made for, and their colors.
pub(super) type Painted = (Point<Pixels>, [Hsla; 2], Rc<Vec<(Path, Hsla)>>);

/// Everything beUI paints on its canvas. `years` are the first and the last.
/// `painted` is what this made the last time, unless the dots have moved since.
pub(super) fn canvas(
    sim: &Simulation,
    origin: Point<Pixels>,
    painted: &mut Option<Painted>,
    ink: Ink,
    timeline_base: f32,
    years: (i32, i32),
) -> AnyElement {
    let colors = [ink.text, ink.selected];
    let paths = match painted {
        Some((at, known, paths)) if (*at, *known) == (origin, colors) => paths.clone(),
        _ => {
            let paths = Rc::new(dots(sim, origin, colors));
            *painted = Some((origin, colors, paths.clone()));
            paths
        }
    };
    let dots = drawing(move |_, window, _| {
        for (path, color) in paths.iter() {
            window.paint_path(path.clone(), *color);
        }
    });
    let light = |dot: &Particle| dot.travel * dot.heat;
    let glows = ink.glows && sim.dots.iter().any(|dot| light(dot) >= 0.05);
    let mut layers: Vec<Vec<([f32; 2], f32, f32)>> = Vec::new();
    if glows {
        layers.resize(GLOWS, Vec::new());
        let lit = sim.dots.iter().filter(|dot| light(dot) >= 0.05);
        for (i, dot) in lit.enumerate() {
            layers[i % GLOWS].push((dot.center(), dot.r * 1.5, light(dot) * 0.4));
        }
    }
    let layers = layers.into_iter().map(|squares| {
        let light = drawing(move |bounds, window, _| {
            // The most light is 0.4, so these steps are finer than the dots' own.
            const STEPS: f32 = 60.;
            let mut shades = Shades(Vec::new());
            for ([x, y], r, light) in squares {
                let shade = (light * STEPS).round() as usize;
                square(shades.path(shade), bounds.origin + point(px(x), px(y)), r);
            }
            for (path, color) in shades.build(ink.selected, STEPS) {
                window.paint_path(path, color);
            }
        });
        effect(light.cover()).blend(crate::BlendMode::PlusLighter)
    });
    let (axis, brush, brush_alpha) = (sim.axis, sim.brush, sim.brush_alpha);
    let marks = div()
        .cover()
        .overflow_hidden()
        .child(dots.cover())
        .children(layers)
        .child(
            drawing(move |bounds, window, _| {
                if axis > 0.01 {
                    timeline(bounds, axis, ink.text, timeline_base, years, window);
                }
                if brush_alpha > 0.01 {
                    let [width, height] = [bounds.size.width, bounds.size.height].map(f32::from);
                    let edges = [
                        brush.left.max(0.75),
                        brush.top.max(0.75),
                        brush.right.min(width - 0.75),
                        height - 0.75,
                    ];
                    let at = Placement::at(bounds.origin, 1.);
                    brush_box(edges, width, ink.text.opacity(brush_alpha), at, window);
                }
            })
            .cover(),
        );
    if glows {
        // The light adds to the canvas alone, not to the page behind it.
        effect(marks).clip().into_any_element()
    } else {
        marks.into_any_element()
    }
}

fn dots(sim: &Simulation, origin: Point<Pixels>, colors: [Hsla; 2]) -> Vec<(Path, Hsla)> {
    let mut paths = [Shades(Vec::new()), Shades(Vec::new())];
    for (i, dot) in sim.dots.iter().enumerate() {
        let [x, y] = dot.center();
        if y < -4. {
            continue;
        }
        let base = 0.5 - 0.32 * sim.dim;
        let plain = (base + (0.92 - base) * dot.lit) * (1. - dot.heat);
        // Two tones keep the loose dots lively; they even out once the timeline has landed.
        let loose = if sim.away && dot.streams() {
            dot.travel
        } else {
            1.
        };
        let dull = noise(i as f64 + 0.5) < 0.35;
        let tone = if dull { 1. - 0.42 * loose } else { 1. };
        let center = origin + point(px(x), px(y));
        for (paths, alpha) in paths.iter_mut().zip([plain, dot.heat * tone]) {
            let shade = (alpha * SHADES as f32).round() as usize;
            if shade == 0 {
                continue;
            }
            let path = paths.path(shade);
            if dot.r < 1.1 {
                square(path, center, dot.r);
            } else {
                circle(path, center, dot.r);
            }
        }
    }
    let colored = paths.into_iter().zip(colors);
    let paths = colored.flat_map(|(paths, color)| paths.build(color, SHADES as f32));
    paths.collect()
}

/// The line under the years, and their labels.
fn timeline(
    bounds: gpui::Bounds<Pixels>,
    shown: f32,
    color: Hsla,
    base: f32,
    (first, last): (i32, i32),
    window: &mut Window,
) {
    let width = f32::from(bounds.size.width);
    let line = SvgPath::builder()
        .move_to(0., base + 1.5)
        .line_to(width, base + 1.5)
        .build();
    let at = Placement::at(bounds.origin, 1.);
    line.stroke(Stroke::new(1.), at, color.opacity(shown * 0.12), window);

    let count = (last - first) as usize + 1;
    let stride = label_stride(count, width, 44.);
    let every = NICE_YEAR_STEPS
        .into_iter()
        .find(|step| *step >= stride)
        .unwrap_or(stride);
    let mut style = window.text_style();
    style.font_family = crate::font::MONO.into();
    style.font_size = px(LABEL).into();
    style.color = color.opacity(shown * 0.6);
    for (i, year) in (first..=last).enumerate() {
        if count > every && !(year.unsigned_abs() as usize).is_multiple_of(every) {
            continue;
        }
        let label = text(year.to_string()).shape(&style, window);
        let Some(line) = label.wrap(None, None).first().copied() else {
            continue;
        };
        let half = line.width / 2.;
        let x = (i as f32 + 0.5) * width / count as f32;
        let x = x.max(half).min(width - half) - half;
        let origin = bounds.origin + point(px(x), px(base + 6. + LABEL * EM_ASCENT));
        without_font_smoothing(|| paint_line(&label, &line, origin, &style, window));
    }
}

/// The selection: a tint, brackets at the corners, and a grip on each side to show that the edges
/// move.
fn brush_box(
    [left, top, right, bottom]: [f32; 4],
    width: f32,
    color: Hsla,
    at: Placement,
    window: &mut Window,
) {
    SvgPath::builder()
        .move_to(left, top)
        .line_to(right, top)
        .line_to(right, bottom)
        .line_to(left, bottom)
        .close()
        .build()
        .fill(at, color.opacity(0.04), window);
    let arm = ((right - left) / 2.).min((bottom - top) / 2.).min(8.);
    let mut corners = SvgPath::builder();
    for (x, sx) in [(left, 1.), (right, -1.)] {
        for (y, sy) in [(top, 1.), (bottom, -1.)] {
            corners = corners
                .move_to(x + arm * sx, y)
                .line_to(x, y)
                .line_to(x, y + arm * sy);
        }
    }
    let color = color.opacity(0.75);
    corners.build().stroke(Stroke::new(1.5), at, color, window);
    let grip = (bottom - top - arm * 2. - 6.).min(18.);
    if grip >= 6. && right - left > 10. {
        let middle = (top + bottom) / 2.;
        let mut grips = SvgPath::builder();
        for x in [left.max(1.5), right.min(width - 1.5)] {
            grips = grips
                .move_to(x, middle - grip / 2.)
                .line_to(x, middle + grip / 2.);
        }
        grips.build().stroke(Stroke::round(3.), at, color, window);
    }
}

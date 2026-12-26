//! Pills that run into each other like drops: beUI's `Liquid`. It blurs them together and keeps
//! what stays dense enough, with an SVG filter there and in a single shader here.

use crate::{prelude::*, vector::drawing};
use gpui::Rgba;

/// A pill as tall as the surface.
#[derive(Clone, Copy)]
pub(super) struct Blob {
    pub x: f32,
    pub width: f32,
}

/// The standard deviation of the blur.
const BLUR: f32 = 8.;
/// How sharply the filter cuts the blur off.
const CONTRAST: f32 = 22.;
/// How far outside of the surface something can show.
const REACH: f32 = 16.;

/// The most blobs whose spans fit on the shader's stack.
const MOST: usize = 8;

const SHADER: &str = "
fn erf(x: vec2<f32>) -> vec2<f32> {
    let a = abs(x);
    let r = 1.0 + (0.278393 + (0.230389 + (0.000972 + 0.078108 * a) * a) * a) * a;
    let r2 = r * r;
    return sign(x) * (1.0 - 1.0 / (r2 * r2));
}

// The union of the blobs under a Gaussian: exact along each row, and sampled over the rows.
fn blurred(p: vec2<f32>) -> f32 {
    let count = i32(uniforms[0].x);
    let sigma = uniforms[0].y;
    let radius = uniforms[3].z * 0.5;
    let low = max(-3.0 * sigma, -p.y);
    let high = min(3.0 * sigma, 2.0 * radius - p.y);
    if high <= low { return 0.0; }
    let step = (high - low) / 24.0;
    var sum = 0.0;
    for (var row = 0; row < 24; row++) {
        let dy = low + (f32(row) + 0.5) * step;
        let y = p.y + dy - radius;
        let end = radius - sqrt(max(radius * radius - y * y, 0.0));
        var spans: array<vec2<f32>, 8>;
        for (var i = 0; i < count; i++) {
            let at = uniforms[4 + i];
            let span = vec2<f32>(at.x + end, at.x + at.y - end);
            var slot = i;
            while slot > 0 && spans[slot - 1].x > span.x {
                spans[slot] = spans[slot - 1];
                slot--;
            }
            spans[slot] = span;
        }
        var across = 0.0;
        var covered = -1e6;
        for (var i = 0; i < count; i++) {
            let left = max(spans[i].x, covered);
            if spans[i].y > left {
                let edges = erf((vec2<f32>(spans[i].y, left) - p.x) / (sigma * 1.41421356));
                across += (edges.x - edges.y) * 0.5;
                covered = spans[i].y;
            }
        }
        sum += across * exp(-0.5 * dy * dy / (sigma * sigma));
    }
    return sum * step / (sigma * 2.50662827);
}

fn dense(blur: f32) -> f32 {
    return clamp(blur * uniforms[0].z + uniforms[0].w, 0.0, 1.0);
}

fn solid(blur: f32) -> f32 {
    return clamp(dense(blur) * 60.0 - 29.5, 0.0, 1.0);
}

fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let q = p - uniforms[3].y;
    let here = blurred(q);
    let shape = dense(here);
    if shape <= 0.0 { return vec4<f32>(0.0); }
    let fill = uniforms[1];
    let edge = uniforms[2];
    var color = vec4<f32>(fill.rgb * fill.a, fill.a) * shape;
    let inset = uniforms[3].x;
    // The blur can't change by more than this over the width of the edge.
    if solid(here - inset * 0.8 / uniforms[0].y) < 1.0 {
        let across = blurred(q + vec2<f32>(0.5, 0.0)) - blurred(q - vec2<f32>(0.5, 0.0));
        let down = blurred(q + vec2<f32>(0.0, 0.5)) - blurred(q - vec2<f32>(0.0, 0.5));
        // The least of the square around it, which is what an SVG erosion leaves.
        let least = here - (abs(across) + abs(down)) * inset;
        let line = vec4<f32>(edge.rgb * edge.a, edge.a) * solid(here) * (1.0 - solid(least));
        color = line + color * (1.0 - line.a);
    }
    return color;
}";

/// Draws `blobs` as one liquid surface with a hairline around it. Covers its parent.
pub(super) fn liquid(blobs: Vec<Blob>, fill: Hsla, edge: Hsla) -> impl IntoElement {
    debug_assert!(blobs.len() <= MOST);
    drawing(move |bounds, window, _| {
        let color = |color: Hsla| {
            let color = Rgba::from(color);
            [color.r, color.g, color.b, color.a]
        };
        let intercept = ((0.5 - CONTRAST * 5. / 12.) * 100.).round() / 100.;
        let count = blobs.len().min(MOST);
        let mut uniforms = vec![
            [count as f32, BLUR, CONTRAST, intercept],
            color(fill),
            color(alpha(edge, 0.08)),
            [1., REACH, bounds.size.height.into(), 0.],
        ];
        uniforms.extend(
            blobs[..count]
                .iter()
                .map(|blob| [blob.x, blob.width, 0., 0.]),
        );
        crate::shader(SHADER)
            .uniforms(uniforms)
            .paint_at(bounds.dilate(px(REACH)), window);
    })
    .cover()
}

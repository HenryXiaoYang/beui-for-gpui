//! The gradients and the checkerboard, which GPUI has no backgrounds for.

use super::convert::Rgba;
use crate::prelude::*;
use crate::shader;
use gpui::{Bounds, Div};

/// What a surface is filled with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Fill {
    /// White to the color rightwards, and to black downwards.
    Area,
    /// Every hue rightwards.
    Hue,
    /// From nothing to the color rightwards, over a checkerboard.
    Ramp,
    /// The color over a checkerboard.
    Flat,
    /// The same in a circle, whose corners show the checkerboard.
    Chip,
}

/// A rounded box with a hairline inside its edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Surface {
    pub fill: Fill,
    pub color: [f32; 4],
    pub radius: f32,
    /// How much larger it is drawn than it was laid out, which stretches its hairline and checks.
    pub scale: [f32; 2],
    /// Covers the fill.
    pub cover: [f32; 4],
    pub opacity: f32,
    pub hairline: bool,
}

const SHADER: &str = "
fn rounded(p: vec2<f32>, half_size: vec2<f32>, radius: f32) -> f32 {
    let d = abs(p) - half_size + radius;
    return length(max(d, vec2<f32>(0.0))) + min(max(d.x, d.y), 0.0) - radius;
}

fn coverage(distance: f32) -> f32 { return clamp(0.5 - distance / px, 0.0, 1.0); }

fn hues(x: f32) -> vec3<f32> {
    let red = vec3<f32>(1.0, 0.0, 0.0);
    let yellow = vec3<f32>(1.0, 1.0, 0.0);
    let green = vec3<f32>(0.0, 1.0, 0.0);
    let cyan = vec3<f32>(0.0, 1.0, 1.0);
    let blue = vec3<f32>(0.0, 0.0, 1.0);
    let magenta = vec3<f32>(1.0, 0.0, 1.0);
    if x < 0.17 { return mix(red, yellow, x / 0.17); }
    if x < 0.33 { return mix(yellow, green, (x - 0.17) / 0.16); }
    if x < 0.5 { return mix(green, cyan, (x - 0.33) / 0.17); }
    if x < 0.67 { return mix(cyan, blue, (x - 0.5) / 0.17); }
    if x < 0.83 { return mix(blue, magenta, (x - 0.67) / 0.16); }
    return mix(magenta, red, (x - 0.83) / 0.17);
}

fn pixel(at: vec2<f32>, outer: vec2<f32>) -> vec4<f32> {
    // Drawn with a margin, for edges between pixels.
    let margin = uniforms[3].z;
    let p = at - margin;
    let size = outer - 2.0 * margin;
    let color = uniforms[0];
    let cover = uniforms[1];
    let fill = i32(uniforms[2].x + 0.5);
    let radius = min(uniforms[2].y, min(size.x, size.y) * 0.5);
    let hairline = uniforms[2].z * 0.1;
    let opacity = uniforms[2].w;
    let scale = uniforms[3].xy;
    let t = clamp(p / size, vec2<f32>(0.0), vec2<f32>(1.0));
    let centered = p - size * 0.5;

    let cell = vec2<i32>(floor(p / scale / 4.0));
    let light = vec3<f32>(250.0) / 255.0;
    let dark = vec3<f32>(212.0, 212.0, 216.0) / 255.0;
    let checks = select(light, dark, ((cell.x + cell.y) & 1) == 1);

    // The hairline is a pixel wide before scaling.
    let inner = rounded(centered, size * 0.5 - scale, max(radius - 1.0, 0.0));
    var line = 1.0 - coverage(inner);
    var paint: vec3<f32>;
    switch fill {
        case 0: { paint = mix(vec3<f32>(1.0), color.rgb, t.x) * (1.0 - t.y); }
        case 1: { paint = hues(t.x); }
        case 2: { paint = mix(checks, color.rgb, t.x * color.a); }
        case 3: { paint = mix(checks, color.rgb, color.a); }
        default: {
            let local = centered / scale;
            let from_center = max(length(local), 1e-4);
            // How fast the distance grows per pixel on screen.
            let slope = length(local / from_center / scale);
            let edge = from_center - size.x / scale.x * 0.5;
            let inside = coverage(edge / slope);
            paint = mix(checks, color.rgb, color.a * inside);
            line = inside * (1.0 - coverage((edge + 1.0) / slope));
        }
    }
    paint = mix(paint, cover.rgb, cover.a);
    paint *= 1.0 - hairline * line;
    let alpha = coverage(rounded(centered, size * 0.5, radius)) * opacity;
    return vec4<f32>(paint * alpha, alpha);
}";

impl Surface {
    pub(super) fn new(fill: Fill, color: Rgba, radius: f32) -> Self {
        Self {
            fill,
            color: color.unit(),
            radius,
            scale: [1.; 2],
            cover: [0.; 4],
            opacity: 1.,
            hairline: true,
        }
    }

    fn uniforms(self, margin: f32) -> [[f32; 4]; 4] {
        let hairline = if self.hairline { 1. } else { 0. };
        [
            self.color,
            self.cover,
            [self.fill as u8 as f32, self.radius, hairline, self.opacity],
            [self.scale[0], self.scale[1], margin, 0.],
        ]
    }

    pub(super) fn paint(self, bounds: Bounds<Pixels>, window: &mut Window) {
        shader(SHADER)
            .uniforms(self.uniforms(1.))
            .paint_at(bounds.dilate(px(1.)), window);
    }

    /// Fills its positioned ancestor. An opaque color needs no shader.
    pub(super) fn cover(self) -> Div {
        let layer = div().cover();
        let [r, g, b, a] = self.color;
        if self.fill == Fill::Flat && a >= 1. {
            return layer
                .rounded(px(self.radius))
                .bg(gpui::Rgba { r, g, b, a })
                .when(self.hairline, |this| {
                    this.border_1().border_color(alpha(gpui::black(), 0.1))
                });
        }
        layer.child(shader(SHADER).uniforms(self.uniforms(0.)).size_full())
    }
}

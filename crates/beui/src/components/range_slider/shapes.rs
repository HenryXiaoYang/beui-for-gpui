//! Rounded boxes at fractions of a pixel, drawn together in one pass.

use gpui::{Bounds, Hsla, Pixels, Rgba, Window};

/// A box with circular corners, in pixels from the top left of what it is painted on.
#[derive(Clone, Copy)]
pub(super) struct Shape {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    radius: f32,
    stretch: f32,
    color: Hsla,
    within: Option<[f32; 4]>,
}

pub(super) fn shape(x: f32, y: f32, width: f32, height: f32, color: Hsla) -> Shape {
    Shape {
        x,
        y,
        width,
        height,
        radius: width.min(height) / 2.,
        stretch: 1.,
        color,
        within: None,
    }
}

impl Shape {
    /// Corner radius. As round as possible by default.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius.min(self.width / 2.).min(self.height / 2.);
        self
    }

    /// Scales the height around the middle, corners included: CSS `scaleY`.
    pub fn stretch(mut self, scale: f32) -> Self {
        self.stretch = scale.max(0.001);
        self
    }

    /// Shows only what is inside this `x, y, width, height`, which has the same corner radius.
    pub fn within(mut self, clip: [f32; 4]) -> Self {
        self.within = Some(clip);
        self
    }
}

const SHADER: &str = "
fn coverage(p: vec2<f32>, at: vec4<f32>, radius: f32, stretch: f32) -> f32 {
    let half_size = at.zw * 0.5;
    let scale = vec2<f32>(1.0, stretch);
    let q = abs(p - at.xy - half_size) / scale - half_size + radius;
    let out = max(q, vec2<f32>(0.0));
    let away = length(out);
    let normal = select(select(vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 0.0), q.x > q.y),
        out / max(away, 0.0001), away > 0.0001);
    let d = away + min(max(q.x, q.y), 0.0) - radius;
    return clamp(0.5 - d / (length(normal / scale) * px), 0.0, 1.0);
}

fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    var color = vec4<f32>(0.0);
    for (var i = 0; i < i32(uniforms[0].x); i++) {
        let look = uniforms[2 + i * 4];
        let ink = uniforms[3 + i * 4];
        var amount = coverage(p, uniforms[1 + i * 4], look.x, look.y);
        if look.z > 0.5 { amount = min(amount, coverage(p, uniforms[4 + i * 4], look.x, 1.0)); }
        let layer = vec4<f32>(ink.rgb * ink.a, ink.a) * amount;
        color = layer + color * (1.0 - layer.a);
    }
    return color;
}";

/// How many shapes fit a shader's uniforms.
const BATCH: usize = 49;

/// Paints `shapes` over each other, the last on top. Only what is inside `bounds` shows.
pub(super) fn paint(bounds: Bounds<Pixels>, shapes: &[Shape], window: &mut Window) {
    // The antialiasing would give a box without a size a faint outline.
    let shapes: Vec<_> = shapes.iter().filter(|s| s.width > 0.).collect();
    for shapes in shapes.chunks(BATCH) {
        let mut uniforms = vec![[shapes.len() as f32, 0., 0., 0.]];
        for shape in shapes {
            let color = Rgba::from(shape.color);
            uniforms.extend([
                [shape.x, shape.y, shape.width, shape.height],
                [
                    shape.radius,
                    shape.stretch,
                    f32::from(u8::from(shape.within.is_some())),
                    0.,
                ],
                [color.r, color.g, color.b, color.a],
                shape.within.unwrap_or_default(),
            ]);
        }
        crate::shader(SHADER)
            .uniforms(uniforms)
            .paint_at(bounds, window);
    }
}

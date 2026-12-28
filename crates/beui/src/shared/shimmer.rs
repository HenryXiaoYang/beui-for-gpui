//! beUI's text shimmer, and the CSS gradients it clips to text.

use crate::{Effect, ShaderElement, prelude::*, shader, text::Text};
use gpui::Rgba;

/// CSS `linear-gradient`. Each stop is a color and where it is along the gradient, from 0 to 1.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Gradient {
    pub degrees: f32,
    pub stops: Vec<(Hsla, f32)>,
    /// How many times wider than its element one tile is.
    pub tile: f32,
    /// How far right the tiles are moved, in widths of the element.
    pub shift: f32,
}

// Mixes in Oklab, as CSS does when one of the colors isn't written the old way. beUI's aren't.
const GRADIENT: &str = "
fn decoded(v: vec3<f32>) -> vec3<f32> {
    return select(pow((v + 0.055) / 1.055, vec3<f32>(2.4)), v / 12.92, v <= vec3<f32>(0.04045));
}

fn encoded(v: vec3<f32>) -> vec3<f32> {
    let c = clamp(v, vec3<f32>(0.0), vec3<f32>(1.0));
    return select(1.055 * pow(c, vec3<f32>(1.0 / 2.4)) - 0.055, 12.92 * c, c <= vec3<f32>(0.0031308));
}

fn oklab(color: vec4<f32>) -> vec4<f32> {
    let c = decoded(color.rgb);
    let lms = pow(vec3<f32>(
        dot(c, vec3<f32>(0.41222146, 0.53633255, 0.051445995)),
        dot(c, vec3<f32>(0.2119035, 0.6806995, 0.10739696)),
        dot(c, vec3<f32>(0.08830246, 0.28171885, 0.6299787)),
    ), vec3<f32>(1.0 / 3.0));
    return vec4<f32>(
        dot(lms, vec3<f32>(0.21045426, 0.7936178, -0.004072047)),
        dot(lms, vec3<f32>(1.9779985, -2.4285922, 0.4505937)),
        dot(lms, vec3<f32>(0.025904037, 0.78277177, -0.80867577)),
        1.0,
    ) * color.a;
}

fn srgb(mixed: vec4<f32>) -> vec4<f32> {
    let lab = mixed.xyz / max(mixed.w, 0.00001);
    let root = vec3<f32>(
        dot(lab, vec3<f32>(1.0, 0.39633778, 0.21580376)),
        dot(lab, vec3<f32>(1.0, -0.105561346, -0.06385417)),
        dot(lab, vec3<f32>(1.0, -0.08948418, -1.2914855)),
    );
    let lms = root * root * root;
    return vec4<f32>(encoded(vec3<f32>(
        dot(lms, vec3<f32>(4.0767417, -3.3077116, 0.23096994)),
        dot(lms, vec3<f32>(-1.268438, 2.6097574, -0.34131938)),
        dot(lms, vec3<f32>(-0.0041960863, -0.7034186, 1.7076147)),
    )), 1.0) * mixed.w;
}

fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let direction = uniforms[0].xy;
    let tile = vec2<f32>(size.x * uniforms[0].z, size.y);
    let moved = p.x - uniforms[0].w * size.x;
    let at = vec2<f32>(moved - floor(moved / tile.x) * tile.x, p.y) - tile * 0.5;
    let t = dot(at, direction) / dot(tile, abs(direction)) + 0.5;
    let count = i32(uniforms[1].x + 0.5);
    if t < uniforms[3].x { return srgb(oklab(uniforms[2])); }
    for (var i = 1; i < count; i++) {
        let end = uniforms[3 + i * 2].x;
        if t < end {
            let start = uniforms[1 + i * 2].x;
            let before = oklab(uniforms[i * 2]);
            let after = oklab(uniforms[2 + i * 2]);
            return srgb(mix(before, after, (t - start) / max(end - start, 0.00001)));
        }
    }
    return srgb(oklab(uniforms[count * 2]));
}
";

impl Gradient {
    pub(crate) fn element(&self) -> ShaderElement {
        let (sin, cos) = self.degrees.to_radians().sin_cos();
        let mut uniforms = vec![
            [sin, -cos, self.tile, self.shift],
            [self.stops.len() as f32, 0., 0., 0.],
        ];
        let mut last = f32::MIN;
        for (color, at) in &self.stops {
            let color = Rgba::from(*color);
            // A stop never comes before the one it follows.
            last = at.max(last);
            uniforms.push([color.r, color.g, color.b, color.a]);
            uniforms.push([last, 0., 0., 0.]);
        }
        shader(GRADIENT).uniforms(uniforms)
    }

    /// `text`, which may be wrapped, filled with this gradient: `background-clip: text`. It takes
    /// the text twice, for the size and for the shape.
    pub(crate) fn clip_to(&self, text: impl Fn() -> Text) -> Effect {
        let filled = div()
            .relative()
            .child(div().invisible().child(text()))
            .child(self.element().cover());
        // The box was rounded to whole pixels, and must not wrap the text that made it.
        let shape = div()
            .size_full()
            .text_color(gpui::black())
            .child(div().mr(px(-0.5)).child(text()));
        effect(filled).mask(shape)
    }
}

/// What a shimmer draws besides its moving highlight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shimmer {
    /// The whole text, in the muted color.
    Text,
    /// Nothing, to lie over text that is drawn in pieces.
    Highlight,
}

impl Shimmer {
    /// The gradient `elapsed` seconds into sweeps of `duration`, or at rest without one.
    pub(crate) fn gradient(self, elapsed: Option<(f64, f32)>, cx: &App) -> Gradient {
        let theme = cx.theme();
        let base = match self {
            Self::Text => theme.muted_foreground,
            Self::Highlight => gpui::transparent_black(),
        };
        Gradient {
            degrees: 110.,
            stops: vec![(base, 0.3), (theme.foreground, 0.5), (base, 0.7)],
            tile: 2.,
            shift: elapsed.map_or(0., |(elapsed, duration)| {
                -2. + 4. * (elapsed / f64::from(duration.max(1e-3))).fract() as f32
            }),
        }
    }

    /// Fills `text` with a highlight that sweeps over it once every `duration` seconds, for as
    /// long as it is drawn with this id. It stands still with reduced motion,
    /// and unless it is [`in_sight`](crate::in_sight::in_sight).
    pub(crate) fn fill(
        self,
        id: impl Into<ElementId>,
        duration: f32,
        text: impl Fn() -> Text,
        window: &mut Window,
        cx: &mut App,
    ) -> Effect {
        let elapsed = (!motion::reduced_motion(cx))
            .then(|| motion::elapsed_exact(id, (), Some(0.), window, cx));
        let elapsed = elapsed.map(|elapsed| (elapsed, duration));
        self.gradient(elapsed, cx).clip_to(text)
    }
}

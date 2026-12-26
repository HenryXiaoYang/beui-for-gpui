//! CSS `box-shadow` and Tailwind's rings.

use gpui::{
    App, Bounds, Corners, Hsla, IntoElement, Pixels, RenderOnce, Rgba, Styled as _, Window, point,
    px, quad, size,
};

/// One shadow of a CSS `box-shadow` list, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    /// How far it is moved to the right.
    pub x: f32,
    /// How far it is moved down.
    pub y: f32,
    /// The CSS blur radius, which is twice the Gaussian's standard deviation.
    pub blur: f32,
    /// How much larger than the box it is on every side.
    pub spread: f32,
    /// Its color. One that is fully transparent isn't drawn at all.
    pub color: Hsla,
    /// Whether it falls inside the box.
    pub inset: bool,
}

/// One entry of a `box-shadow` in the order CSS has them, for [`box_shadow`]. In pixels.
pub fn shadow(x: f32, y: f32, blur: f32, spread: f32, color: impl Into<Hsla>) -> Shadow {
    Shadow {
        x,
        y,
        blur,
        spread,
        color: color.into(),
        inset: false,
    }
}

/// Tailwind's `ring-*`: a sharp outline around the element.
pub fn ring(width: f32, color: impl Into<Hsla>) -> Shadow {
    shadow(0., 0., 0., width, color)
}

impl Shadow {
    /// Has it fall inside the box, like CSS `inset`.
    pub fn inset(mut self) -> Self {
        self.inset = true;
        self
    }
}

/// The focus ring browsers draw on elements that a stylesheet gives none. Put it in the element,
/// which must be positioned, when [`focus_visible`](crate::interaction::focus_visible) says so.
/// `offset` is the CSS `outline-offset`: browsers have 0 for buttons, whatever their border, and 1
/// for links.
pub fn browser_ring(radii: impl Into<Corners<Pixels>>, offset: f32) -> impl IntoElement {
    let radii = radii.into();
    gpui::canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            // The blue one lies across the edge, with a white line outside it.
            for (grow, width, color) in [
                (2., 1., gpui::white()),
                (1., 2., gpui::rgb(0x005fcc).into()),
            ] {
                let grown = bounds.dilate(px(offset + grow));
                window.paint_quad(quad(
                    grown,
                    radii
                        .map(|radius| *radius + px(grow))
                        .clamp_radii_for_quad_size(grown.size),
                    gpui::Background::default(),
                    px(width),
                    color,
                    gpui::BorderStyle::Solid,
                ));
            }
        },
    )
    .absolute()
    .inset_0()
}

/// Draws a CSS `box-shadow` for its parent, which must be positioned (`relative()`). Put it first
/// among the children, and give it the parent's corner radii and border width.
///
/// GPUI's own `shadow` also paints underneath the element, where it shows through anything
/// translucent, and doesn't grow the corners by the spread. Use that one only behind an opaque
/// element. A parent with `overflow_hidden()` clips this; wrap it in one that isn't.
pub fn box_shadow(
    radii: impl Into<Corners<Pixels>>,
    shadows: impl IntoIterator<Item = Shadow>,
) -> BoxShadows {
    BoxShadows {
        radii: radii.into(),
        border: 0.,
        shadows: shadows.into_iter().filter(|s| s.color.a > 0.).collect(),
    }
}

/// The shadows of a box, from [`box_shadow`].
#[derive(IntoElement)]
pub struct BoxShadows {
    radii: Corners<Pixels>,
    border: f32,
    shadows: Vec<Shadow>,
}

impl BoxShadows {
    /// The parent's border width, since children are positioned inside the border.
    pub fn border(mut self, width: f32) -> Self {
        self.border = width;
        self
    }
}

/// The most shadows that fit a shader's uniforms.
const MAX: usize = 60;

const SHADER: &str = "
fn corner(p: vec2<f32>, r: vec4<f32>) -> f32 {
    let row = select(r.xy, r.wz, p.y > 0.0);
    return select(row.x, row.y, p.x > 0.0);
}

fn distance_to(p: vec2<f32>, half_size: vec2<f32>, radii: vec4<f32>) -> f32 {
    let r = corner(p, radii);
    let d = abs(p) - half_size + r;
    return length(max(d, vec2<f32>(0.0))) + min(max(d.x, d.y), 0.0) - r;
}

fn erf(x: vec2<f32>) -> vec2<f32> {
    let a = abs(x);
    let r = 1.0 + (0.278393 + (0.230389 + (0.000972 + 0.078108 * a) * a) * a) * a;
    let r2 = r * r;
    return sign(x) * (1.0 - 1.0 / (r2 * r2));
}

// A rounded box under a Gaussian: exact across, and sampled down.
fn blurred(p: vec2<f32>, half_size: vec2<f32>, radii: vec4<f32>, sigma: f32) -> f32 {
    if sigma < 0.1 { return clamp(0.5 - distance_to(p, half_size, radii) / px, 0.0, 1.0); }
    let low = max(-3.0 * sigma, p.y - half_size.y);
    let high = min(3.0 * sigma, p.y + half_size.y);
    if high <= low { return 0.0; }
    let step = (high - low) / 24.0;
    var sum = 0.0;
    for (var i = 0; i < 24; i++) {
        let dy = low + (f32(i) + 0.5) * step;
        let y = p.y - dy;
        let r = corner(vec2<f32>(p.x, y), radii);
        let into = max(abs(y) - half_size.y + r, 0.0);
        let reach = half_size.x - r + sqrt(max(r * r - into * into, 0.0));
        let across = erf((vec2<f32>(p.x + reach, p.x - reach)) / (sigma * 1.41421356)) * 0.5;
        sum += (across.x - across.y) * exp(-0.5 * dy * dy / (sigma * sigma));
    }
    return sum * step / (sigma * 2.50662827);
}

fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let half_size = uniforms[0].zw * 0.5;
    let q = p - uniforms[0].xy - half_size;
    let radii = uniforms[1];
    let inside = clamp(0.5 - distance_to(q, half_size, radii) / px, 0.0, 1.0);
    var color = vec4<f32>(0.0);
    for (var i = i32(uniforms[2].x) - 1; i >= 0; i--) {
        let at = uniforms[3 + i * 3];
        let ink = uniforms[4 + i * 3];
        let inset = uniforms[5 + i * 3].x > 0.5;
        let spread = select(at.w, -at.w, inset);
        // CSS keeps sharp corners sharp when it spreads them.
        let grown = select(max(radii + spread, vec4<f32>(0.0)), vec4<f32>(0.0), radii <= vec4<f32>(0.0));
        let shape = max(half_size + spread, vec2<f32>(0.0));
        var amount = blurred(q - at.xy, shape, min(grown, vec4<f32>(min(shape.x, shape.y))), at.z * 0.5);
        amount = select(amount * (1.0 - inside), (1.0 - amount) * inside, inset);
        let layer = vec4<f32>(ink.rgb * ink.a, ink.a) * amount;
        color = layer + color * (1.0 - layer.a);
    }
    return color;
}";

impl RenderOnce for BoxShadows {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        use crate::style::TailwindExt as _;
        let Self {
            radii,
            border,
            shadows,
        } = self;
        crate::vector::drawing(move |bounds, window, _| {
            let bounds = bounds.dilate(px(border));
            let radii = radii.clamp_radii_for_quad_size(bounds.size);
            let is_ring =
                |s: &Shadow| !s.inset && s.spread > 0. && (s.x, s.y, s.blur) == (0., 0., 0.);
            // Rings are plain borders, which every renderer can draw. The first shadow is on top.
            let soft: Vec<Shadow> = shadows.iter().filter(|s| !is_ring(s)).copied().collect();
            paint_soft(bounds, radii, &soft, window);
            for ring in shadows.iter().rev().filter(|s| is_ring(s)) {
                let grow = |radius: Pixels| {
                    if radius > px(0.) {
                        radius + px(ring.spread)
                    } else {
                        radius
                    }
                };
                window.paint_quad(quad(
                    bounds.dilate(px(ring.spread)),
                    radii.map(|radius| grow(*radius)),
                    gpui::transparent_black(),
                    px(ring.spread),
                    ring.color,
                    gpui::BorderStyle::Solid,
                ));
            }
        })
        .cover()
    }
}

fn paint_soft(
    bounds: Bounds<Pixels>,
    radii: Corners<Pixels>,
    shadows: &[Shadow],
    window: &mut Window,
) {
    let shadows = &shadows[..shadows.len().min(MAX)];
    if shadows.is_empty() {
        return;
    }
    let reach = shadows
        .iter()
        .filter(|s| !s.inset)
        .map(|s| s.blur * 1.5 + s.spread.max(0.) + s.x.abs().max(s.y.abs()) + 1.)
        .fold(0., f32::max)
        .ceil();
    let canvas = Bounds::new(
        bounds.origin - point(px(reach), px(reach)),
        bounds.size + size(px(reach * 2.), px(reach * 2.)),
    );
    let mut uniforms = vec![
        [
            reach,
            reach,
            bounds.size.width.into(),
            bounds.size.height.into(),
        ],
        [
            radii.top_left.into(),
            radii.top_right.into(),
            radii.bottom_right.into(),
            radii.bottom_left.into(),
        ],
        [shadows.len() as f32, 0., 0., 0.],
    ];
    for shadow in shadows {
        let color = Rgba::from(shadow.color);
        uniforms.push([shadow.x, shadow.y, shadow.blur, shadow.spread]);
        uniforms.push([color.r, color.g, color.b, color.a]);
        uniforms.push([f32::from(u8::from(shadow.inset)), 0., 0., 0.]);
    }
    crate::shader(SHADER)
        .uniforms(uniforms)
        .paint_at(canvas, window);
}

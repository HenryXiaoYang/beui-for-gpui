//! The wave, drawn per pixel. Lengths are in pixels from the top left of the screens, and `offset`
//! is how far ahead of the front a point is.

/// An ellipse's soft edge as a mask. Uniforms: the origin and the ellipse's proportions; the
/// front's radius and the number of stops; the stops as offset and opacity.
pub(super) const EDGE: &str = "
fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let radius = uniforms[1].x;
    let offset = length((p - uniforms[0].xy) / uniforms[0].zw) - radius;
    let last = i32(uniforms[1].y) - 1;
    var alpha = uniforms[2].y;
    for (var i = 1; i <= last; i++) {
        let a = uniforms[1 + i];
        let b = uniforms[2 + i];
        if offset > a.x { alpha = mix(a.y, b.y, clamp((offset - a.x) / (b.x - a.x), 0.0, 1.0)); }
    }
    return vec4<f32>(0.0, 0.0, 0.0, alpha);
}";

/// The swell: pushes the screens along the front, each color by a different distance. Uniforms:
/// the origin and the lens's radii; the distance for red, green and blue.
pub(super) const LENS: &str = "
// Chromium moves by whole device pixels.
fn moved(p: vec2<f32>, by: vec2<f32>) -> vec4<f32> {
    return sample(p + round(by / px) * px);
}

fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let n = (p - uniforms[0].xy) / uniforms[0].zw;
    let d = length(n);
    // The front is at 0.8 of the lens, which is narrow ahead of it and wider behind.
    let u = (d - 0.8) / select(0.17, 0.07, d > 0.8);
    let lift = select(0.0, exp(-u * u), d < 1.0);
    // As a map of bytes says it: 128 is no movement, or nearly.
    let push = (128.0 - 127.0 * n / max(d, 1e-5) * lift) / 255.0 - 0.5;
    let by = uniforms[1].xyz;
    let r = moved(p, push * by.x);
    let g = moved(p, push * by.y);
    let b = moved(p, push * by.z);
    // beUI puts the three colors back together with `screen`.
    return vec4<f32>(r.r, g.g, b.b, 1.0 - (1.0 - r.a) * (1.0 - g.a) * (1.0 - b.a));
}";

/// The color of the wave and the glow it leaves on the edges. Uniforms: the origin and the
/// ellipse's proportions; the front's radius, the time, the direction and the number of colors; the
/// opacity of the color, its core and the glow, and the corner radius of the glow; the corner radius
/// of everything, and the front's radius a frame ago; the colors.
pub(super) const WAVE: &str = "
const TAU: f32 = 6.28318531;
// The color reaches this far past the edges, so that the ripple never pulls in a bare one.
const PAD: f32 = 24.0;

fn over(top: vec4<f32>, below: vec4<f32>) -> vec4<f32> {
    return top + below * (1.0 - top.a);
}

fn ramp(x: f32, a: vec2<f32>, b: vec2<f32>) -> f32 {
    return mix(a.y, b.y, clamp((x - a.x) / (b.x - a.x), 0.0, 1.0));
}

fn offset(p: vec2<f32>) -> f32 {
    return length((p - uniforms[0].xy) / uniforms[0].zw) - uniforms[1].x;
}

// The same for the parts that are a frame late.
fn trailing(p: vec2<f32>) -> f32 {
    return offset(p) + uniforms[1].x - uniforms[3].y;
}

// The colors in a loop, at a phase from 0 to 1.
fn palette(phase: f32) -> vec4<f32> {
    let count = i32(uniforms[1].w);
    let at = fract(phase) * f32(count);
    let first = i32(at) % count;
    let color = mix(uniforms[4 + first], uniforms[4 + (first + 1) % count], fract(at));
    return vec4<f32>(color.rgb * color.a, color.a);
}

// The clockwise angle from the top around the origin, from 0 to 1.
fn turn(p: vec2<f32>) -> f32 {
    return fract(atan2(p.x, -p.y) / TAU + 1.0);
}

// Slow noise that repeats, from a picture whose pixels are 8 pixels wide.
fn ripple(p: vec2<f32>) -> vec2<f32> {
    let slid = vec2<f32>(70.0, 40.0) * uniforms[1].y;
    let q = (p + PAD + slid - floor(slid / 1024.0) * 1024.0) / 8.0;
    if any(q > vec2<f32>(256.0)) { return vec2<f32>(0.0); }
    let at = (q - 0.5) * TAU / 128.0;
    return 18.0 * vec2<f32>(
        0.6 * sin(at.x + at.y + 1.3) + 0.4 * sin(2.0 * at.x - at.y + 4.1),
        0.6 * sin(at.x - at.y + 2.2) + 0.4 * sin(at.x + 2.0 * at.y + 0.7),
    );
}

fn band(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let padded = size + PAD * 2.0;
    let q = p + PAD;
    if any(q < vec2<f32>(0.0)) || any(q > padded) { return vec4<f32>(0.0); }
    let d = offset(p);
    let time = uniforms[1].y;
    // The color flows along the front as it travels.
    var phase = turn(p - uniforms[0].xy) - time * 40.0 / 360.0;
    let flow = fract(time * 0.09);
    if uniforms[1].z == 0.0 { phase = q.x / padded.x + flow; }
    if uniforms[1].z == 2.0 { phase = q.y / padded.y + flow; }
    var color = palette(phase);
    // Tints just ahead of the front and deep in its tail.
    let t = trailing(p);
    let ahead = 0.55 * min(ramp(t, vec2<f32>(8.0, 0.0), vec2<f32>(32.0, 1.0)), ramp(t, vec2<f32>(32.0, 1.0), vec2<f32>(84.0, 0.0)));
    let behind = 0.5 * min(ramp(t, vec2<f32>(-160.0, 0.0), vec2<f32>(-84.0, 1.0)), ramp(t, vec2<f32>(-84.0, 1.0), vec2<f32>(-24.0, 0.0)));
    color = over(vec4<f32>(vec3<f32>(255.0, 122.0, 182.0) / 255.0, 1.0) * ahead, color);
    color = over(vec4<f32>(vec3<f32>(90.0, 190.0, 255.0) / 255.0, 1.0) * behind, color);
    // A soft lead ahead and a long tail behind.
    var alpha = ramp(d, vec2<f32>(-280.0, 0.0), vec2<f32>(-201.6, 0.14));
    if d > -201.6 { alpha = ramp(d, vec2<f32>(-201.6, 0.14), vec2<f32>(-117.6, 0.45)); }
    if d > -117.6 { alpha = ramp(d, vec2<f32>(-117.6, 0.45), vec2<f32>(-39.2, 0.84)); }
    if d > -39.2 { alpha = ramp(d, vec2<f32>(-39.2, 0.84), vec2<f32>(0.0, 0.97)); }
    if d > 0.0 { alpha = ramp(d, vec2<f32>(0.0, 0.97), vec2<f32>(24.2, 0.6)); }
    if d > 24.2 { alpha = ramp(d, vec2<f32>(24.2, 0.6), vec2<f32>(63.8, 0.2)); }
    if d > 63.8 { alpha = ramp(d, vec2<f32>(63.8, 0.2), vec2<f32>(110.0, 0.0)); }
    // Lighter over the middle, so that the content stays readable.
    let out = length((q - padded * 0.5) / (padded * 0.5));
    alpha *= ramp(out, vec2<f32>(0.35, 0.62), vec2<f32>(1.0, 1.0));
    color *= alpha * uniforms[2].x;
    // A bright core right at the front.
    var core = ramp(d, vec2<f32>(-36.0, 0.0), vec2<f32>(-10.0, 0.55));
    if d > -10.0 { core = ramp(d, vec2<f32>(-10.0, 0.55), vec2<f32>(2.0, 0.8)); }
    if d > 2.0 { core = ramp(d, vec2<f32>(2.0, 0.8), vec2<f32>(14.0, 0.0)); }
    return over(vec4<f32>(core * uniforms[2].y), color);
}

fn rounded(p: vec2<f32>, size: vec2<f32>, inset: f32, radius: f32) -> f32 {
    let half_size = size * 0.5 - inset;
    let r = min(max(radius, 0.0), min(half_size.x, half_size.y));
    let d = abs(p - size * 0.5) - half_size + r;
    let distance = length(max(d, vec2<f32>(0.0))) + min(max(d.x, d.y), 0.0) - r;
    return clamp(0.5 - distance / px, 0.0, 1.0);
}

// How thick the glow is around the edge, in lumps that drift.
fn lumps(at: f32) -> f32 {
    var stops = array<vec2<f32>, 8>(
        vec2<f32>(0.0, 0.35), vec2<f32>(0.1, 1.0), vec2<f32>(0.24, 0.5), vec2<f32>(0.41, 1.0),
        vec2<f32>(0.57, 0.3), vec2<f32>(0.73, 1.0), vec2<f32>(0.86, 0.55), vec2<f32>(1.0, 0.35),
    );
    for (var i = 1; i < 8; i++) {
        if at <= stops[i].x { return ramp(at, stops[i - 1], stops[i]); }
    }
    return 0.35;
}

fn edge(p: f32, size: f32) -> f32 {
    let into = min(p, size - p);
    if into < 8.1 { return ramp(into, vec2<f32>(0.0, 1.0), vec2<f32>(8.1, 0.45)); }
    return ramp(into, vec2<f32>(8.1, 0.45), vec2<f32>(18.0, 0.0));
}

fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let time = uniforms[1].y;
    let radius = uniforms[2].w;
    var color = band(p + ripple(p), size);
    // The glow left on the edges, with a hairline.
    let around = turn(p - size * 0.5);
    let to = vec2<f32>(77.0, 0.0);
    let reached = ramp(offset(p), vec2<f32>(27.5, 1.0), to) * uniforms[2].z;
    let glowing = ramp(trailing(p), vec2<f32>(27.5, 1.0), to) * uniforms[2].z;
    let glow = palette(around - time * 55.0 / 360.0);
    let x = edge(p.x, size.x);
    let y = edge(p.y, size.y);
    let shape = rounded(p, size, 0.0, radius);
    let rim = glowing * lumps(fract(around + time * 25.0 / 360.0)) * (x + y - x * y) * shape;
    color = over(glow * rim, color);
    let hair = reached * (shape - rounded(p, size, 1.5, radius - 1.5));
    color = over(over(vec4<f32>(0.6), glow) * hair, color);
    return color * rounded(p, size, 0.0, uniforms[3].x);
}";

/// Light gathering at the origin: three rings of color that fade out. Uniforms: the colors in the
/// middle, further out, and before it is clear.
pub(super) const GATHER: &str = "
fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let away = distance(p, size * 0.5);
    let at = away / (size.x * 0.5 * 1.41421356);
    let a = vec4<f32>(uniforms[0].rgb * uniforms[0].a, uniforms[0].a);
    let b = vec4<f32>(uniforms[1].rgb * uniforms[1].a, uniforms[1].a);
    let c = vec4<f32>(uniforms[2].rgb * uniforms[2].a, uniforms[2].a);
    var color = mix(a, b, clamp(at / 0.22, 0.0, 1.0));
    if at > 0.22 { color = mix(b, c, clamp((at - 0.22) / 0.2, 0.0, 1.0)); }
    if at > 0.42 { color = mix(c, vec4<f32>(0.0), clamp((at - 0.42) / 0.28, 0.0, 1.0)); }
    return color * clamp(0.5 - (away - size.x * 0.5) / px, 0.0, 1.0);
}";

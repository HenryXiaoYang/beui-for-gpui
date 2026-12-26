// From Paper Shaders 0.0.77, https://github.com/paper-design/shaders
// Copyright 2026 Paper. Licensed under the Apache License 2.0, see LICENSE and NOTICE.
// Changed: translated from GLSL to WGSL for beUI for GPUI.

// What the shaders share. Each of them defines `shade`.

const PI = 3.14159265358979323846;
const TWO_PI = 6.28318530718;

// GLSL's `gl_FragCoord` and `u_resolution`: device pixels from the bottom left.
var<private> frag_coord: vec2<f32>;
var<private> resolution: vec2<f32>;

fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    resolution = size / px;
    frag_coord = vec2<f32>(p.x, size.y - p.y) / px;
    return shade();
}

fn u_time() -> f32 { return uniforms[0].x; }
// 0 is none, 1 contain and 2 cover.
fn u_fit() -> f32 { return uniforms[0].y; }
fn u_scale() -> f32 { return uniforms[0].z; }
// In radians.
fn u_rotation() -> f32 { return uniforms[0].w; }
fn u_origin() -> vec2<f32> { return uniforms[1].xy; }
fn u_offset() -> vec2<f32> { return uniforms[1].zw; }
fn u_world() -> vec2<f32> { return uniforms[2].xy; }
fn u_colors_count() -> f32 { return uniforms[2].z; }

fn premultiplied(c: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(c.rgb * c.a, c.a);
}

fn palette(i: i32) -> vec4<f32> {
    return premultiplied(u_colors(i));
}

fn over(color: vec4<f32>, back: vec4<f32>) -> vec4<f32> {
    return color + premultiplied(back) * (1.0 - color.a);
}

fn fix_banding(color: vec4<f32>) -> vec4<f32> {
    let noise = fract(sin(dot(0.014 * frag_coord, vec2<f32>(12.9898, 78.233))) * 43758.5453123) - 0.5;
    return vec4<f32>(color.rgb + noise / 256.0, color.a);
}

// Sizing. In the original this is the vertex shader.

fn box_origin() -> vec2<f32> {
    return vec2<f32>(0.5 - u_origin().x, u_origin().y - 0.5);
}

fn graphic_offset() -> vec2<f32> {
    return vec2<f32>(-u_offset().x, u_offset().y);
}

fn world_box() -> vec2<f32> {
    return max(u_world(), vec2<f32>(1.0)) / px;
}

fn given_box() -> vec2<f32> {
    return select(world_box(), resolution, u_world() == vec2<f32>(0.0));
}

// The box's size, and the width it has without `fit`.
fn box_size(ratio: f32, given: vec2<f32>) -> vec3<f32> {
    let unfitted = ratio * min(given.x / ratio, given.y);
    var width = unfitted;
    if u_fit() == 1.0 {
        width = ratio * min(resolution.x / ratio, resolution.y);
    } else if u_fit() == 2.0 {
        width = ratio * max(resolution.x / ratio, resolution.y);
    }
    return vec3<f32>(width, width / ratio, unfitted);
}

fn centered_uv() -> vec2<f32> {
    return frag_coord / resolution - 0.5;
}

fn object_box_size() -> vec2<f32> {
    return box_size(1.0, given_box()).xy;
}

fn object_uv_at(uv: vec2<f32>, box: vec2<f32>) -> vec2<f32> {
    let scale = resolution / box;
    let placed = uv * scale + box_origin() * (scale - 1.0) + graphic_offset();
    return rotate(placed / u_scale(), u_rotation());
}

fn object_uv() -> vec2<f32> {
    return object_uv_at(centered_uv(), object_box_size());
}

fn responsive_uv() -> vec2<f32> {
    let given = given_box();
    let ratio = given.x / given.y;
    let scale = resolution / box_size(ratio, given).xy;
    var uv = centered_uv() * scale + box_origin() * (scale - 1.0) + graphic_offset();
    uv /= u_scale();
    uv.x *= ratio;
    uv = rotate(uv, u_rotation());
    uv.x /= ratio;
    return uv;
}

fn pattern_box() -> vec3<f32> {
    let given = given_box();
    return box_size(given.x / given.y, given);
}

fn pattern_uv_at(at: vec2<f32>, box: vec3<f32>) -> vec2<f32> {
    let origin = box_origin();
    let scale = resolution / box.xy;
    var uv = at + graphic_offset() / scale + origin - origin / scale;
    uv *= resolution * px;
    if u_fit() > 0.0 {
        uv *= box.z / box.x;
    }
    uv = rotate(uv / u_scale(), u_rotation());
    return uv + origin / scale - origin;
}

fn pattern_uv() -> vec2<f32> {
    return 0.01 * pattern_uv_at(centered_uv(), pattern_box());
}

// Randomness.

fn modulo(x: f32, y: f32) -> f32 {
    return x - y * floor(x / y);
}

fn rotate(uv: vec2<f32>, angle: f32) -> vec2<f32> {
    let c = cos(angle);
    let s = sin(angle);
    return vec2<f32>(c * uv.x - s * uv.y, s * uv.x + c * uv.y);
}

fn hash11(x: f32) -> f32 {
    var p = fract(x * 0.3183099) + 0.1;
    p *= p + 19.19;
    return fract(p * p);
}

fn hash21(x: vec2<f32>) -> f32 {
    var p = fract(x * vec2<f32>(0.3183099, 0.3678794)) + 0.1;
    p += dot(p, p + 19.19);
    return fract(p.x * p.y);
}

fn value_noise(st: vec2<f32>) -> f32 {
    let i = floor(st);
    let f = fract(st);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash21(i), hash21(i + vec2<f32>(1.0, 0.0)), u.x),
        mix(hash21(i + vec2<f32>(0.0, 1.0)), hash21(i + vec2<f32>(1.0, 1.0)), u.x),
        u.y,
    );
}

fn permute(x: vec3<f32>) -> vec3<f32> {
    let y = (x * 34.0 + 1.0) * x;
    return y - 289.0 * floor(y / 289.0);
}

fn snoise(v: vec2<f32>) -> f32 {
    let C = vec4<f32>(0.211324865405187, 0.366025403784439, -0.577350269189626, 0.024390243902439);
    var i = floor(v + dot(v, C.yy));
    let x0 = v - i + dot(i, C.xx);
    let i1 = select(vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 0.0), x0.x > x0.y);
    let x1 = x0 + C.xx - i1;
    let x2 = x0 + C.zz;
    i = i - 289.0 * floor(i / 289.0);
    let p = permute(permute(i.y + vec3<f32>(0.0, i1.y, 1.0)) + i.x + vec3<f32>(0.0, i1.x, 1.0));
    var m = max(0.5 - vec3<f32>(dot(x0, x0), dot(x1, x1), dot(x2, x2)), vec3<f32>(0.0));
    m = m * m;
    m = m * m;
    let x = 2.0 * fract(p * C.www) - 1.0;
    let h = abs(x) - 0.5;
    let a0 = x - floor(x + 0.5);
    m *= 1.79284291400159 - 0.85373472095314 * (a0 * a0 + h * h);
    let g = vec3<f32>(
        a0.x * x0.x + h.x * x0.y,
        a0.y * x1.x + h.y * x1.y,
        a0.z * x2.x + h.z * x2.y,
    );
    return 130.0 * dot(m, g);
}

// The grain that mesh and radial gradients can lay over themselves.
fn grain_overlay(color: vec4<f32>, grain_uv: vec2<f32>, amount: f32) -> vec4<f32> {
    let grain = pow(mix(
        value_noise(rotate(grain_uv, 1.0) + 3.0),
        value_noise(rotate(grain_uv, 2.0) - 1.0),
        0.5,
    ), 1.3) * 2.0 - 1.0;
    let strength = pow(amount * abs(grain), 0.8);
    return vec4<f32>(
        mix(color.rgb, vec3<f32>(step(0.0, grain)), 0.35 * strength),
        clamp(color.a + 0.5 * strength, 0.0, 1.0),
    );
}

// Where `shape` is in the palette, which runs from the last color back to the first at its ends.
fn wrapping_position(shape: f32) -> f32 {
    return (shape - 0.5 / u_colors_count()) * u_colors_count();
}

fn wrapping_palette(shape: f32, steps: f32) -> vec4<f32> {
    let count = i32(u_colors_count());
    let last = u_colors_count() - 1.0;
    let position = wrapping_position(shape);
    if position < 0.0 || position > last {
        let t = select(position + 1.0, position - last, position > last);
        return mix(palette(count - 1), palette(0), round(t * steps) / steps);
    }
    var gradient = palette(0);
    for (var i = 1; i < count; i++) {
        let t = clamp(position - f32(i - 1), 0.0, 1.0);
        gradient = mix(gradient, palette(i), round(t * steps) / steps);
    }
    return gradient;
}

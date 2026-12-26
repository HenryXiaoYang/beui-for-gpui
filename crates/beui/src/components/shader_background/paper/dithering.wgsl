// From Paper Shaders 0.0.77, https://github.com/paper-design/shaders
// Copyright 2026 Paper. Licensed under the Apache License 2.0, see LICENSE and NOTICE.
// Changed: translated from GLSL to WGSL for beUI for GPUI.

const BAYER_2 = array<i32, 4>(0, 2, 3, 1);
const BAYER_4 = array<i32, 16>(0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5);
const BAYER_8 = array<i32, 64>(
    0, 32, 8, 40, 2, 34, 10, 42,
    48, 16, 56, 24, 50, 18, 58, 26,
    12, 44, 4, 36, 14, 46, 6, 38,
    60, 28, 52, 20, 62, 30, 54, 22,
    3, 35, 11, 43, 1, 33, 9, 41,
    51, 19, 59, 27, 49, 17, 57, 25,
    15, 47, 7, 39, 13, 45, 5, 37,
    63, 31, 55, 23, 61, 29, 53, 21,
);

fn bayer_index(uv: vec2<f32>, size: i32) -> i32 {
    let at = min(vec2<i32>(fract(uv / f32(size)) * f32(size)), vec2<i32>(size - 1));
    return at.y * size + at.x;
}

fn shape_at(at: vec2<f32>, t: f32) -> f32 {
    var uv = at;
    if u_shape() < 1.5 {
        // Simplex
        uv *= 0.001;
        let noise = 0.5 * snoise(uv - vec2<f32>(0.0, 0.3 * t)) + 0.5 * snoise(2.0 * uv + vec2<f32>(0.0, 0.32 * t));
        return smoothstep(0.3, 0.9, 0.5 + 0.5 * noise);
    } else if u_shape() < 2.5 {
        // Warp
        uv *= 0.003;
        for (var i = 1.0; i < 6.0; i += 1.0) {
            uv.x += 0.6 / i * cos(i * 2.5 * uv.y + t);
            uv.y += 0.6 / i * cos(i * 1.5 * uv.x + t);
        }
        return smoothstep(0.02, 1.0, 0.15 / max(0.001, abs(sin(t - uv.y - uv.x))));
    } else if u_shape() < 3.5 {
        // Dots
        uv *= 0.05;
        let random = hash11(floor(2.0 * uv.x / TWO_PI) * 10.0);
        let speed = sign(random - 0.5) * pow(0.1 + abs(random), 0.4);
        return pow(abs(sin(uv.x) * cos(uv.y - 5.0 * speed * t)), 6.0);
    } else if u_shape() < 4.5 {
        // Wave
        uv *= 4.0;
        let wave = cos(0.5 * uv.x - 2.0 * t) * sin(1.5 * uv.x + t) * (0.75 + 0.25 * cos(3.0 * t));
        return 1.0 - smoothstep(-1.0, 1.0, uv.y + wave);
    } else if u_shape() < 5.5 {
        // Ripple
        return sin(pow(length(uv), 1.7) * 7.0 - 3.0 * t) * 0.5 + 0.5;
    } else if u_shape() < 6.5 {
        // Swirl
        let l = length(uv);
        let angle = 6.0 * atan2(uv.y, uv.x) + 4.0 * t;
        let offset = 1.0 / pow(max(l, 1e-6), 1.2) + angle / TWO_PI;
        return fract(offset) * smoothstep(0.0, 1.0, pow(l, 1.2));
    }
    // Sphere
    uv *= 2.0;
    let d = 1.0 - pow(length(uv), 2.0);
    let light = normalize(vec3<f32>(cos(1.5 * t), 0.8, sin(1.25 * t)));
    return (0.5 + 0.5 * dot(light, vec3<f32>(uv, sqrt(max(0.0, d))))) * step(0.0, d);
}

fn shade() -> vec4<f32> {
    let size = u_size() / px;
    let cell = (frag_coord - 0.5 * resolution) / size;
    let snapped = (floor(cell) + 0.5) * size;
    let uv = snapped / resolution;
    var shape_uv: vec2<f32>;
    if u_shape() > 3.5 {
        shape_uv = object_uv_at(uv, object_box_size());
    } else {
        let world = world_box();
        shape_uv = pattern_uv_at(uv, box_size(world.x / world.y, given_box())) + 0.5;
    }
    let shape = shape_at(shape_uv, 0.5 * u_time());

    var threshold: f32;
    switch i32(u_pattern()) {
        case 1: { threshold = step(hash21(snapped), shape); }
        case 2: { threshold = f32(BAYER_2[bayer_index(cell, 2)]) / 4.0; }
        case 3: { threshold = f32(BAYER_4[bayer_index(cell, 4)]) / 16.0; }
        default: { threshold = f32(BAYER_8[bayer_index(cell, 8)]) / 64.0; }
    }
    let front = step(0.5, shape + threshold - 0.5);
    return over(premultiplied(u_color_front()) * front, u_color_back());
}

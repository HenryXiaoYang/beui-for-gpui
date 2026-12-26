// From Paper Shaders 0.0.77, https://github.com/paper-design/shaders
// Copyright 2026 Paper. Licensed under the Apache License 2.0, see LICENSE and NOTICE.
// Changed: translated from GLSL to WGSL for beUI for GPUI.

// The original's noise texture as it samples it: at 100 by 100 points, filtered. `NOISE` holds
// them in rows, with 10 bits for red and 11 for green and blue.
fn noise_texture(p: vec2<f32>) -> vec3<f32> {
    let cell = vec2<i32>(floor(p)) + 50;
    let at = ((cell % 100) + 100) % 100;
    let texel = NOISE[at.y][at.x];
    return vec3<f32>(vec3<u32>(texel >> 22u, (texel >> 11u) & 2047u, texel & 2047u))
        / vec3<f32>(1023.0, 2047.0, 2047.0);
}

fn texture_noise(st: vec2<f32>) -> vec3<f32> {
    let i = floor(st);
    let f = fract(st);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(noise_texture(i), noise_texture(i + vec2<f32>(1.0, 0.0)), u.x),
        mix(noise_texture(i + vec2<f32>(0.0, 1.0)), noise_texture(i + vec2<f32>(1.0, 1.0)), u.x),
        u.y,
    );
}

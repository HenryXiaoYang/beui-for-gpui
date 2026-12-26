// From Paper Shaders 0.0.77, https://github.com/paper-design/shaders
// Copyright 2026 Paper. Licensed under the Apache License 2.0, see LICENSE and NOTICE.
// Changed: translated from GLSL to WGSL for beUI for GPUI.

fn hash31(x: vec3<f32>) -> f32 {
    var p = fract(x * 0.3183099) + 0.1;
    p += dot(p, p.yzx + 19.19);
    return fract(p.x * (p.y + p.z));
}

const GRADIENTS = array<vec3<f32>, 12>(
    vec3<f32>(1.0, 1.0, 0.0), vec3<f32>(-1.0, 1.0, 0.0), vec3<f32>(1.0, -1.0, 0.0), vec3<f32>(-1.0, -1.0, 0.0),
    vec3<f32>(1.0, 0.0, 1.0), vec3<f32>(-1.0, 0.0, 1.0), vec3<f32>(1.0, 0.0, -1.0), vec3<f32>(-1.0, 0.0, -1.0),
    vec3<f32>(0.0, 1.0, 1.0), vec3<f32>(0.0, -1.0, 1.0), vec3<f32>(0.0, 1.0, -1.0), vec3<f32>(0.0, -1.0, -1.0),
);

fn slope(i: vec3<f32>, f: vec3<f32>, corner: vec3<f32>) -> f32 {
    return dot(GRADIENTS[i32(hash31(i + corner) * 12.0) % 12], f - corner);
}

fn perlin(at: vec3<f32>, seed: f32) -> f32 {
    let p = at + seed * vec3<f32>(127.1, 311.7, 74.7);
    let i = floor(p);
    let f = fract(p);
    let t = clamp(f * f * f * (f * (f * 6.0 - 15.0) + 10.0), vec3<f32>(0.0), vec3<f32>(1.0));
    let v00 = mix(slope(i, f, vec3<f32>(0.0, 0.0, 0.0)), slope(i, f, vec3<f32>(1.0, 0.0, 0.0)), t.x);
    let v01 = mix(slope(i, f, vec3<f32>(0.0, 0.0, 1.0)), slope(i, f, vec3<f32>(1.0, 0.0, 1.0)), t.x);
    let v10 = mix(slope(i, f, vec3<f32>(0.0, 1.0, 0.0)), slope(i, f, vec3<f32>(1.0, 1.0, 0.0)), t.x);
    let v11 = mix(slope(i, f, vec3<f32>(0.0, 1.0, 1.0)), slope(i, f, vec3<f32>(1.0, 1.0, 1.0)), t.x);
    return mix(mix(v00, v10, t.y), mix(v01, v11, t.y), t.z);
}

// The largest sum of the octaves' amplitudes.
fn max_amplitude(octaves: f32) -> f32 {
    let persistence = clamp(u_persistence() * 0.999, 0.0, 0.999);
    let count = clamp(octaves, 1.0, 8.0);
    if abs(persistence - 1.0) < 0.001 {
        return count;
    }
    return (1.0 - pow(persistence, count)) / max(1e-4, 1.0 - persistence);
}

fn shade() -> vec4<f32> {
    let p = vec3<f32>(0.5 * pattern_uv(), 0.2 * u_time());
    let octaves = floor(u_octave_count());
    var noise = 0.0;
    var amplitude = 1.0;
    var frequency = 10.0;
    for (var i = 0; i < clamp(i32(octaves), 1, 8); i++) {
        noise += perlin(p * frequency, f32(i) * 0.7319) * amplitude;
        amplitude *= u_persistence();
        frequency *= u_lacunarity();
    }

    let largest = max_amplitude(octaves);
    let shape = clamp((noise + largest) / max(1e-4, 2.0 * largest) + (u_proportion() - 0.5), 0.0, 1.0);
    let sharpness = clamp(u_softness(), 0.0, 1.0);
    let aa = 0.5 * max(fwidth(shape), 0.001);
    let front = smoothstep(0.5 - 0.5 * sharpness - aa, 0.5 + 0.5 * sharpness + aa, shape);
    return fix_banding(over(premultiplied(u_color_front()) * front, u_color_back()));
}

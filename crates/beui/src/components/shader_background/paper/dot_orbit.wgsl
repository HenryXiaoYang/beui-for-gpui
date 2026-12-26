// From Paper Shaders 0.0.77, https://github.com/paper-design/shaders
// Copyright 2026 Paper. Licensed under the Apache License 2.0, see LICENSE and NOTICE.
// Changed: translated from GLSL to WGSL for beUI for GPUI.

// The distance to the nearest dot, and what is random about it.
fn nearest_dot(uv: vec2<f32>, time: f32) -> vec3<f32> {
    let cell = floor(uv);
    let f = fract(uv);
    let spreading = 0.25 * clamp(u_spreading(), 0.0, 1.0);
    var found = vec3<f32>(1.0, 0.0, 0.0);
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let tile = vec2<f32>(f32(x), f32(y));
            let random = noise_texture(cell + tile).gb;
            var center = 1e-4 + spreading * cos(time + TWO_PI * random);
            center = rotate(center, noise_texture(random).r + 0.1 * time) + 0.5;
            let distance = length(tile + center - f);
            if distance < found.x {
                found = vec3<f32>(distance, random);
            }
        }
    }
    return found;
}

fn shade() -> vec4<f32> {
    let found = nearest_dot(1.5 * pattern_uv(), u_time() - 10.0) + 1e-4;
    let radius = 0.25 * clamp(u_size(), 0.0, 1.0) - 0.5 * clamp(u_size_range(), 0.0, 1.0) * found.z;
    let edge = fwidth(found.x);
    let inside = 1.0 - smoothstep(radius - edge, radius + edge, found.x);
    let color = wrapping_palette(found.y, max(1.0, u_steps_per_color()));
    return over(color * inside, u_color_back());
}

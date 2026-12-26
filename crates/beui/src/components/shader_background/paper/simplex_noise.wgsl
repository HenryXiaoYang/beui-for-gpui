// From Paper Shaders 0.0.77, https://github.com/paper-design/shaders
// Copyright 2026 Paper. Licensed under the Apache License 2.0, see LICENSE and NOTICE.
// Changed: translated from GLSL to WGSL for beUI for GPUI.

fn stepped(m: f32, steps: f32, softness: f32) -> f32 {
    let start = floor(m * steps) / steps;
    let f = m * steps - floor(m * steps);
    let smoothed = smoothstep(0.5 - softness, min(1.0, 0.5 + softness + steps * fwidth(m)), f);
    return start + smoothed / steps;
}

fn shade() -> vec4<f32> {
    let uv = 0.1 * pattern_uv();
    let t = 0.2 * u_time();
    let noise = 0.5 * snoise(uv - vec2<f32>(0.0, 0.3 * t)) + 0.5 * snoise(2.0 * uv + vec2<f32>(0.0, 0.32 * t));

    let position = wrapping_position(0.5 + 0.5 * noise);
    let steps = max(1.0, u_steps_per_color());
    let softness = 0.5 * u_softness();
    let count = i32(u_colors_count());
    let last = u_colors_count() - 1.0;
    var gradient = palette(0);
    for (var i = 1; i < count; i++) {
        let t = clamp(position - f32(i - 1), 0.0, 1.0);
        gradient = mix(gradient, palette(i), stepped(t, steps, softness));
    }
    let wrapped = stepped(select(position + 1.0, position - last, position > last), steps, softness);
    if position < 0.0 || position > last {
        gradient = mix(palette(count - 1), palette(0), wrapped);
    }
    return fix_banding(gradient);
}

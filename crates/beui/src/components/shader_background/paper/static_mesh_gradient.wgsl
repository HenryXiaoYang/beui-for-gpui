// From Paper Shaders 0.0.77, https://github.com/paper-design/shaders
// Copyright 2026 Paper. Licensed under the Apache License 2.0, see LICENSE and NOTICE.
// Changed: translated from GLSL to WGSL for beUI for GPUI.

fn position(i: i32, t: f32) -> vec2<f32> {
    let a = f32(i) * 0.37;
    let b = 0.6 + modulo(f32(i), 3.0) * 0.3;
    let c = 0.8 + modulo(f32(i + 1), 4.0) * 0.25;
    return 0.5 + 0.5 * vec2<f32>(sin(t * b + a), cos(t * c + a * 1.5));
}

fn shade() -> vec4<f32> {
    var uv = object_uv() + 0.5;
    let grain_uv = uv * 1000.0;
    let mixer_grain = 0.4 * u_grain_mixer() * (value_noise(grain_uv) - 0.5);

    let center = 1.0 - smoothstep(0.0, 1.0, length(uv - 0.5));
    for (var i = 1.0; i <= 2.0; i += 1.0) {
        uv.x += u_wave_x() * center / i * cos(TWO_PI * u_wave_x_shift() + i * 2.0 * smoothstep(0.0, 1.0, uv.y));
        uv.y += u_wave_y() * center / i * cos(TWO_PI * u_wave_y_shift() + i * 2.0 * smoothstep(0.0, 1.0, uv.x));
    }

    let mixing = pow(u_mixing(), 0.7);
    var color = vec4<f32>(0.0);
    var total = 0.0;
    for (var i = 0; i < i32(u_colors_count()); i++) {
        let at = position(i, 25.0 + 0.33 * u_positions()) + mixer_grain;
        let distance = pow(length(uv - at), mix(2.0, 1.0, mixing));
        var weight = 1.0 / (distance + 1e-3);
        weight = pow(weight, mix(mix(0.0, 8.0, clamp(weight, 0.0, 1.0)), 1.0, mixing));
        color += palette(i) * weight;
        total += weight;
    }
    color /= max(1e-4, total);
    return grain_overlay(color, grain_uv, u_grain_overlay());
}

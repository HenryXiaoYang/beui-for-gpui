// From Paper Shaders 0.0.77, https://github.com/paper-design/shaders
// Copyright 2026 Paper. Licensed under the Apache License 2.0, see LICENSE and NOTICE.
// Changed: translated from GLSL to WGSL for beUI for GPUI.

fn shade() -> vec4<f32> {
    let uv = 2.0 * pattern_uv();
    let t = u_time();
    let l = pow(max(length(uv), 1e-6), clamp(u_density(), 0.0, 1.0));
    var turn = (atan2(uv.y, uv.x) - t) / TWO_PI;
    turn += 0.125 * u_noise() * snoise(16.0 * pow(u_noise_frequency(), 3.0) * uv);
    let offset = l + turn - u_distortion() * (sin(4.0 * l - 0.5 * t) * cos(PI + l + 0.5 * t));
    let stripe = fract(offset);
    let shape = 2.0 * abs(stripe - 0.5);

    let inside = 1.0 - clamp(l, 0.0, 1.0);
    let stroke = u_stroke_width();
    var width = 1.0 - clamp(stroke, 0.005 * u_stroke_taper(), 1.0);
    let cap = mix(width, (1.0 - stripe) * (1.0 - step(0.5, stripe)), inside);
    width = mix(width, cap, u_stroke_cap()) * (1.0 - clamp(u_stroke_taper(), 0.0, 1.0) * l);

    let fw = fwidth(offset);
    let sharpen = 4.0 - 3.0 * smoothstep(0.05, 0.4, 2.0 * stroke) * smoothstep(0.05, 0.4, 2.0 * (1.0 - stroke));
    var edge = mix(sharpen * fw, fwidth(shape), clamp(fw, 0.0, 1.0));
    edge = mix(edge, 0.002, u_stroke_cap() * inside) + u_softness();
    let front = smoothstep(width - edge, width + edge, shape);
    return fix_banding(over(premultiplied(u_color_front()) * front, u_color_back()));
}

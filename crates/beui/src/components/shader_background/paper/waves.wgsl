// From Paper Shaders 0.0.77, https://github.com/paper-design/shaders
// Copyright 2026 Paper. Licensed under the Apache License 2.0, see LICENSE and NOTICE.
// Changed: translated from GLSL to WGSL for beUI for GPUI.

fn shade() -> vec4<f32> {
    let uv = 4.0 * pattern_uv();
    let x = uv.x * u_frequency();
    let wave = 0.5 * cos(x * TWO_PI);
    let zigzag = 2.0 * abs(fract(x) - 0.5);
    let irregular = sin(x * 0.25 * TWO_PI) * cos(x * TWO_PI);
    let irregular2 = 0.75 * (sin(x * TWO_PI) + 0.5 * cos(x * 0.5 * TWO_PI));
    var offset = mix(zigzag, wave, smoothstep(0.0, 1.0, u_shape()));
    offset = mix(offset, irregular, smoothstep(1.0, 2.0, u_shape()));
    offset = mix(offset, irregular2, smoothstep(2.0, 3.0, u_shape()));
    offset *= 2.0 * u_amplitude();

    let shape = 0.5 + 0.5 * sin((uv.y + offset) * PI / (0.001 + u_spacing()));
    let aa = 0.0001 + fwidth(shape);
    let middle = 1.0 - clamp(u_proportion(), 0.0, 1.0);
    let e0 = middle - u_softness() - aa;
    let e1 = middle + u_softness() + aa;
    let front = smoothstep(min(e0, e1), max(e0, e1), shape);
    return over(premultiplied(u_color_front()) * front, u_color_back());
}

// From Paper Shaders 0.0.77, https://github.com/paper-design/shaders
// Copyright 2026 Paper. Licensed under the Apache License 2.0, see LICENSE and NOTICE.
// Changed: translated from GLSL to WGSL for beUI for GPUI.

fn noise(x: f32) -> f32 {
    let i = floor(x);
    let f = fract(x);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(noise_texture(vec2<f32>(i, 0.0)).r, noise_texture(vec2<f32>(i + 1.0, 0.0)).r, u);
}

fn shade() -> vec4<f32> {
    let uv = object_uv() + 0.5;
    let t = 0.2 * (u_time() + 2503.4);
    var color = vec4<f32>(0.0);
    var total = 0.0;
    for (var i = 0; i < min(i32(ceil(u_count())), 20); i++) {
        let n = f32(i);
        let fraction = n / 20.0;
        let angle = TWO_PI * fraction;
        let speed = 1.0 - 0.2 * fraction;
        let at = vec2<f32>(noise(angle * 10.0 + n + t * speed), noise(angle * 20.0 + n - t * speed));
        let position = 0.5 + 1e-4 + 0.9 * (at - 0.5);
        let grown = select(1.0, fract(u_count()), n > floor(u_count() - 1.0));

        let distance = clamp(0.5 * length(uv - position), 0.0, 1.0);
        var shape = pow(1.0 - distance, 45.0 - 30.0 * u_size() * grown) * pow(u_size(), 0.2);
        shape = smoothstep(0.0, 1.0, shape);
        color += palette(i % i32(u_colors_count())) * shape;
        total += shape;
    }
    color /= max(total, 1e-4);
    color *= smoothstep(0.4, 0.4 + fwidth(total), total);
    return fix_banding(over(color, u_color_back()));
}

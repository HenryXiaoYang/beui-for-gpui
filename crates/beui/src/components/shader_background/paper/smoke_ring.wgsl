// From Paper Shaders 0.0.77, https://github.com/paper-design/shaders
// Copyright 2026 Paper. Licensed under the Apache License 2.0, see LICENSE and NOTICE.
// Changed: translated from GLSL to WGSL for beUI for GPUI.

fn fbm(p0: vec2<f32>, p1: vec2<f32>) -> vec2<f32> {
    var n0 = p0;
    var n1 = p1;
    var total = vec2<f32>(0.0);
    var amplitude = 0.4;
    for (var i = 0; i < min(i32(u_noise_iterations()), 8); i++) {
        total.x += texture_noise(n0).r * amplitude;
        total.y += texture_noise(n1).r * amplitude;
        n0 *= 1.99;
        n1 *= 1.99;
        amplitude *= 0.65;
    }
    return total;
}

fn noise_at(uv: vec2<f32>, polar: vec2<f32>, t: f32) -> f32 {
    let period = max(abs(u_noise_scale() * TWO_PI), 1e-6);
    let right = vec2<f32>(fract(polar.x / period) * period, polar.y);
    let noise = fbm(polar + 0.03 * t, right + 0.03 * t);
    return mix(noise.y, noise.x, smoothstep(-0.25, 0.25, uv.x));
}

fn shade() -> vec4<f32> {
    let uv = object_uv();
    let t = u_time();
    let cycle = 3.0;
    let period = 2.0 * cycle;
    let time1 = fract((0.1 * t + cycle) / period) * period;
    let time2 = fract(0.1 * t / period) * period;
    let blend = 0.5 + 0.5 * sin(0.1 * t * PI / cycle - 0.5 * PI);

    let angle = atan2(uv.y, uv.x) + 0.001;
    let l = length(uv);
    let radial = 0.5 * l - inverseSqrt(max(1e-4, l));
    let noise = mix(
        noise_at(uv, vec2<f32>(angle, time1 - radial) * u_noise_scale(), t),
        noise_at(uv, vec2<f32>(angle, time2 - radial) * u_noise_scale(), t),
        blend,
    );

    let distance = length(uv * (0.8 + 1.2 * noise));
    let radius = u_radius();
    let thickness = u_thickness();
    let ring = (1.0 - smoothstep(radius, radius + thickness, distance))
        * smoothstep(radius - pow(u_inner_shape(), 3.0) * thickness, radius, distance);

    let last = i32(u_colors_count()) - 1;
    let position = ring * ring * f32(last);
    var gradient = palette(last);
    for (var i = last - 1; i >= 0; i--) {
        gradient = mix(gradient, palette(i), clamp(position - f32(last - i - 1), 0.0, 1.0));
    }
    return fix_banding(over(gradient * ring, u_color_back()));
}

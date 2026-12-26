// From Paper Shaders 0.0.77, https://github.com/paper-design/shaders
// Copyright 2026 Paper. Licensed under the Apache License 2.0, see LICENSE and NOTICE.
// Changed: translated from GLSL to WGSL for beUI for GPUI.

fn rays(uv: vec2<f32>, r: f32, frequency: f32, intensity: f32) -> f32 {
    let a = atan2(uv.y, uv.x);
    let left = pow(texture_noise(vec2<f32>(a * frequency, r)).r, intensity);
    let right = pow(texture_noise(vec2<f32>(fract(a / TWO_PI) * TWO_PI * frequency, r)).r, intensity);
    return mix(right, left, smoothstep(-0.15, 0.15, uv.x));
}

fn shade() -> vec4<f32> {
    let uv = object_uv();
    let t = 0.2 * u_time();
    let radius = length(uv);
    let spots = 6.5 * abs(u_spotty());
    let intensity = 4.0 - 3.0 * clamp(u_intensity(), 0.0, 1.0);
    var density = 6.0 * u_density();
    if u_density() >= 0.5 {
        density += pow(4.5 * (u_density() - 0.5), 4.0);
    }

    let mid_size = 10.0 * abs(u_mid_size());
    let middle = pow(
        pow(u_mid_intensity(), 0.3) * (1.0 - smoothstep(0.02 * mid_size, max(mid_size, 1e-6), 3.0 * radius)),
        5.0,
    );

    var color = vec4<f32>(0.0);
    for (var i = 0; i < i32(u_colors_count()); i++) {
        let n = f32(i);
        let turned = rotate(uv, n + 1.0);
        let r1 = radius * (1.0 + 0.4 * n) - 3.0 * t;
        let r2 = 0.5 * radius * (1.0 + spots) - 2.0 * t;
        let f = mix(1.0, 3.0 + 0.5 * n, hash11(n * 15.0)) * density;
        var ray = rays(turned, r1, 5.0 * f, intensity) * rays(turned, r2, 4.0 * f, intensity);
        ray = clamp(ray + (1.0 + 4.0 * ray) * middle, 0.0, 1.0);
        color += palette(i) * ray * mix(1.0 - color.a, 1.0, u_bloom());
    }
    let bloom = premultiplied(u_color_bloom()).rgb * color.a * u_bloom();
    color = over(vec4<f32>(color.rgb + bloom, color.a), u_color_back());
    return fix_banding(clamp(color, vec4<f32>(0.0), vec4<f32>(1.0)));
}

// From Paper Shaders 0.0.77, https://github.com/paper-design/shaders
// Copyright 2026 Paper. Licensed under the Apache License 2.0, see LICENSE and NOTICE.
// Changed: translated from GLSL to WGSL for beUI for GPUI.

fn neuro(at: vec2<f32>, t: f32) -> f32 {
    var uv = at;
    var sines = vec2<f32>(0.0);
    var total = vec2<f32>(0.0);
    var scale = 8.0;
    for (var j = 0; j < 15; j++) {
        uv = rotate(uv, 1.0);
        sines = rotate(sines, 1.0);
        let layer = uv * scale + f32(j) + sines - t;
        sines += sin(layer);
        total += (0.5 + 0.5 * cos(layer)) / scale;
        scale *= 1.2;
    }
    return total.x + total.y;
}

fn shade() -> vec4<f32> {
    var noise = neuro(0.13 * pattern_uv(), 0.5 * u_time());
    noise = (1.0 + u_brightness()) * noise * noise;
    noise = min(1.4, pow(noise, 0.7 + 6.0 * u_contrast()));

    let front = mix(premultiplied(u_color_mid()), premultiplied(u_color_front()), smoothstep(0.7, 1.4, noise));
    let color = vec4<f32>(front.rgb * noise, clamp(front.a * noise, 0.0, 1.0));
    return fix_banding(over(color, u_color_back()));
}

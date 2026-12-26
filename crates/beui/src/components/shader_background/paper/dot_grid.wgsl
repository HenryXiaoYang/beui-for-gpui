// From Paper Shaders 0.0.77, https://github.com/paper-design/shaders
// Copyright 2026 Paper. Licensed under the Apache License 2.0, see LICENSE and NOTICE.
// Changed: translated from GLSL to WGSL for beUI for GPUI.

fn polygon(p: vec2<f32>, sides: f32, turn: f32) -> f32 {
    let a = atan2(p.x, p.y) + turn;
    let r = TWO_PI / sides;
    return cos(floor(0.5 + a / r) * r - a) * length(p);
}

fn shade() -> vec4<f32> {
    let uv = 100.0 * pattern_uv();
    let u_gap = vec2<f32>(u_gap_x(), u_gap_y());
    let gap = max(abs(u_gap), vec2<f32>(1e-6));
    let cell = floor(uv / gap);
    let random_size = 0.5 + 0.8 * snoise(2.0 * vec2<f32>(cell.x * 100.0, cell.y));
    let random_opacity = 0.5 + 0.7 * snoise(2.0 * cell.yx);
    var p = (fract(uv / gap) + 1e-4 - (0.5 - 1e-3)) * u_gap;

    let size = u_size() * (1.0 - random_size * u_size_range());
    var stroke_width = u_stroke_width() * (1.0 - random_size * u_size_range());
    var distance: f32;
    if u_shape() < 0.5 {
        distance = length(p);
    } else if u_shape() < 1.5 {
        stroke_width *= 1.5;
        distance = polygon(1.5 * p, 4.0, 0.25 * PI);
    } else if u_shape() < 2.5 {
        distance = polygon(1.03 * p, 4.0, 1e-3);
    } else {
        stroke_width *= 1.5;
        p = (p * 2.0 - 1.0) * 0.9;
        p.y = 1.0 - p.y - 0.75 * size;
        distance = polygon(p, 3.0, 1e-3);
    }

    let edge = fwidth(distance);
    let outer = 1.0 - smoothstep(size - edge, size + edge, distance - stroke_width);
    let inner = 1.0 - smoothstep(size - edge, size + edge, distance);
    let opacity = max(0.0, 1.0 - random_opacity * u_opacity_range());
    let stroke = premultiplied(u_color_stroke()) * (outer - inner) * opacity;
    let fill = premultiplied(u_color_fill()) * inner * opacity;
    return over(stroke + fill, u_color_back());
}

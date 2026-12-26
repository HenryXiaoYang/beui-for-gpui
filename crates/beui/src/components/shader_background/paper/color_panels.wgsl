// From Paper Shaders 0.0.77, https://github.com/paper-design/shaders
// Copyright 2026 Paper. Licensed under the Apache License 2.0, see LICENSE and NOTICE.
// Changed: translated from GLSL to WGSL for beUI for GPUI.

const Z_LIMIT = 0.5;

// How much of a panel is here, and how far along it.
fn panel_at(angle: f32, uv: vec2<f32>, inverse_length: f32, aa: f32) -> vec2<f32> {
    let s = sin(angle);
    let c = cos(angle);
    let denominator = s - uv.y * c;
    if abs(denominator) < 0.01 {
        return vec2<f32>(0.0);
    }
    let z = uv.y / denominator;
    if z <= 0.0 || z > Z_LIMIT {
        return vec2<f32>(0.0);
    }
    let z_ratio = z / Z_LIMIT;
    var along = 1.0 - z_ratio;
    let x = uv.x * (c * z + 1.0) * inverse_length;
    let z_offset = z_ratio - 0.5;
    let left = -0.5 + z_offset * u_angle1();
    let right = 0.5 - z_offset * u_angle2();
    let blur = aa + 2.0 * along * u_blur();
    var panel = smoothstep(left - blur, left + 0.25 * blur, x)
        * (1.0 - smoothstep(right - 0.25 * blur, right + blur, x));
    panel *= mix(0.0, panel, smoothstep(0.0, 0.01 / max(u_scale(), 1e-6), along));

    let middle = abs(s);
    if u_edges() > 0.0 {
        along = mix(0.99, along, panel * clamp(along / (0.15 * (1.0 - pow(middle, 0.1))), 0.0, 1.0));
    } else if middle < 0.07 {
        panel *= middle * 15.0;
    }
    return vec2<f32>(panel, along);
}

struct Panels {
    count: i32,
    spread: f32,
    uv: vec2<f32>,
    inverse_length: f32,
    aa: f32,
}

// Draws the panels on one side of the middle over `below`. `side` is 1 or -1.
fn draw_panels(below: vec4<f32>, panels: Panels, time: f32, shift: f32, side: f32) -> vec4<f32> {
    let colors = i32(u_colors_count());
    let unblended = 1.0 - clamp(u_gradient(), 0.0, 1.0);
    var result = below;
    for (var i = panels.count - 1; i >= 0; i--) {
        let density = panels.spread * fract(time + f32(i) / f32(panels.count) + shift);
        let angle = density / u_density();
        if density >= 0.5 || angle >= 0.3 {
            continue;
        }
        let fade_in = clamp((0.5 - density) / 0.1, 0.0, 1.0) * clamp(density / 0.01, 0.0, 1.0)
            * clamp((0.3 - angle) / 0.05, 0.0, 1.0);
        if fade_in < 0.001 {
            continue;
        }
        let panel = panel_at(side * angle * TWO_PI + PI, panels.uv, panels.inverse_length, panels.aa);
        let mask = panel.x * fade_in;
        if select(mask, panel.x, side > 0.0) <= 0.001 {
            continue;
        }
        let along = panel.y;
        let index = select((colors - i % colors) % colors, i % colors, side > 0.0);
        let color = mix(
            palette(index),
            palette((index + 1) % colors),
            max(0.0, smoothstep(0.0, 0.45, along) - unblended),
        );
        let fade = (1.0 - smoothstep(0.97 - 0.97 * u_fade_in(), 1.0, along))
            * smoothstep(-0.2 * (1.0 - u_fade_out()), u_fade_out(), along);
        let blended = color * fade * mask;
        result = blended + result * (1.0 - blended.a);
    }
    return result;
}

fn shade() -> vec4<f32> {
    let t = fract(0.02 * u_time());
    var panels = Panels(12, 1.0, 1.25 * object_uv(), 1.5 / max(u_length(), 0.001), 0.005 / u_scale());
    switch i32(u_colors_count()) {
        case 4: { panels.count = 16; panels.spread = 1.34; }
        case 5: { panels.count = 20; panels.spread = 1.67; }
        case 7: { panels.count = 14; panels.spread = 1.17; }
        default: {}
    }
    let turned = select(0.0, 0.5, t < 0.5);
    var color = draw_panels(vec4<f32>(0.0), panels, t, turned, 1.0);
    color = draw_panels(color, panels, -t, 0.5 - turned, -1.0);
    return fix_banding(over(color, u_color_back()));
}

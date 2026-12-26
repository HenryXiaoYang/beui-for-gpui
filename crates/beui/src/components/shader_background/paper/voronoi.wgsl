// From Paper Shaders 0.0.77, https://github.com/paper-design/shaders
// Copyright 2026 Paper. Licensed under the Apache License 2.0, see LICENSE and NOTICE.
// Changed: translated from GLSL to WGSL for beUI for GPUI.

struct Cell {
    edge: f32,
    center: vec2<f32>,
    random: f32,
}

fn cell_center(random: vec2<f32>, t: f32) -> vec2<f32> {
    return 0.5 + u_distortion() * sin(t + TWO_PI * random);
}

fn cell_at(uv: vec2<f32>, t: f32) -> Cell {
    let i = floor(uv);
    let f = fract(uv);
    var cell = Cell(8.0, vec2<f32>(0.0), 0.0);
    var nearest = vec2<f32>(0.0);
    var distance = 8.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let tile = vec2<f32>(f32(x), f32(y));
            let random = noise_texture(i + tile).gb;
            let r = tile + cell_center(random, t) - f;
            let d = dot(r, r);
            if d < distance {
                distance = d;
                nearest = tile;
                cell.center = r;
                cell.random = random.x;
            }
        }
    }
    for (var y = -2; y <= 2; y++) {
        for (var x = -2; x <= 2; x++) {
            let tile = nearest + vec2<f32>(f32(x), f32(y));
            let r = tile + cell_center(noise_texture(i + tile).gb, t) - f;
            let across = r - cell.center;
            if dot(across, across) > 0.00001 {
                cell.edge = min(cell.edge, dot(0.5 * (cell.center + r), normalize(across)));
            }
        }
    }
    return cell;
}

fn shade() -> vec4<f32> {
    let cell = cell_at(1.25 * pattern_uv(), u_time());
    var color = wrapping_palette(clamp(cell.random, 0.0, 1.0), max(1.0, u_steps_per_color()));

    let glow = premultiplied(u_color_glow());
    let glows = glow.a * pow(length(cell.center * u_glow()), 1.5);
    color = vec4<f32>(mix(color.rgb, glow.rgb, glows), color.a + glows);

    let gap = u_gap();
    let soft = 0.02 / (2.0 * u_scale()) * (1.0 + 0.5 * gap);
    return mix(premultiplied(u_color_gap()), color, smoothstep(gap - soft, gap + soft, cell.edge));
}

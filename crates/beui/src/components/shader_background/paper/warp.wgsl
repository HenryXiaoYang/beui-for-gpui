// From Paper Shaders 0.0.77, https://github.com/paper-design/shaders
// Copyright 2026 Paper. Licensed under the Apache License 2.0, see LICENSE and NOTICE.
// Changed: translated from GLSL to WGSL for beUI for GPUI.

fn shade() -> vec4<f32> {
    var uv = 0.5 * pattern_uv();
    let t = 0.0625 * (u_time() + 118.0);

    let angle = texture_noise(uv + t).g * TWO_PI;
    let reach = 4.0 * u_distortion() * texture_noise(uv * 2.0 - t).g;
    uv += reach * vec2<f32>(cos(angle), sin(angle));
    for (var i = 1; i < min(i32(u_swirl_iterations()), 21); i++) {
        let n = f32(i);
        uv.x += u_swirl() / n * cos(t + n * 1.5 * uv.y);
        uv.y += u_swirl() / n * cos(t + n * uv.x);
    }

    let proportion = clamp(u_proportion(), 0.0, 1.0);
    let shift = 0.48 * sign(proportion - 0.5) * pow(abs(proportion - 0.5), 0.5);
    var shape: f32;
    if u_shape() < 0.5 {
        let at = uv * (0.5 + 3.5 * u_shape_scale());
        shape = 0.5 + 0.5 * sin(at.x) * cos(at.y) + shift;
    } else if u_shape() < 1.5 {
        let f = fract(uv.y * 2.0 * u_shape_scale());
        shape = smoothstep(0.0, 0.55, f) * (1.0 - smoothstep(0.45, 1.0, f)) + shift;
    } else {
        let spread = 5.0 * (1.0 - u_shape_scale());
        let e0 = 0.45 - spread;
        let e1 = 0.55 + spread;
        shape = smoothstep(min(e0, e1), max(e0, e1), 1.0 - uv.y + 0.3 * (proportion - 0.5));
    }

    let position = shape * (u_colors_count() - 1.0);
    let aa = fwidth(shape);
    var gradient = palette(0);
    for (var i = 1; i < i32(u_colors_count()); i++) {
        let m = clamp(position - f32(i - 1), 0.0, 1.0);
        let start = floor(m);
        let softness = 0.5 * u_softness() + fwidth(m);
        let stepped = start + smoothstep(max(0.0, 0.5 - softness - aa), min(1.0, 0.5 + softness + aa), m - start);
        gradient = mix(gradient, palette(i), mix(stepped, m, u_softness()));
    }
    return fix_banding(gradient);
}

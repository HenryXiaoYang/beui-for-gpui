// From Paper Shaders 0.0.77, https://github.com/paper-design/shaders
// Copyright 2026 Paper. Licensed under the Apache License 2.0, see LICENSE and NOTICE.
// Changed: translated from GLSL to WGSL for beUI for GPUI.

fn shade() -> vec4<f32> {
    let uv = object_uv();
    let l = max(1e-4, length(uv));
    let angle = ceil(u_band_count()) * atan2(uv.y, uv.x) + u_time();
    let twist = 3.0 * clamp(u_twist(), 0.0, 1.0);

    var shape = 1.0 - abs(2.0 * fract(pow(l, -twist) + angle / TWO_PI) - 1.0);
    shape += u_noise() * snoise(15.0 * pow(u_noise_frequency(), 2.0) * uv);
    shape *= smoothstep(0.2, 0.2 + 0.8 * u_center(), pow(l, twist));
    let proportion = clamp(u_proportion(), 0.0, 1.0);
    let exponent = mix(mix(0.25, 1.0, proportion * 2.0), 10.0, max(0.0, proportion * 2.0 - 1.0));
    shape = pow(shape, exponent);

    let position = shape * u_colors_count();
    var gradient = palette(0);
    var outer = 0.0;
    for (var i = 1; i <= i32(u_colors_count()); i++) {
        let t = clamp(position - f32(i - 1), 0.0, 1.0);
        let aa = fwidth(t);
        let m = smoothstep(0.5 - 0.5 * u_softness() - aa, 0.5 + 0.5 * u_softness() + aa, t);
        if i == 1 {
            outer = m;
        }
        gradient = mix(gradient, palette(i - 1), m);
    }
    let aa = 0.1 * fwidth(pow(l, -twist));
    outer *= smoothstep(0.2, 0.2 + aa, pow(l, twist));
    return fix_banding(over(gradient * outer, u_color_back()));
}

// From Paper Shaders 0.0.77, https://github.com/paper-design/shaders
// Copyright 2026 Paper. Licensed under the Apache License 2.0, see LICENSE and NOTICE.
// Changed: translated from GLSL to WGSL for beUI for GPUI.

fn shade() -> vec4<f32> {
    let uv = 2.0 * object_uv();
    let grain_uv = uv * 1000.0;
    let radius = u_radius();
    let focal_angle = -radians(u_focal_angle() + 90.0);
    let focus = vec2<f32>(cos(focal_angle), sin(focal_angle)) * u_focal_distance();
    let from_focus = uv - focus;

    let turned = fract((atan2(uv.y, uv.x) - focal_angle + PI) / TWO_PI) * TWO_PI - PI;
    let half_angle = acos(clamp(radius / max(u_focal_distance(), 1e-4), 0.0, 1.0));
    let e0 = 0.6 * PI;
    let sector = smoothstep(min(e0, half_angle), max(e0, half_angle), abs(turned));
    let in_sector = select(sector, 1.0 - sector, half_angle >= e0);

    // Where the ray from the focus through this pixel leaves the circle.
    let a = dot(from_focus, from_focus);
    let b = 2.0 * dot(from_focus, focus);
    let c = dot(focus, focus) - radius * radius;
    let discriminant = b * b - 4.0 * a * c;
    var t = 1.0;
    if discriminant >= 0.0 {
        t = max(0.0, (-b + sqrt(discriminant)) / max(1e-4, 2.0 * a));
    }

    var shape = clamp(length(from_focus) / max(1e-4, length(from_focus * t)), 0.0, 1.0);
    let falloff = mix(
        0.2 + 0.8 * max(0.0, u_falloff() + 1.0),
        mix(1.0, 15.0, u_falloff() * u_falloff()),
        step(0.0, u_falloff()),
    );
    shape = 1.0 - clamp(pow(shape, mix(falloff, 1.0, shape)), 0.0, 1.0);
    let r = length(uv);
    shape *= mix(1.0 - smoothstep(radius - 0.002, radius + 0.002, r), 1.0, in_sector);
    shape *= 1.0 - smoothstep(radius - 0.01, radius, r);

    let angle = atan2(from_focus.y, from_focus.x);
    let ripple = pow(abs(sin(PI * clamp(length(from_focus) - 0.2 + u_distortion_shift(), 0.0, 1.0))), 4.0);
    shape -= pow(u_distortion(), 2.0) * shape * ripple
        * (sin(u_distortion_freq() * angle) + cos(floor(0.65 * u_distortion_freq()) * angle));

    let mixer_grain = 0.4 * u_grain_mixer() * (value_noise(grain_uv) - 0.5);
    let position = shape * u_colors_count() + mixer_grain;
    let quad_blend = clamp((u_mixing() - 0.5) * 2.0, 0.0, 1.0);
    let width = min(u_mixing(), 0.5);
    let power = mix(2.0, 1.0, quad_blend);
    var gradient = palette(0);
    var outer = 0.0;
    for (var i = 1; i <= i32(u_colors_count()); i++) {
        let linear = clamp(position - f32(i - 1), 0.0, 1.0);
        let aa = fwidth(linear);
        let t = clamp((linear - (0.5 - width - aa)) / (2.0 * width + 2.0 * aa), 0.0, 1.0);
        var m = select(1.0 - 0.5 * pow(2.0 * (1.0 - t), power), 0.5 * pow(2.0 * t, power), t < 0.5);
        m = mix(m, m * m, 0.5 * quad_blend);
        if i == 1 {
            outer = m;
        }
        gradient = mix(gradient, palette(i - 1), m);
    }
    return grain_overlay(over(gradient * outer, u_color_back()), grain_uv, u_grain_overlay());
}

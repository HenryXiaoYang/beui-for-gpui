// From Paper Shaders 0.0.77, https://github.com/paper-design/shaders
// Copyright 2026 Paper. Licensed under the Apache License 2.0, see LICENSE and NOTICE.
// Changed: translated from GLSL to WGSL for beUI for GPUI.

fn beat(time: f32) -> f32 {
    let first = pow(abs(sin(time * TWO_PI)), 10.0);
    let second = pow(abs(sin((time - 0.15) * TWO_PI)), 10.0);
    return clamp(first + 0.6 * second, 0.0, 1.0);
}

fn rounded_box(uv: vec2<f32>, half_size: vec2<f32>, distance: f32, corner: f32, thickness: f32, softness: f32) -> f32 {
    let aa = 2.0 * fwidth(distance);
    let inner = mix(thickness, -thickness, softness);
    let border = 1.0 - smoothstep(min(inner, thickness + aa), max(inner, thickness + aa), abs(distance));
    var circles = 0.0;
    circles = mix(1.0, circles, smoothstep(0.0, 1.0, length((uv + half_size) / thickness)));
    circles = mix(1.0, circles, smoothstep(0.0, 1.0, length((uv - vec2<f32>(-half_size.x, half_size.y)) / thickness)));
    circles = mix(1.0, circles, smoothstep(0.0, 1.0, length((uv - vec2<f32>(half_size.x, -half_size.y)) / thickness)));
    circles = mix(1.0, circles, smoothstep(0.0, 1.0, length((uv - half_size) / thickness)));
    return border + smoothstep(0.0, mix(fwidth(corner), thickness, softness), corner) * circles;
}

fn shade() -> vec4<f32> {
    let t = 1.2 * (u_time() + 109.0);
    let pulse = u_pulse() * beat(0.18 * u_time());
    let softness = u_softness();

    let given = given_box();
    let ratio = given.x / given.y;
    let stretch = vec2<f32>(max(ratio, 1.0), 1.0 / min(ratio, 1.0));
    var uv = responsive_uv() * stretch;
    var half_size = 0.5 * stretch;

    var left = u_margin_left();
    var right = u_margin_right();
    var top = u_margin_top();
    var bottom = u_margin_bottom();
    if u_square() > 0.0 {
        let x = 1.0 - left - right;
        let y = 1.0 - top - bottom;
        let shape_ratio = ratio * x / max(y, 1e-6);
        let free_x = select(0.0, x * (1.0 - 1.0 / max(abs(shape_ratio), 1e-6)), shape_ratio > 1.0);
        let free_y = select(0.0, y * (1.0 - shape_ratio), shape_ratio < 1.0);
        left += free_x * 0.5;
        right += free_x * 0.5;
        top += free_y * 0.5;
        bottom += free_y * 0.5;
    }
    let thickness = 0.5 * u_thickness() * min(half_size.x, half_size.y);
    half_size *= 1.0 - vec2<f32>(left + right, top + bottom);
    uv -= vec2<f32>(left - right, bottom - top) * stretch * 0.5;
    half_size -= mix(thickness, 0.0, softness);

    let radius = mix(0.0, min(half_size.x, half_size.y), u_roundness());
    let d = abs(uv) - half_size + radius;
    let corner = abs(min(max(d.x, d.y) - 0.45 * radius, 0.0));
    let distance = length(max(d, vec2<f32>(0.0001))) - radius + min(max(d.x, d.y), 0.0001);
    var border = rounded_box(uv, half_size, distance, corner, mix(thickness, 3.0 * thickness, softness), softness);
    border = pow(border, 1.0 + softness);

    let smoke_uv = 0.3 * u_smoke_size() * pattern_uv();
    var smoke = clamp(3.0 * texture_noise(2.7 * smoke_uv + 0.5 * t).g, 0.0, 1.0);
    smoke -= texture_noise(3.4 * smoke_uv - 0.5 * t).g;
    smoke *= rounded_box(uv, half_size, distance, corner, min(0.4, max(thickness + 0.2, 0.1)), 1.0);
    smoke = 30.0 * smoke * smoke * mix(0.0, 0.5, pow(u_smoke(), 2.0)) * mix(1.0, pulse, u_pulse());
    border = clamp(border + clamp(smoke, 0.0, 1.0), 0.0, 1.0);

    let intensity = 1.0 + (1.0 + 4.0 * softness) * u_intensity();
    let angle = atan2(uv.y, uv.x) / TWO_PI;
    var blended = vec4<f32>(0.0);
    var added = vec4<f32>(0.0);
    for (var i = 0; i < i32(u_colors_count()); i++) {
        let n = f32(i);
        for (var j = 0; j < min(i32(u_spots()), 4); j++) {
            let spot = f32(j);
            let random = noise_texture(vec2<f32>(spot * 10.0 + 2.0, 40.0 + n)).gb;
            var time = (0.1 + 0.15 * abs(sin(spot * (2.0 + n)) * cos(spot * (2.0 + 2.5 * n)))) * t + random.x * 3.0;
            time *= mix(1.0, -1.0, step(0.5, random.y));

            var mask = 0.5 + 0.5 * mix(
                sin(t + spot * (5.0 - 1.5 * n)),
                cos(t + spot * (3.0 + 1.3 * n)),
                step(modulo(n, 2.0), 0.5),
            );
            let p = clamp(2.0 * u_pulse() - random.x, 0.0, 1.0);
            mask = mix(mask, pulse, p);

            let at = fract(angle + time);
            let size = mix(0.05 + 0.6 * pow(u_spot_size(), 2.0) + 0.05 * random.x, 0.1, p);
            let sector = smoothstep(0.5 - size, 0.5, at) * (1.0 - smoothstep(0.5, 0.5 + size, at));
            let source = palette(i) * clamp(sector * mask * border * intensity, 0.0, 1.0);
            blended += (1.0 - blended.a) * source;
            added += source;
        }
    }
    var color = mix(blended, added, 4.0 * u_bloom());
    color.a = clamp(color.a, 0.0, 1.0);
    return fix_banding(over(color, u_color_back()));
}

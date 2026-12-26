// From Paper Shaders 0.0.77, https://github.com/paper-design/shaders
// Copyright 2026 Paper. Licensed under the Apache License 2.0, see LICENSE and NOTICE.
// Changed: translated from GLSL to WGSL for beUI for GPUI.

// Without the original's image: what it does to one is left out.

fn caustic_noise(at: vec2<f32>, t: f32, first_scale: f32) -> f32 {
    var uv = at;
    var scale = first_scale;
    var n = vec2<f32>(0.1);
    var total = vec2<f32>(0.1);
    for (var i = 0; i < 6; i++) {
        let j = f32(i);
        // The original multiplies from the left, which turns the other way.
        uv = rotate(uv, -0.5);
        n = rotate(n, -0.5);
        let q = uv * scale + j + n + (0.5 + 0.5 * j) * (modulo(j, 2.0) - 1.0) * t;
        n += sin(q);
        total += cos(q) / scale;
        scale *= 1.1;
    }
    return total.x + total.y + 1.0;
}

fn shade() -> vec4<f32> {
    // The image's box, with y down. Without an image it is square, and unfitted it is 10 pixels.
    let box = select(object_box_size(), vec2<f32>(10.0), u_fit() == 0.0);
    var uv = object_uv_at(centered_uv(), box);
    uv.y = -uv.y;
    uv /= 0.01 + 0.09 * u_size();
    let t = u_time();
    let waves = snoise((0.3 + 0.1 * sin(t)) * 0.1 * uv + vec2<f32>(0.0, 0.4 * t));
    let shift = u_waves() * vec2<f32>(1.0, -1.0) * waves;
    var caustic = caustic_noise(uv + shift, 2.0 * t, 1.5);
    caustic += u_layering() * caustic_noise(uv + 2.0 * shift, 1.5 * t, 2.0);
    caustic = caustic * caustic;

    let back = premultiplied(u_color_back());
    let tint = u_color_highlight();
    let highlight = 0.025 * u_highlights() * caustic * tint.a;
    let glow = highlight * (0.5 + 0.5 * waves);
    return vec4<f32>(
        mix(back.rgb, tint.rgb, 0.05 * u_highlights() * caustic) + glow,
        clamp(back.a + highlight + glow, 0.0, 1.0),
    );
}

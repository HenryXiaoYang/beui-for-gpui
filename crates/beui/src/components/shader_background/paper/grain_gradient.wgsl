// From Paper Shaders 0.0.77, https://github.com/paper-design/shaders
// Copyright 2026 Paper. Licensed under the Apache License 2.0, see LICENSE and NOTICE.
// Changed: translated from GLSL to WGSL for beUI for GPUI.

fn fbm(p0: vec2<f32>, p1: vec2<f32>, p2: vec2<f32>, p3: vec2<f32>) -> vec3<f32> {
    var n0 = p0;
    var n1 = p1;
    var n2 = p2;
    var n3 = p3;
    var amplitude = 0.2;
    var total = vec3<f32>(0.0);
    for (var i = 0; i < 3; i++) {
        n0 = rotate(n0, 0.3);
        n1 = rotate(n1, 0.3);
        n2 = rotate(n2, 0.3);
        n3 = rotate(n3, 0.3);
        total.x += texture_noise(n0).r * amplitude;
        total.y += texture_noise(n1).r * amplitude;
        total.z += texture_noise(n2).r * amplitude;
        total.z += texture_noise(n3).r * amplitude;
        n0 *= 1.99;
        n1 *= 1.99;
        n2 *= 1.99;
        n3 *= 1.99;
        amplitude *= 0.6;
    }
    return total;
}

fn truchet(uv: vec2<f32>, random: f32) -> vec2<f32> {
    let index = fract((random - 0.5) * 2.0);
    if index > 0.75 {
        return 1.0 - uv;
    } else if index > 0.5 {
        return vec2<f32>(1.0 - uv.x, uv.y);
    } else if index > 0.25 {
        return vec2<f32>(uv.x, 1.0 - uv.y);
    }
    return uv;
}

fn corner(uv: vec2<f32>, inset: vec2<f32>) -> f32 {
    let bottom_left = smoothstep(vec2<f32>(0.0), vec2<f32>(0.5), uv + inset);
    let top_right = smoothstep(vec2<f32>(0.0), vec2<f32>(0.5), 1.0 - uv);
    return bottom_left.x * bottom_left.y * top_right.x * top_right.y;
}

fn blob(uv: vec2<f32>) -> f32 {
    return 0.5 * pow(1.0 - min(1.0, length(uv)), 5.0);
}

fn shape_at(at: vec2<f32>, time: f32) -> f32 {
    var uv = at;
    var t = time;
    if u_shape() < 1.5 {
        // Wave
        let wave = cos(0.5 * uv.x - 4.0 * t) * sin(1.5 * uv.x + 2.0 * t) * (0.75 + 0.25 * cos(6.0 * t));
        return 1.0 - smoothstep(-1.0, 1.0, uv.y + wave);
    } else if u_shape() < 2.5 {
        // Dots
        let random = hash11(floor(2.0 * uv.x / TWO_PI) * 100.0);
        let speed = sign(random - 0.5) * pow(4.0 * abs(random), 0.3);
        return pow(abs(sin(uv.x) * cos(uv.y - 5.0 * speed * t)), 4.0);
    } else if u_shape() < 3.5 {
        // Truchet
        let n = (texture_noise(uv * 0.4 - 3.75 * t).r - 0.5) * 0.1;
        uv.x += 10.0;
        uv *= 0.6;
        let tile = truchet(fract(uv), noise_texture(floor(uv)).r);
        let d1 = length(tile);
        let d2 = length(tile - 1.0);
        let shape = smoothstep(0.2, 0.55, d1 + n) * (1.0 - smoothstep(0.45, 0.8, d1 - n))
            + smoothstep(0.2, 0.55, d2 + n) * (1.0 - smoothstep(0.45, 0.8, d2 - n));
        return pow(shape, 1.5);
    } else if u_shape() < 4.5 {
        // Corners
        uv *= 0.6;
        let x = 0.1 + 0.1 * sin(3.0 * t);
        let shape = 1.0 - corner(uv, vec2<f32>(x, 0.2 - 0.1 * sin(5.25 * t)))
            - corner(-uv, vec2<f32>(x, 0.2 - 0.1 * cos(5.25 * t)));
        return 1.0 - smoothstep(0.0, 1.0, shape);
    } else if u_shape() < 5.5 {
        // Ripple
        return sin(pow(length(0.8 * uv), 1.2) * 5.0 - 3.0 * t) * 0.5 + 0.5;
    } else if u_shape() < 6.5 {
        // Blob
        t *= 2.0;
        var shape = blob(uv + 0.25 * vec2<f32>(1.3 * sin(t), 0.2 + 1.3 * cos(0.6 * t + 4.0)));
        shape += blob(uv + 0.2 * vec2<f32>(1.2 * sin(-t), 1.3 * sin(1.6 * t)));
        shape += blob(uv + 0.25 * vec2<f32>(1.7 * cos(-0.6 * t), cos(-1.6 * t)));
        shape += blob(uv + 0.3 * vec2<f32>(1.4 * cos(0.8 * t), 1.2 * sin(-0.6 * t - 3.0)));
        shape = smoothstep(0.0, 0.9, shape);
        return shape * smoothstep(0.25, 0.3, shape);
    }
    // Sphere
    uv *= 2.0;
    let d = 1.0 - pow(length(uv), 2.0);
    let light = normalize(vec3<f32>(cos(1.5 * t), 0.8, sin(1.25 * t)));
    return (0.5 + 0.5 * dot(light, vec3<f32>(uv, sqrt(max(d, 0.0))))) * step(0.0, d);
}

fn shade() -> vec4<f32> {
    let t = 0.1 * (u_time() + 7.0);
    let count = u_colors_count();

    var shape_uv = object_uv();
    // The grain ignores the transform but follows the origin.
    var grain_uv: vec2<f32>;
    if u_shape() > 3.5 {
        grain_uv = rotate(shape_uv, -u_rotation()) * u_scale() - graphic_offset();
        grain_uv *= object_box_size() * 0.7;
    } else {
        shape_uv = 0.5 * pattern_uv();
        let box = pattern_box();
        grain_uv = rotate(100.0 * pattern_uv(), -u_rotation()) * u_scale();
        if u_fit() > 0.0 {
            grain_uv /= box.z / box.x;
        }
        grain_uv -= graphic_offset() / (resolution / box.xy);
        grain_uv *= 1.6;
    }

    let noise = snoise(grain_uv * 0.5);
    let waves = fbm(0.002 * grain_uv + 10.0, 0.003 * grain_uv, 0.001 * grain_uv, rotate(0.4 * grain_uv, 2.0));
    let distortion = noise * snoise(grain_uv * 0.2) - waves.x - waves.y;
    var shape = shape_at(shape_uv, t);
    shape += u_intensity() * 2.0 / count * (distortion + 0.5);
    shape += u_noise() * 10.0 / count * clamp(0.75 * noise - waves.z, 0.0, 1.0);

    let aa = fwidth(shape);
    let softness = u_softness();
    shape = clamp(shape - 0.5 / count, 0.0, 1.0);
    let total = smoothstep(0.0, softness + 2.0 * aa, clamp(shape * count, 0.0, 1.0));
    let position = shape * (count - 1.0);
    var gradient = palette(0);
    for (var i = 1; i < i32(count); i++) {
        let t = clamp(position - f32(i - 1), 0.0, 1.0);
        gradient = mix(gradient, palette(i), smoothstep(0.5 - 0.5 * softness - aa, 0.5 + 0.5 * softness + aa, t));
    }
    return over(gradient * total, u_color_back());
}

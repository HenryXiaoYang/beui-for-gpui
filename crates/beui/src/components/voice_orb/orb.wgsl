// A breathing silhouette surrounds an advected liquid field. Voice energy opens the folds and
// ripples the rim; screen-space grain stays stationary.
fn hash(at: vec3<f32>) -> f32 {
    var p = fract(at * 0.1031);
    p += dot(p, p.yzx + 33.33);
    return fract((p.x + p.y) * p.z);
}

fn noise(p: vec3<f32>) -> f32 {
    let i = floor(p);
    var f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    let near = mix(
        mix(hash(i), hash(i + vec3(1.0, 0.0, 0.0)), f.x),
        mix(hash(i + vec3(0.0, 1.0, 0.0)), hash(i + vec3(1.0, 1.0, 0.0)), f.x),
        f.y,
    );
    let far = mix(
        mix(hash(i + vec3(0.0, 0.0, 1.0)), hash(i + vec3(1.0, 0.0, 1.0)), f.x),
        mix(hash(i + vec3(0.0, 1.0, 1.0)), hash(i + vec3(1.0, 1.0, 1.0)), f.x),
        f.y,
    );
    return mix(near, far, f.z);
}

fn fbm(p: vec3<f32>) -> f32 {
    return noise(p) * 0.57 + noise(p * 2.03 + 7.2) * 0.28 + noise(p * 4.07 + 3.1) * 0.15;
}

fn pixel(at: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let time = uniforms[0].x;
    let activity = uniforms[0].y;
    let base = uniforms[1].rgb;
    let light = uniforms[2].rgb;
    let dark = uniforms[3].rgb;
    // In device pixels from the bottom left, as in WebGL.
    let resolution = round(size / px);
    let coord = vec2(at.x / px, resolution.y - at.y / px);
    let shortest = min(resolution.x, resolution.y);

    var p = (coord * 2.0 - resolution) / shortest;
    let t = time * 0.38;
    let angle = atan2(p.y, p.x);
    let breath = sin(time * 1.4) * 0.008;
    let ripple = sin(angle * 3.0 + t * 2.1) * 0.55
        + sin(angle * 5.0 - t * 1.7) * 0.30
        + sin(angle * 2.0 + t) * 0.15;
    p /= 0.91 + breath + activity * 0.025 + ripple * (0.004 + activity * 0.024);
    let r2 = dot(p, p);
    let alpha = 1.0 - smoothstep(1.0 - 3.0 / shortest, 1.0, r2);
    if alpha <= 0.0 {
        return vec4(0.0);
    }
    let normal = vec3(p, sqrt(max(0.0, 1.0 - r2)));
    let swirl = vec2(sin(normal.y * 2.6 + t), cos(normal.x * 2.3 - t * 0.8));
    let flow = vec3(normal.xy * 1.65 + swirl * (0.25 + activity * 0.22), normal.z * 1.4);
    let warp = vec3(
        noise(flow + vec3(0.0, t, t * 0.3)),
        noise(flow + vec3(4.7, -t * 0.7, t)),
        noise(flow + vec3(t * 0.5, 9.2, -t)),
    ) - 0.5;
    let pigment = fbm(flow + warp * 1.4 + vec3(t * 0.3, -t * 0.2, t * 0.4));
    let fold = normal.x * 0.50 + normal.y * 0.32
        + sin(normal.y * 2.6 - t) * 0.30 + (pigment - 0.5) * 0.65;
    var color = mix(dark, base, smoothstep(-0.30, 0.42, fold));
    color = mix(color, light, smoothstep(0.40, 0.82, pigment) * 0.34);
    let diffuse = max(0.0, dot(normal, normalize(vec3(-0.4, 0.65, 1.0))));
    color *= 0.64 + 0.46 * diffuse;
    let across = (fold + 0.06) * 8.0;
    let shine = exp(-across * across) * pow(normal.z, 0.65);
    let inside = (fold - 0.28) * 4.0;
    let inner_light = exp(-inside * inside) * normal.z;
    color = mix(color, light, inner_light * (0.18 + activity * 0.16));
    color = mix(color, mix(light, vec3(1.0), 0.55), shine * 0.78);
    let gleam = pow(max(0.0, dot(normal, normalize(vec3(-0.45, 0.55, 1.0)))), 24.0);
    color += gleam * 0.16;
    let edge = 1.0 - normal.z;
    let rim = edge * edge * edge;
    color = mix(color, light, rim * (0.36 + 0.25 * max(0.0, -normal.x)));
    color += (hash(vec3(coord, 1.0)) - 0.5) * 0.032;
    return vec4(clamp(color, vec3(0.0), vec3(1.0)) * alpha, alpha);
}

struct Pass {
    // Texture origins in window pixels, and texture sizes.
    source: vec4<f32>,
    mask: vec4<f32>,
    backdrop: vec4<f32>,
    // The element's box and corner radii (top left, top right, bottom right, bottom left).
    shape: vec4<f32>,
    radii: vec4<f32>,
    // opacity, has mask, clips to shape, has backdrop
    layer: vec4<f32>,
    // blend mode, blur sigma, blur direction
    extra: vec4<f32>,
    // The region of the source that blurring may read: x, y, width, height in texels. Reads
    // outside it mirror back in when `source.w` region mode is set, and are transparent if not.
    region: vec4<f32>,
    mirror: vec4<f32>,
    // Rows of a color matrix on straight alpha, and its offsets.
    c0: vec4<f32>,
    c1: vec4<f32>,
    c2: vec4<f32>,
    c3: vec4<f32>,
    offset: vec4<f32>,
}

@group(0) @binding(1) var<uniform> u: Pass;
@group(0) @binding(2) var linear_sampler: sampler;
@group(0) @binding(3) var t_source: texture_2d<f32>;
@group(0) @binding(4) var t_mask: texture_2d<f32>;
@group(0) @binding(5) var t_backdrop: texture_2d<f32>;

fn rounded_distance(p: vec2<f32>) -> f32 {
    let half_size = u.shape.zw * 0.5;
    let q = p - u.shape.xy - half_size;
    let top = select(u.radii.xy, u.radii.wz, q.y > 0.0);
    let r = select(top.x, top.y, q.x > 0.0);
    let d = abs(q) - half_size + r;
    return length(max(d, vec2<f32>(0.0))) + min(max(d.x, d.y), 0.0) - r;
}

fn hard_light(b: vec3<f32>, s: vec3<f32>) -> vec3<f32> {
    return select(1.0 - 2.0 * (1.0 - b) * (1.0 - s), 2.0 * b * s, s <= vec3<f32>(0.5));
}

fn blended(mode: i32, b: vec3<f32>, s: vec3<f32>) -> vec3<f32> {
    switch mode {
        case 1: { return b * s; }
        case 2: { return b + s - b * s; }
        case 3: { return hard_light(s, b); }
        case 4: { return min(b, s); }
        case 5: { return max(b, s); }
        case 6: { return select(min(vec3<f32>(1.0), b / max(1.0 - s, vec3<f32>(1e-5))), vec3<f32>(0.0), b <= vec3<f32>(0.0)); }
        case 7: { return select(1.0 - min(vec3<f32>(1.0), (1.0 - b) / max(s, vec3<f32>(1e-5))), vec3<f32>(1.0), b >= vec3<f32>(1.0)); }
        case 8: { return hard_light(b, s); }
        case 9: {
            let d = select(sqrt(b), ((16.0 * b - 12.0) * b + 4.0) * b, b <= vec3<f32>(0.25));
            return select(b + (2.0 * s - 1.0) * (d - b), b - (1.0 - 2.0 * s) * b * (1.0 - b), s <= vec3<f32>(0.5));
        }
        case 10: { return abs(b - s); }
        case 11: { return b + s - 2.0 * b * s; }
        default: { return s; }
    }
}

@fragment
fn composite(in: Fragment) -> @location(0) vec4<f32> {
    let distance = rounded_distance(in.painted);
    let coverage = clamp(0.5 - distance / max(fwidth(distance), 1e-4), 0.0, 1.0);
    var color = textureSample(t_source, linear_sampler, (in.painted - u.source.xy) / u.source.zw);
    if u.layer.z > 0.5 { color *= coverage; }
    let behind_uv = (in.position.xy + quad.dest.xy - u.backdrop.xy) / u.backdrop.zw;
    if u.layer.w > 0.5 {
        let behind = textureSampleLevel(t_backdrop, linear_sampler, behind_uv, 0.0) * coverage;
        color += behind * (1.0 - color.a);
    }
    if u.layer.y > 0.5 {
        color *= textureSampleLevel(t_mask, linear_sampler, (in.painted - u.mask.xy) / u.mask.zw, 0.0).a;
    }
    color *= u.layer.x;
    let mode = i32(u.extra.x);
    if mode > 0 && color.a > 0.0 {
        let behind = textureSampleLevel(t_backdrop, linear_sampler, behind_uv, 0.0);
        if mode == 12 { return vec4<f32>(color.rgb, 0.0); }
        let b = behind.rgb / max(behind.a, 1e-5);
        let s = color.rgb / color.a;
        color = vec4<f32>(mix(s, clamp(blended(mode, b, s), vec3<f32>(0.0), vec3<f32>(1.0)), behind.a) * color.a, color.a);
    }
    return color;
}

fn mirrored(x: f32, low: f32, extent: f32) -> f32 {
    let t = (x - low) - floor((x - low) / (2.0 * extent)) * 2.0 * extent;
    return low + select(t, 2.0 * extent - t, t > extent);
}

fn read_region(p: vec2<f32>) -> vec4<f32> {
    var q = p;
    if u.mirror.x > 0.5 {
        q = vec2<f32>(mirrored(p.x, u.region.x, u.region.z), mirrored(p.y, u.region.y, u.region.w));
        q = clamp(q, u.region.xy + 0.5, u.region.xy + u.region.zw - 0.5);
    } else if any(p < u.region.xy) || any(p > u.region.xy + u.region.zw) {
        return vec4<f32>(0.0);
    }
    return textureSampleLevel(t_source, linear_sampler, q / u.source.zw, 0.0);
}

// Pairs of texels are read with one bilinear sample at their weighted midpoint.
@fragment
fn blur(in: Fragment) -> @location(0) vec4<f32> {
    let sigma = u.extra.y;
    let direction = u.extra.zw;
    let reach = i32(ceil(sigma * 3.0));
    var sum = read_region(in.position.xy);
    var total = 1.0;
    for (var i = 1; i <= reach; i += 2) {
        let a = exp(-0.5 * f32(i * i) / (sigma * sigma));
        let b = exp(-0.5 * f32((i + 1) * (i + 1)) / (sigma * sigma));
        let weight = a + b;
        let step = (f32(i) + b / weight) * direction;
        sum += (read_region(in.position.xy + step) + read_region(in.position.xy - step)) * weight;
        total += 2.0 * weight;
    }
    return sum / total;
}

// Scales between resolutions. Halving reads each 2x2 block at its centre, which averages it. Past a
// backdrop its texture holds whatever was in it before.
@fragment
fn resample(in: Fragment) -> @location(0) vec4<f32> {
    var p = in.position.xy * u.extra.x;
    if u.mirror.x > 0.5 { p = clamp(p, vec2<f32>(0.5), u.region.zw - 0.5); }
    return textureSampleLevel(t_source, linear_sampler, p / u.source.zw, 0.0);
}

@fragment
fn color_matrix(in: Fragment) -> @location(0) vec4<f32> {
    let c = textureSampleLevel(t_source, linear_sampler, in.position.xy / u.source.zw, 0.0);
    let s = vec4<f32>(c.rgb / max(c.a, 1e-5), c.a);
    let r = clamp(vec4<f32>(dot(u.c0, s), dot(u.c1, s), dot(u.c2, s), dot(u.c3, s)) + u.offset, vec4<f32>(0.0), vec4<f32>(1.0));
    return vec4<f32>(r.rgb * r.a, r.a);
}

// `t_mask` holds the blurred layer, `offset` the shadow's shift and `c0` its straight color.
@fragment
fn drop_shadow(in: Fragment) -> @location(0) vec4<f32> {
    let c = textureSampleLevel(t_source, linear_sampler, in.position.xy / u.source.zw, 0.0);
    let a = textureSampleLevel(t_mask, linear_sampler, (in.position.xy - u.offset.xy) / u.source.zw, 0.0).a * u.c0.a;
    return c + vec4<f32>(u.c0.rgb * a, a) * (1.0 - c.a);
}

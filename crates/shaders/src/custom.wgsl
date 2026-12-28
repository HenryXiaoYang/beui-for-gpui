struct Custom {
    bounds: vec4<f32>,
    scale: vec4<f32>,
    // The part of the window that the layer's texture holds, for `sample`.
    source: vec4<f32>,
}

@group(0) @binding(1) var<uniform> custom: Custom;
@group(0) @binding(2) var<uniform> uniforms: array<vec4<f32>, 200>;

var<private> px: f32;

@fragment
fn custom_fragment(in: Fragment) -> @location(0) vec4<f32> {
    px = 1.0 / custom.scale.x;
    return pixel((in.painted - custom.bounds.xy) * px, custom.bounds.zw * px);
}

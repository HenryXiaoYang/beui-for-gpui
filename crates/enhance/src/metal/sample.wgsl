@group(0) @binding(3) var layer_sampler: sampler;
@group(0) @binding(4) var t_layer: texture_2d<f32>;

fn sample(p: vec2<f32>) -> vec4<f32> {
    let q = custom.bounds.xy + p * custom.scale.x - custom.source.xy;
    if any(q < vec2<f32>(0.0)) || any(q > custom.source.zw) { return vec4<f32>(0.0); }
    return textureSampleLevel(t_layer, layer_sampler, q / vec2<f32>(textureDimensions(t_layer)), 0.0);
}

// Shared by the compositor's passes and by every custom shader.

struct Quad {
    // Rows of the matrix from painted to shown device pixels.
    m0: vec4<f32>,
    m1: vec4<f32>,
    m3: vec4<f32>,
    // The rectangle to draw, before the matrix: x, y, width, height.
    rect: vec4<f32>,
    // The render target: the window position of its origin, and its size.
    dest: vec4<f32>,
}

struct Fragment {
    @builtin(position) position: vec4<f32>,
    // The painted position, in device pixels of the window.
    @location(0) painted: vec2<f32>,
}

@group(0) @binding(0) var<uniform> quad: Quad;

@vertex
fn quad_vertex(@builtin(vertex_index) index: u32) -> Fragment {
    let corner = vec2<f32>(f32(index & 1u), f32(index >> 1u));
    let p = vec4<f32>(quad.rect.xy + corner * quad.rect.zw, 0.0, 1.0);
    let shown = vec3<f32>(dot(quad.m0, p), dot(quad.m1, p), dot(quad.m3, p));
    let x = (shown.x - quad.dest.x * shown.z) / quad.dest.z * 2.0 - shown.z;
    let y = shown.z - (shown.y - quad.dest.y * shown.z) / quad.dest.w * 2.0;
    var out: Fragment;
    out.position = vec4<f32>(x, y, 0.0, shown.z);
    out.painted = p.xy;
    return out;
}

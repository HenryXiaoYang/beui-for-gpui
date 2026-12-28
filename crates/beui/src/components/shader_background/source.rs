//! Puts the WGSL of a variant together. The build script uses this too.

use std::sync::OnceLock;

/// Uniforms every shader has, before its own.
const HEADER: usize = 3;

/// The whole shader: what is shared, a function for each uniform, and the variant itself. `uniforms`
/// says which of them are colors.
pub fn source(body: &str, uniforms: &[(impl AsRef<str>, bool)]) -> String {
    let mut source = include_str!("paper/common.wgsl").to_string();
    let colors = uniforms.iter().filter(|(_, color)| *color).count();
    let (mut color, mut number) = (0, 0);
    for (name, is_color) in uniforms {
        let name = name.as_ref();
        source += &if *is_color {
            color += 1;
            let at = HEADER + color - 1;
            format!("fn u_{name}() -> vec4<f32> {{ return uniforms[{at}]; }}\n")
        } else {
            number += 1;
            let (at, part) = (HEADER + colors + (number - 1) / 4, (number - 1) % 4);
            format!("fn u_{name}() -> f32 {{ return uniforms[{at}][{part}]; }}\n")
        };
    }
    let palette = HEADER + colors + number.div_ceil(4);
    source += &format!("fn u_colors(i: i32) -> vec4<f32> {{ return uniforms[{palette} + i]; }}\n");
    if body.contains("noise_texture") || body.contains("texture_noise") {
        source += include_str!("paper/noise.wgsl");
        source += noise_table();
    }
    source + body
}

/// The original's noise texture is 128 pixels wide and only ever sampled at multiples of 1/100,
/// with linear filtering. This is what it gives there, as WGSL.
fn noise_table() -> &'static str {
    static TABLE: OnceLock<String> = OnceLock::new();
    TABLE.get_or_init(|| {
        const SIZE: usize = 128;
        // A palette of 256 colors, then the pixels.
        let (palette, pixels) = include_bytes!("paper/noise.bin").split_at(768);
        let texel = |x: usize, y: usize, channel: usize| {
            f32::from(palette[usize::from(pixels[y * SIZE + x]) * 3 + channel]) / 255.
        };
        let place = |i: usize| {
            let at = (i as f32 / 100. * SIZE as f32 - 0.5).max(0.);
            let first = at as usize;
            // GPUs filter with 8 bits, and at high zoom the difference shows.
            let weight = (at.fract() * 256.).round() / 256.;
            (first, (first + 1).min(SIZE - 1), weight)
        };
        let mut table = String::from("const NOISE = array<array<u32, 100>, 100>(\n");
        for row in 0..100 {
            let (top, bottom, v) = place(row);
            table += "array(";
            for column in 0..100 {
                let (left, right, u) = place(column);
                let sample = |channel| {
                    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
                    mix(
                        mix(texel(left, top, channel), texel(right, top, channel), u),
                        mix(
                            texel(left, bottom, channel),
                            texel(right, bottom, channel),
                            u,
                        ),
                        v,
                    )
                };
                let [red, green, blue] = [(0, 1023.), (1, 2047.), (2, 2047.)]
                    .map(|(channel, most): (usize, f32)| (sample(channel) * most).round() as u32);
                table += &format!("{}u,", red << 22 | green << 11 | blue);
            }
            table += "),\n";
        }
        table + ");\n"
    })
}

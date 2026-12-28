//! The variants and their settings, with Paper Shaders' defaults.

use super::{Kind, OBJECT, PATTERN, Shader, Sizing};
use gpui::{Rgba, rgba};
use std::{f64::consts::TAU, sync::OnceLock};

/// A setting that the shader gets as a number.
trait Choice: Copy {
    fn number(self) -> f32;
}

impl Choice for bool {
    fn number(self) -> f32 {
        f32::from(self)
    }
}

/// Defines enums whose values are the numbers the shaders know them by.
macro_rules! choices {
    ($($(#[$doc:meta])* $name:ident { $($value:ident = $number:literal),* $(,)? })*) => {$(
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[allow(missing_docs)]
        pub enum $name { $($value = $number),* }

        impl Choice for $name {
            fn number(self) -> f32 {
                f32::from(self as u8)
            }
        }
    )*};
}

/// Defines a type for each variant, with a method for each setting. `colors`, `numbers` and
/// `choices` become `u_` functions in the WGSL file named after the variant.
macro_rules! variants {
    ($(
        $(#[$doc:meta])*
        $name:ident($file:literal, $sizing:expr, speed $speed:literal $(, period $period:expr)?) {
            $($(#[$palette_doc:meta])* palette: $most:literal [$($entry:literal),*];)?
            colors: { $($(#[$color_doc:meta])* $color:ident = $color_default:literal),* $(,)? }
            numbers: { $($(#[$number_doc:meta])* $number:ident = $number_default:literal),* $(,)? }
            choices: { $($(#[$choice_doc:meta])* $choice:ident: $choice_type:ty = $choice_default:expr),* $(,)? }
        }
    )*) => {$(
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq)]
        pub struct $name {
            palette: Vec<Rgba>,
            $($color: Rgba,)*
            $($number: f32,)*
            $($choice: $choice_type,)*
        }

        impl Default for $name {
            fn default() -> Self {
                Self {
                    palette: vec![$($(rgba($entry)),*)?],
                    $($color: rgba($color_default),)*
                    $($number: $number_default,)*
                    $($choice: $choice_default,)*
                }
            }
        }

        impl $name {
            /// A finished look, with the default of every setting. Give it to
            /// [`ShaderBackground::new`](super::ShaderBackground::new).
            pub fn new() -> Self {
                Self::default()
            }

            $(
                $(#[$palette_doc])*
                ///
                #[doc = concat!("Default, as RGBA:", $(" ", stringify!($entry),)* ".")]
                pub fn colors(
                    mut self,
                    colors: impl IntoIterator<Item = impl Into<Rgba>>,
                ) -> Self {
                    self.palette = colors.into_iter().map(Into::into).take($most).collect();
                    if self.palette.is_empty() {
                        // The shaders divide by how many there are.
                        self.palette.push(rgba(0));
                    }
                    self
                }
            )?

            $(
                $(#[$color_doc])*
                ///
                #[doc = concat!("Default, as RGBA: ", stringify!($color_default), ".")]
                pub fn $color(mut self, color: impl Into<Rgba>) -> Self {
                    self.$color = color.into();
                    self
                }
            )*

            $(
                $(#[$number_doc])*
                ///
                #[doc = concat!("Default: `", stringify!($number_default), "`.")]
                pub fn $number(mut self, $number: f32) -> Self {
                    self.$number = $number;
                    self
                }
            )*

            $(
                $(#[$choice_doc])*
                ///
                #[doc = concat!("Default: `", stringify!($choice_default), "`.")]
                pub fn $choice(mut self, $choice: $choice_type) -> Self {
                    self.$choice = $choice;
                    self
                }
            )*
        }

        impl From<$name> for Shader {
            fn from(settings: $name) -> Self {
                static KIND: Kind = Kind {
                    body: include_str!(concat!("paper/", $file, ".wgsl")),
                    uniforms: &[
                        $((stringify!($color), true),)*
                        $((stringify!($number), false),)*
                        $((stringify!($choice), false),)*
                    ],
                    sizing: $sizing,
                    speed: $speed,
                    period: [$($period,)? f64::INFINITY][0],
                    source: OnceLock::new(),
                };
                Self {
                    kind: &KIND,
                    colors: vec![$(settings.$color),*],
                    numbers: vec![
                        $(settings.$number,)*
                        $(settings.$choice.number(),)*
                    ],
                    palette: settings.palette,
                }
            }
        }
    )*

        #[cfg(test)]
        fn all() -> Vec<(&'static str, Shader)> {
            vec![$((stringify!($name), $name::new().into())),*]
        }
    };
}

choices! {
    /// What a [`GrainGradient`] colors. `Wave`, `Dots` and `Truchet`, which is made of curved
    /// tiles, go on without an end. The others are one shape in the middle.
    GrainShape { Wave = 1, Dots = 2, Truchet = 3, Corners = 4, Ripple = 5, Blob = 6, Sphere = 7 }
    /// The shape of the dots of a [`DotGrid`].
    DotShape { Circle = 0, Diamond = 1, Square = 2, Triangle = 3 }
    /// What a [`Warp`] bends: a checkerboard, stripes, or one edge between the colors.
    WarpShape { Checks = 0, Stripes = 1, Edge = 2 }
    /// What [`Dithering`] draws. `Simplex`, which is noise, `Warp` and `Dots` go on without an end.
    /// The others are one shape in the middle.
    DitheringShape { Simplex = 1, Warp = 2, Dots = 3, Wave = 4, Ripple = 5, Swirl = 6, Sphere = 7 }
    /// How [`Dithering`] turns shades into pixels: at random, or by a Bayer matrix of 2, 4 or 8
    /// pixels each way.
    DitheringPattern { Random = 1, Two = 2, Four = 3, Eight = 4 }
}

variants! {
    /// Spots of color that flow into each other.
    MeshGradient("mesh_gradient", OBJECT, speed 1., period 40. * TAU) {
        /// The spots, up to 10.
        palette: 10 [0xe0eaffff, 0x241d9aff, 0xf75092ff, 0x9f50d3ff];
        colors: {}
        numbers: {
            /// How much noise bends it, from 0 to 1.
            distortion = 0.8,
            /// How much it swirls, from 0 to 1.
            swirl = 0.1,
            /// Grain between the colors, from 0 to 1.
            grain_mixer = 0.,
            /// Black and white grain on top, from 0 to 1.
            grain_overlay = 0.,
        }
        choices: {}
    }

    /// Grainy gradients in seven shapes.
    GrainGradient("grain_gradient", OBJECT, speed 1.) {
        /// The gradient, up to 7 colors.
        palette: 7 [0x7300ffff, 0xeba8ffff, 0x00bfffff, 0x2a00ffff];
        colors: {
            /// The background.
            color_back = 0x000000ff,
        }
        numbers: {
            /// 0 for hard edges between the colors, 1 for a smooth gradient.
            softness = 0.5,
            /// Distortion between the colors, from 0 to 1.
            intensity = 0.5,
            /// Grain on top, from 0 to 1.
            noise = 0.25,
        }
        choices: {
            /// What the gradient fills.
            shape: GrainShape = GrainShape::Corners,
        }
    }

    /// A still grid of small shapes.
    DotGrid("dot_grid", PATTERN, speed 0.) {
        colors: {
            /// The background.
            color_back = 0x000000ff,
            /// The shapes.
            color_fill = 0xffffffff,
            /// The outline of the shapes, which only shows when `stroke_width` is above 0.
            color_stroke = 0xffaa00ff,
        }
        numbers: {
            /// How far a shape reaches from its middle, in pixels.
            size = 2.,
            /// Pixels from one column to the next.
            gap_x = 32.,
            /// Pixels from one row to the next.
            gap_y = 32.,
            /// The width of the outline in pixels, around the shape's size.
            stroke_width = 0.,
            /// How much the sizes vary, from 0 to 1.
            size_range = 0.,
            /// How much the opacities vary, from 0 to 1.
            opacity_range = 0.,
        }
        choices: {
            /// The shape of every dot.
            shape: DotShape = DotShape::Circle,
        }
    }

    /// Dots that each circle around their place in a grid.
    DotOrbit("dot_orbit", PATTERN, speed 1.5, period 10. * TAU) {
        /// The dots, up to 10 colors.
        palette: 10 [0xffc96bff, 0xff6200ff, 0xff2f00ff, 0x421100ff, 0x1a0000ff];
        colors: {
            /// The background.
            color_back = 0x000000ff,
        }
        numbers: {
            /// The size of the dots, from 0 to 1.
            size = 1.,
            /// How much the sizes vary, from 0 to 1.
            size_range = 0.,
            /// How far the dots move, from 0 to 1.
            spreading = 1.,
            /// How many shades each color gives, from 1 to 4.
            steps_per_color = 4.,
        }
        choices: {}
    }

    /// Fields of color bent by noise and swirls, like smoke or marble.
    Warp("warp", PATTERN, speed 1.) {
        /// The gradient, up to 10 colors.
        palette: 10 [0x121212ff, 0x9470ffff, 0x121212ff, 0x8838ffff];
        colors: {}
        numbers: {
            /// Which colors get more room: 0.5 for all the same.
            proportion = 0.45,
            /// 0 for hard edges between the colors, 1 for a smooth gradient.
            softness = 1.,
            /// How much noise bends it, from 0 to 1.
            distortion = 0.25,
            /// How much it swirls, from 0 to 1.
            swirl = 0.8,
            /// How many swirls there are on top of each other, up to 20.
            swirl_iterations = 10.,
            /// The size of the shape underneath, from 0 to 1.
            shape_scale = 0.1,
        }
        choices: {
            /// The picture that is bent.
            shape: WarpShape = WarpShape::Checks,
        }
    }

    /// Still lines, from zigzags to waves.
    Waves("waves", Sizing { scale: 0.6, ..PATTERN }, speed 0.) {
        colors: {
            /// The lines.
            color_front = 0xffbb00ff,
            /// The background.
            color_back = 0x000000ff,
        }
        numbers: {
            /// 0 for zigzags, 1 for waves, 2 and 3 for irregular ones, and anything between.
            shape = 0.,
            /// How close together the waves of a line are, from 0 to 2.
            frequency = 0.5,
            /// How high the waves of a line are, from 0 for straight lines to 1.
            amplitude = 0.5,
            /// The space between two lines, from 0 to 2.
            spacing = 1.2,
            /// How much of the picture is line, from 0 to 1.
            proportion = 0.1,
            /// 0 for sharp lines, 1 for blurred ones.
            softness = 0.,
        }
        choices: {}
    }

    /// Light on the surface of water.
    ///
    /// beUI's can also ripple an image. That isn't supported here.
    Water("water", Sizing { scale: 0.8, ..OBJECT }, speed 1.) {
        colors: {
            /// The background.
            color_back = 0x909090ff,
            /// The light.
            color_highlight = 0xffffffff,
        }
        numbers: {
            /// How strong the highlights are, from 0 to 1.
            highlights = 0.07,
            /// How strong a second layer of light is, from 0 to 1.
            layering = 0.5,
            /// How much waves bend the light, from 0 to 1.
            waves = 0.3,
            /// The size of the pattern, from 0.01 to 7.
            size = 1.,
        }
        choices: {}
    }

    /// Moving cells with borders between them.
    Voronoi("voronoi", Sizing { scale: 0.5, ..PATTERN }, speed 0.5, period TAU) {
        /// The cells, up to 5 colors.
        palette: 5 [0xff8247ff, 0xffe53dff];
        colors: {
            /// Shines from the edges of the cells when `glow` is above 0.
            color_glow = 0xffffffff,
            /// The borders.
            color_gap = 0x2e0000ff,
        }
        numbers: {
            /// How many shades each color gives, from 1 to 3.
            steps_per_color = 3.,
            /// How far the cells move, from 0 to 0.5.
            distortion = 0.4,
            /// The width of the borders, from 0 to 0.1.
            gap = 0.04,
            /// How strongly the cells shine from their edges, from 0 to 1.
            glow = 0.,
        }
        choices: {}
    }

    /// Bands of color that twist around the middle.
    Swirl("swirl", OBJECT, speed 0.32, period TAU) {
        /// The bands, up to 10 colors.
        palette: 10 [0xffd1d1ff, 0xff8a8aff, 0x660000ff];
        colors: {
            /// The background.
            color_back = 0x330000ff,
        }
        numbers: {
            /// How many bands there are, up to 15. 0 makes rings.
            band_count = 4.,
            /// How much the bands twist, from 0 for straight ones to 1.
            twist = 0.1,
            /// How far from the middle the bands begin, from 0 to 1.
            center = 0.2,
            /// Which colors get more room: 0.5 for all the same.
            proportion = 0.5,
            /// 0 for hard edges between the colors, 1 for a smooth gradient.
            softness = 0.,
            /// How fine the noise is, from 0 to 1.
            noise_frequency = 0.4,
            /// How much noise bends the bands, from 0 to 1.
            noise = 0.2,
        }
        choices: {}
    }

    /// A ring of smoke.
    SmokeRing("smoke_ring", Sizing { scale: 0.8, ..OBJECT }, speed 0.5) {
        /// The smoke, up to 10 colors.
        palette: 10 [0xffffffff];
        colors: {
            /// The background.
            color_back = 0x000000ff,
        }
        numbers: {
            /// How fine the noise is, from 0.01 to 5.
            noise_scale = 3.,
            /// How detailed the noise is, from 1 to 8.
            noise_iterations = 8.,
            /// The size of the ring, from 0 to 1.
            radius = 0.25,
            /// How far the smoke reaches out from the ring, from 0.01 to 1.
            thickness = 0.65,
            /// How much of the inside is filled, from 0 to 4.
            inner_shape = 0.7,
        }
        choices: {}
    }

    /// A still radial gradient whose focus can be off its middle.
    StaticRadialGradient("static_radial_gradient", OBJECT, speed 0.) {
        /// The gradient, up to 10 colors.
        palette: 10 [0x00bbffff, 0x00ffe1ff, 0xffffffff];
        colors: {
            /// The background.
            color_back = 0x000000ff,
        }
        numbers: {
            /// The size of the gradient, from 0 to 3.
            radius = 0.8,
            /// How far the focus is from the middle, from 0 to 3.
            focal_distance = 0.99,
            /// Where the focus is, in degrees.
            focal_angle = 0.,
            /// How the gradient fades, from -1 to 1. 0 is linear.
            falloff = 0.24,
            /// 0 for hard stripes, 1 for a smooth gradient.
            mixing = 0.5,
            /// How wavy it is, from 0 to 1.
            distortion = 0.,
            /// Where it is wavy, from -1 to 1.
            distortion_shift = 0.,
            /// How many waves there are, up to 20.
            distortion_freq = 12.,
            /// Grain between the colors, from 0 to 1.
            grain_mixer = 0.,
            /// Black and white grain on top, from 0 to 1.
            grain_overlay = 0.,
        }
        choices: {}
    }

    /// A glowing web of soft lines.
    NeuroNoise("neuro_noise", PATTERN, speed 1., period 2. * TAU) {
        colors: {
            /// The highlights.
            color_front = 0xffffffff,
            /// The lines.
            color_mid = 0x47a6ffff,
            /// The background.
            color_back = 0x000000ff,
        }
        numbers: {
            /// How bright the crossings are, from 0 to 1.
            brightness = 0.05,
            /// How dark it is between the lines, from 0 to 1.
            contrast = 0.3,
        }
        choices: {}
    }

    /// Balls that merge as they meet.
    Metaballs("metaballs", OBJECT, speed 1.) {
        /// The balls, up to 8 colors.
        palette: 8 [0x6e33ccff, 0xff5500ff, 0xffc105ff, 0xffc800ff, 0xf585ffff];
        colors: {
            /// The background.
            color_back = 0x000000ff,
        }
        numbers: {
            /// How many balls there are, from 1 to 20.
            count = 10.,
            /// How large the balls are, from 0 to 1.
            size = 0.83,
        }
        choices: {}
    }

    /// Rays of light from one point.
    GodRays("god_rays", Sizing { offset: [0., -0.55], ..OBJECT }, speed 0.75) {
        /// The rays, up to 5 colors.
        palette: 5 [0xa600ff6e, 0x6200fff0, 0xffffffff, 0x33fff5ff];
        colors: {
            /// The background.
            color_back = 0x000000ff,
            /// Laid over the rays, as strong as `bloom`.
            color_bloom = 0x0000ffff,
        }
        numbers: {
            /// How many rays there are, from 0 to 1.
            density = 0.3,
            /// 0 for long rays, 1 for short ones.
            spotty = 0.3,
            /// How bright the middle is, from 0 to 1.
            mid_intensity = 0.4,
            /// How large the light in the middle is, from 0 to 1.
            mid_size = 0.2,
            /// How strong the rays are, from 0 to 1.
            intensity = 0.8,
            /// 0 lays the rays over each other, 1 adds up their light.
            bloom = 0.4,
        }
        choices: {}
    }

    /// A spiral of one line.
    Spiral("spiral", PATTERN, speed 1., period TAU) {
        colors: {
            /// The background.
            color_back = 0x001429ff,
            /// The line.
            color_front = 0x79d1ffff,
        }
        numbers: {
            /// How the turns get closer further out, from 0 to 1, where they don't.
            density = 1.,
            /// How much the turns are pushed out of shape, from 0 to 1.
            distortion = 0.,
            /// How much of the picture is line, from 0 to 1.
            stroke_width = 0.5,
            /// How much thinner the line gets further out, from 0 to 1.
            stroke_taper = 0.,
            /// How much thicker the line is in the middle, from 0 to 1.
            stroke_cap = 0.,
            /// How much noise bends the line, from 0 to 1.
            noise = 0.,
            /// How fine the noise is, from 0 to 1.
            noise_frequency = 0.,
            /// 0 for a sharp line, 1 for a blurred one.
            softness = 0.,
        }
        choices: {}
    }

    /// Moving shapes in two colors and visible pixels.
    Dithering("dithering", Sizing { scale: 0.6, ..PATTERN }, speed 1.) {
        colors: {
            /// The background.
            color_back = 0x000000ff,
            /// The shape.
            color_front = 0x00b2ffff,
        }
        numbers: {
            /// The size of the visible pixels.
            size = 2.,
        }
        choices: {
            /// What moves in the front color.
            shape: DitheringShape = DitheringShape::Sphere,
            /// How the pixels of the two colors mix.
            pattern: DitheringPattern = DitheringPattern::Four,
        }
    }

    /// Lights that run along a border.
    PulsingBorder("pulsing_border", Sizing { scale: 0.6, ..OBJECT }, speed 1.) {
        /// The lights, up to 5 colors.
        palette: 5 [0x0dc1fdff, 0xd915efff, 0xff3f2ecc];
        colors: {
            /// The background.
            color_back = 0x000000ff,
        }
        numbers: {
            /// How round the corners are, from 0 to 1.
            roundness = 0.25,
            /// How thick the border is, from 0 to 1.
            thickness = 0.1,
            /// The space left of the border, from 0 to 1.
            margin_left = 0.,
            /// The space right of the border, from 0 to 1.
            margin_right = 0.,
            /// The space above the border, from 0 to 1.
            margin_top = 0.,
            /// The space below the border, from 0 to 1.
            margin_bottom = 0.,
            /// 0 for a sharp border, 1 for a blurred one.
            softness = 0.75,
            /// How strong the lights are, from 0 to 1.
            intensity = 0.2,
            /// 0 lays the lights over each other, 1 adds them up.
            bloom = 0.25,
            /// How many lights each color has. More than 4 look like 4.
            spots = 5.,
            /// How long the lights are, from 0 to 1.
            spot_size = 0.5,
            /// How much it beats like a heart, from 0 to 1.
            pulse = 0.25,
            /// Smoke around the border, from 0 to 1.
            smoke = 0.3,
            /// How large the smoke is, from 0 to 1.
            smoke_size = 0.6,
        }
        choices: {
            /// Keeps the border square instead of following the element's shape.
            square: bool = false,
        }
    }

    /// Translucent panels that turn around an axis.
    ColorPanels("color_panels", Sizing { scale: 0.8, ..OBJECT }, speed 0.5, period 50.) {
        /// The panels, up to 7 colors.
        palette: 7 [0xff9d00ff, 0xfd4f30ff, 0x809bffff, 0x6d2effff, 0x333affff, 0xf15cffff, 0xffd557ff];
        colors: {
            /// The background.
            color_back = 0x000000ff,
        }
        numbers: {
            /// Slants one side of the panels, from -1 to 1.
            angle1 = 0.,
            /// Slants the other side of the panels, from -1 to 1.
            angle2 = 0.,
            /// How long the panels are, from 0 to 3.
            length = 1.1,
            /// Blurs the sides of the panels, from 0 to 0.5.
            blur = 0.,
            /// How transparent the panels are at the axis, from 0 to 1.
            fade_in = 1.,
            /// How transparent the panels are at the viewer, from 0 to 1.
            fade_out = 0.3,
            /// How close the panels are, from 0.25 to 7.
            density = 3.,
            /// How much a panel takes on the next one's color, from 0 to 1.
            gradient = 0.,
        }
        choices: {
            /// Highlights the edges of the panels.
            edges: bool = false,
        }
    }

    /// Spots of color blended into each other, standing still.
    StaticMeshGradient("static_mesh_gradient", Sizing { rotation: 270., ..OBJECT }, speed 0.) {
        /// The spots, up to 10.
        palette: 10 [0xffad0aff, 0x6200ffff, 0xe2a3ffff, 0xff99fdff];
        colors: {}
        numbers: {
            /// Where the spots are: a seed from 0 to 100.
            positions = 2.,
            /// How much waves bend it sideways, from 0 to 1.
            wave_x = 1.,
            /// Where those waves start, from 0 to 1.
            wave_x_shift = 0.6,
            /// How much waves bend it up and down, from 0 to 1.
            wave_y = 1.,
            /// Where those waves start, from 0 to 1.
            wave_y_shift = 0.21,
            /// 0 for hard edges between the colors, 1 for a gradual blend.
            mixing = 0.93,
            /// Grain between the colors, from 0 to 1.
            grain_mixer = 0.,
            /// Black and white grain on top, from 0 to 1.
            grain_overlay = 0.,
        }
        choices: {}
    }

    /// Smooth curves of flat color.
    SimplexNoise("simplex_noise", Sizing { scale: 0.6, ..PATTERN }, speed 0.5) {
        /// The colors in the order the curves take them, up to 10.
        palette: 10 [0x4449cfff, 0xffd1e0ff, 0xf94446ff, 0xffd36bff, 0xffffffff];
        colors: {}
        numbers: {
            /// How many shades each color gives, from 1 to 10.
            steps_per_color = 2.,
            /// 0 for hard edges between the colors, 1 for a smooth gradient.
            softness = 0.,
        }
        choices: {}
    }

    /// Perlin noise in two colors.
    PerlinNoise("perlin_noise", PATTERN, speed 0.5) {
        colors: {
            /// The shapes.
            color_front = 0xfccff7ff,
            /// The background.
            color_back = 0x632ad5ff,
        }
        numbers: {
            /// How much of it is the front color, from 0 to 1.
            proportion = 0.35,
            /// 0 for hard edges between the colors, 1 for a smooth gradient.
            softness = 0.1,
            /// How detailed it is, from 1 to 8.
            octave_count = 1.,
            /// How strong the details are, from 0.3 to 1.
            persistence = 1.,
            /// How fine the details are, from 1.5 to 10.
            lacunarity = 1.5,
        }
        choices: {}
    }
}

impl PulsingBorder {
    /// The space on all sides of the border, from 0 to 1.
    pub fn margin(self, margin: f32) -> Self {
        self.margin_left(margin)
            .margin_right(margin)
            .margin_top(margin)
            .margin_bottom(margin)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{prelude::*, shader_background::ShaderBackground};
    use std::time::Duration;

    struct Page(Box<dyn Fn() -> AnyElement>);

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child((self.0)())
        }
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn every_variant_was_compiled_with_the_library() {
        for (name, shader) in all() {
            let key = beui_shaders::key(&shader.kind.source(), false);
            let mut compiled = crate::SHADERS.iter();
            assert!(compiled.any(|shader| shader.key == key), "{name}");
        }
    }

    /// `count` frames of what `page` shows, `after` the first one.
    fn pictures<E: IntoElement>(
        after: Duration,
        count: usize,
        page: impl Fn() -> E + 'static,
    ) -> Vec<Vec<u8>> {
        let mut cx = beui_enhance::headless_app(std::sync::Arc::new(()));
        cx.update(crate::init);
        let page = Page(Box::new(move || page().into_any_element()));
        let window = cx.open_window(size(px(64.), px(64.)), |_, cx| cx.new(|_| page));
        let window = window.unwrap().into();
        cx.run_until_parked();
        cx.advance_clock(after);
        let frames = (0..count).map(|_| {
            cx.advance_clock(Duration::from_millis(16));
            let frame = |_, window: &mut Window, cx: &mut App| window.simulate_next_frame(cx);
            cx.update_window(window, frame).unwrap();
            cx.capture_screenshot(window).unwrap().into_raw()
        });
        frames.collect()
    }

    /// How far apart two pictures are, in steps of the 255 that a color has.
    fn apart(a: &[u8], b: &[u8]) -> f32 {
        let apart = a.iter().zip(b).map(|(a, b)| f32::from(a.abs_diff(*b)));
        apart.sum::<f32>() / a.len() as f32
    }

    #[test]
    fn a_shader_with_a_period_looks_the_same_after_it() {
        for (index, (name, shader)) in all().into_iter().enumerate() {
            let period = shader.kind.period as f32;
            if period.is_infinite() {
                continue;
            }
            let picture = |time| {
                let page = move || {
                    let (_, shader) = all().swap_remove(index);
                    let uniforms = shader.uniforms(time, &shader.kind.sizing);
                    crate::shader(shader.kind.source())
                        .uniforms(uniforms)
                        .size_full()
                };
                pictures(Duration::ZERO, 1, page).remove(0)
            };
            let start = picture(2.);
            let after = apart(&start, &picture(2. + period));
            let between = apart(&start, &picture(2. + period / 5.));
            assert!(after < 0.01 && between > 1., "{name}: {after}, {between}");
        }
    }

    #[test]
    fn it_moves_in_every_frame_after_days() {
        let days = Duration::from_secs(4 * 24 * 3600);
        let spiral = || ShaderBackground::new("spiral", Spiral::new()).size_full();
        let pictures = pictures(days, 20, spiral);
        let still = pictures.windows(2).filter(|pair| pair[0] == pair[1]);
        assert_eq!(still.count(), 0);
    }

    /// Nothing shows of one that doesn't compile, which depends on the system.
    #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
    #[test]
    fn every_shader_is_drawn() {
        let picture = |index: usize| {
            let page = move || {
                let shader = all().into_iter().nth(index);
                div().size_full().children(
                    shader.map(|(name, shader)| ShaderBackground::new(name, shader).size_full()),
                )
            };
            pictures(Duration::ZERO, 1, page)
        };
        let nothing = picture(usize::MAX);
        let missing: Vec<_> = (all().into_iter().enumerate())
            .filter(|(index, _)| picture(*index) == nothing)
            .map(|(_, (name, _))| name)
            .collect();
        assert!(missing.is_empty(), "{missing:?}");
    }

    /// A setting that no shader reads is a typo here or there.
    #[test]
    fn every_setting_is_used_by_its_shader() {
        for (name, shader) in all() {
            for (uniform, _) in shader.kind.uniforms {
                assert!(
                    shader.kind.body.contains(&format!("u_{uniform}()")),
                    "{name}: {uniform}"
                );
            }
        }
    }
}

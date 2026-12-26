//! Animated backgrounds drawn by shaders.
//!
//! The shaders are Paper Shaders', translated to WGSL. Their license is next to them, in
//! `shader_background/paper`.

mod variants;

pub use variants::*;

use crate::prelude::*;
use gpui::{Bounds, Corners, Rgba};
use std::sync::OnceLock;

/// How a shader's box fits the element. Without a world size the two are the same, except that
/// the variants with one shape in the middle draw it in a square.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderFit {
    /// The box keeps its [`world_size`](ShaderBackground::world_size), however large the element
    /// is.
    None,
    /// The box is as large as it can be without reaching past the element.
    Contain,
    /// The box is just large enough to leave none of the element out.
    Cover,
}

/// Fills its place with one of the shaders, such as a [`MeshGradient`], and moves it.
///
/// It fills its parent unless it is given a size, and takes children, which go on top. With
/// reduced motion it stands still, and out of sight too.
///
/// ```
/// # use beui::{prelude::*, shader_background::{MeshGradient, ShaderBackground}};
/// ShaderBackground::new(
///     "background",
///     MeshGradient::new().colors([rgb(0xe0eaff), rgb(0x241d9a), rgb(0xf75092)]).swirl(0.3),
/// )
/// .speed(0.4);
/// ```
#[derive(IntoElement)]
pub struct ShaderBackground {
    id: ElementId,
    shader: Shader,
    sizing: Sizing,
    speed: f32,
    frame: f32,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

/// Where the shader draws in its box.
#[derive(Clone, Copy)]
struct Sizing {
    fit: ShaderFit,
    scale: f32,
    rotation: f32,
    origin: [f32; 2],
    offset: [f32; 2],
    world: [f32; 2],
}

/// Shaders with a shape in the middle.
const OBJECT: Sizing = Sizing {
    fit: ShaderFit::Contain,
    scale: 1.,
    rotation: 0.,
    origin: [0.5; 2],
    offset: [0.; 2],
    world: [0.; 2],
};
/// Shaders that go on for ever.
const PATTERN: Sizing = Sizing {
    fit: ShaderFit::None,
    ..OBJECT
};

/// What all shaders of one variant share.
struct Kind {
    body: &'static str,
    /// The names of the uniforms after the first three, and whether each is a color.
    uniforms: &'static [(&'static str, bool)],
    sizing: Sizing,
    speed: f32,
    source: OnceLock<SharedString>,
}

/// A variant of [`ShaderBackground`] with its settings. Made from [`MeshGradient`] and the others.
pub struct Shader {
    kind: &'static Kind,
    /// In the order of the kind's uniforms, colors first.
    colors: Vec<Rgba>,
    numbers: Vec<f32>,
    palette: Vec<Rgba>,
}

impl ShaderBackground {
    /// `shader` is one of the variants with its settings, such as `Warp::new()`, or
    /// `Warp::new().swirl(0.2)`. `id` is unique among its siblings.
    pub fn new(id: impl Into<ElementId>, shader: impl Into<Shader>) -> Self {
        let shader = shader.into();
        Self {
            id: id.into(),
            sizing: shader.kind.sizing,
            speed: shader.kind.speed,
            frame: 0.,
            shader,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// How fast it moves: 0 stops it, and below 0 it runs backwards. Every variant has its own
    /// default. The still ones, such as [`DotGrid`], ignore this.
    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }

    /// The moment to start at, in milliseconds. Changing it jumps there.
    pub fn frame(mut self, frame: f32) -> Self {
        self.frame = frame;
        self
    }

    /// How the shader's box fits the element. Every variant has its own default:
    /// [`ShaderFit::None`] for patterns without an end, and [`ShaderFit::Contain`] for the others.
    pub fn fit(mut self, fit: ShaderFit) -> Self {
        self.sizing.fit = fit;
        self
    }

    /// Zooms the picture: 2 makes it twice as large. Every variant has its own default.
    pub fn scale(mut self, scale: f32) -> Self {
        self.sizing.scale = scale;
        self
    }

    /// Turns the picture, in degrees.
    pub fn rotation(mut self, degrees: f32) -> Self {
        self.sizing.rotation = degrees;
        self
    }

    /// The point of the box that stays put as the element changes size, from 0 to 1. The middle
    /// by default.
    pub fn origin(mut self, x: f32, y: f32) -> Self {
        self.sizing.origin = [x, y];
        self
    }

    /// Moves the picture, as a fraction of its box, from -1 to 1.
    pub fn offset(mut self, x: f32, y: f32) -> Self {
        self.sizing.offset = [x, y];
        self
    }

    /// The box's size in pixels, before it is fitted. 0 follows the element.
    pub fn world_size(mut self, width: f32, height: f32) -> Self {
        self.sizing.world = [width, height];
        self
    }
}

impl ParentElement for ShaderBackground {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for ShaderBackground {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The animation's time, which changes of speed don't make jump.
#[derive(Clone, Copy, PartialEq)]
struct Clock {
    /// Milliseconds.
    time: f64,
    speed: f32,
    started_at: f32,
    now: f64,
}

impl Clock {
    fn start(frame: f32, speed: f32, now: f64) -> Self {
        Self {
            time: frame.into(),
            speed,
            started_at: frame,
            now,
        }
    }

    fn step(self, frame: f32, speed: f32, now: f64) -> Self {
        if frame != self.started_at {
            return Self::start(frame, speed, now);
        }
        Self {
            time: self.time + (now - self.now) * 1000. * f64::from(self.speed),
            speed,
            now,
            ..self
        }
    }
}

impl RenderOnce for ShaderBackground {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let still = self.shader.kind.speed == 0.;
        let speed = if motion::reduced_motion(cx) || still {
            0.
        } else {
            self.speed
        };
        let now = motion::now(cx);
        // Another variant starts from the beginning.
        let variant = std::ptr::from_ref(self.shader.kind).addr();
        let time = window.with_id(self.id, |window| {
            let clock = window.use_keyed_state(("clock", variant), cx, |_, _| {
                Clock::start(self.frame, speed, now)
            });
            clock.update(cx, |clock, _| {
                *clock = clock.step(self.frame, speed, now);
                clock.time / 1000.
            })
        });
        // Scrolled out of sight it stands still.
        let clockwork = (speed != 0.).then(|| {
            let turn = |bounds: Bounds<Pixels>, window: &mut Window, _: &mut App| {
                let seen = bounds.intersect(&window.content_mask().bounds).size;
                if seen.width > px(0.) && seen.height > px(0.) {
                    window.request_animation_frame();
                }
            };
            gpui::canvas(turn, |_, _, _, _| {}).cover()
        });

        let radii = &self.style.corner_radii;
        let radii = [
            radii.top_left,
            radii.top_right,
            radii.bottom_right,
            radii.bottom_left,
        ]
        .map(|radius| radius.map_or(px(0.), |radius| radius.to_pixels(window.rem_size())));
        let canvas = crate::shader(self.shader.kind.source())
            .uniforms(self.shader.uniforms(time as f32, &self.sizing))
            .size_full();
        let mut background = div().relative().size_full();
        background.style().refine(&self.style);
        let canvas = div().cover().child(if radii == [px(0.); 4] {
            canvas.into_any_element()
        } else {
            let [top_left, top_right, bottom_right, bottom_left] = radii;
            effect(canvas)
                .rounded(Corners {
                    top_left,
                    top_right,
                    bottom_right,
                    bottom_left,
                })
                .clip()
                .into_any_element()
        });
        background
            .children(clockwork)
            .child(canvas)
            .children(self.children)
    }
}

/// Uniforms every shader has, before its own.
const HEADER: usize = 3;

impl Kind {
    /// The whole shader: what is shared, a function for each uniform, and the variant itself.
    fn source(&self) -> SharedString {
        let build = || {
            let mut source = include_str!("shader_background/paper/common.wgsl").to_string();
            let colors = self.uniforms.iter().filter(|(_, color)| *color).count();
            let (mut color, mut number) = (0, 0);
            for (name, is_color) in self.uniforms {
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
            source += &format!(
                "fn u_colors(i: i32) -> vec4<f32> {{ return uniforms[{palette} + i]; }}\n"
            );
            if self.body.contains("noise_texture") || self.body.contains("texture_noise") {
                source += include_str!("shader_background/paper/noise.wgsl");
                source += noise_table();
            }
            source += self.body;
            source.into()
        };
        self.source.get_or_init(build).clone()
    }
}

impl Shader {
    fn uniforms(&self, time: f32, sizing: &Sizing) -> Vec<[f32; 4]> {
        let fit = match sizing.fit {
            ShaderFit::None => 0.,
            ShaderFit::Contain => 1.,
            ShaderFit::Cover => 2.,
        };
        let count = self.palette.len() as f32;
        let ([x, y], [dx, dy], [width, height]) = (sizing.origin, sizing.offset, sizing.world);
        let mut uniforms = vec![
            [time, fit, sizing.scale, sizing.rotation.to_radians()],
            [x, y, dx, dy],
            [width, height, count, 0.],
        ];
        let rgba = |color: &Rgba| [color.r, color.g, color.b, color.a];
        uniforms.extend(self.colors.iter().map(rgba));
        uniforms.extend(self.numbers.chunks(4).map(|chunk| {
            let mut four = [0.; 4];
            four[..chunk.len()].copy_from_slice(chunk);
            four
        }));
        uniforms.extend(self.palette.iter().map(rgba));
        uniforms
    }
}

/// The original's noise texture is 128 pixels wide and only ever sampled at multiples of 1/100,
/// with linear filtering. This is what it gives there, as WGSL.
fn noise_table() -> &'static str {
    static TABLE: OnceLock<String> = OnceLock::new();
    TABLE.get_or_init(|| {
        const SIZE: usize = 128;
        // A palette of 256 colors, then the pixels.
        let (palette, pixels) = include_bytes!("shader_background/paper/noise.bin").split_at(768);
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

#[cfg(test)]
mod tests {
    use super::*;

    struct Stage {
        top: f32,
        still: bool,
    }

    impl gpui::Render for Stage {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let background = if self.still {
                ShaderBackground::new("background", DotGrid::new())
            } else {
                ShaderBackground::new("background", Warp::new())
            };
            let place = div().absolute().top(px(self.top)).size(px(100.));
            div()
                .size_full()
                .overflow_hidden()
                .child(place.child(background))
        }
    }

    #[gpui::test]
    fn it_only_draws_while_it_moves_and_shows(cx: &mut gpui::TestAppContext) {
        cx.update(crate::init);
        let (stage, cx) = cx.add_window_view(|_, _| Stage {
            top: 0.,
            still: false,
        });
        let mut busy = |top, still, reduced| {
            stage.update(cx, |stage, cx| {
                (stage.top, stage.still) = (top, still);
                cx.set_reduce_motion(reduced);
                cx.notify();
            });
            cx.run_until_parked();
            let mut frames = 0;
            for _ in 0..5 {
                frames += usize::from(cx.update(|window, cx| window.simulate_next_frame(cx)) > 0);
                cx.run_until_parked();
            }
            frames
        };
        assert_eq!(busy(0., false, false), 5);
        assert!(busy(-100., false, false) <= 1);
        assert_eq!(busy(-99., false, false), 5);
        assert!(busy(0., true, false) <= 1);
        assert_eq!(busy(0., true, false), 0);
        assert_eq!(busy(0., false, true), 0);
    }

    #[test]
    fn a_new_speed_continues_from_the_same_moment() {
        let clock = Clock::start(500., 2., 10.);
        let slower = clock.step(500., 0.5, 11.);
        assert_eq!(slower.time, 2500.);
        assert_eq!(slower.step(500., 0.5, 13.).time, 3500.);
        assert_eq!(slower.step(0., 0.5, 13.).time, 0.);
    }

    #[test]
    fn uniforms_are_where_the_shader_reads_them() {
        let shader: Shader = Voronoi::new()
            .colors([rgb(0xff0000), rgb(0x00ff00)])
            .color_gap(rgb(0x0000ff))
            .gap(0.07)
            .into();
        let source = shader.kind.source();
        let uniforms = shader.uniforms(1., &shader.kind.sizing);
        let at = |name: &str| -> usize {
            let (_, rest) = source.split_once(&format!("fn {name}(")).unwrap();
            let (_, rest) = rest.split_once("uniforms[").unwrap();
            rest.split([']', ' ']).next().unwrap().parse().unwrap()
        };
        assert_eq!(uniforms[at("u_color_gap")], [0., 0., 1., 1.]);
        assert_eq!(uniforms[at("u_colors")], [1., 0., 0., 1.]);
        assert_eq!(uniforms[at("u_colors") + 1], [0., 1., 0., 1.]);
        assert!(uniforms[at("u_gap")].contains(&0.07));
        assert_eq!(uniforms[2][2], 2.);
    }

    #[test]
    fn a_palette_is_never_empty_or_too_long() {
        let none = Voronoi::new().colors([] as [Rgba; 0]);
        assert_eq!(Shader::from(none).palette.len(), 1);
        let many = Voronoi::new().colors([rgb(0xffffff); 9]);
        assert_eq!(Shader::from(many).palette.len(), 5);
    }
}

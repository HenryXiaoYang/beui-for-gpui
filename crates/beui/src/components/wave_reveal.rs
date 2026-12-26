//! Wave Reveal.

mod layer;
mod shaders;

use crate::{
    Filter, Transform,
    interaction::BoundsTracker,
    prelude::*,
    shader,
    vector::{Placement, SvgPath, drawing},
};
use gpui::{AbsoluteLength, Bounds, FocusHandle, Rgba};
use layer::{Layer, LayerState};
use std::{
    f32::consts::{PI, TAU},
    rc::Rc,
};

/// The shape of the wave's front, and where it leaves from when nothing was pressed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WaveRevealType {
    /// A wide arc that travels up or down, from the bottom edge.
    #[default]
    Vertical,
    /// A tall arc that travels sideways, from the left edge.
    Horizontal,
    /// A ring from the centre, wherever the press was.
    Center,
}

type OnRevealComplete = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Carries one screen into the next with a colorful wave. The card pulls toward what was pressed,
/// the wave leaves from there and bends the screens as it passes, and its color lingers on the
/// edges.
///
/// The first screen is its child and the second its [`revealed_content`](Self::revealed_content).
/// Both get the size of the larger one, and are clipped to its rounded corners. Inside another
/// element's [`effect`], give it an opaque background, because the wave can't blur what is behind
/// that.
///
/// ```
/// # use beui::{prelude::*, wave_reveal::WaveReveal};
/// # let upgraded = false;
/// WaveReveal::new("plan")
///     .revealed(upgraded)
///     .child(text("Upgrade to Pro"))
///     .revealed_content(text("You're now on Pro"));
/// ```
#[derive(IntoElement)]
pub struct WaveReveal {
    id: ElementId,
    children: Vec<AnyElement>,
    revealed_content: Option<AnyElement>,
    revealed: bool,
    kind: WaveRevealType,
    source: Option<BoundsTracker>,
    duration: f32,
    colors: Vec<Hsla>,
    distortion: f32,
    on_reveal_complete: Option<OnRevealComplete>,
    style: StyleRefinement,
}

impl WaveReveal {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            children: Vec::new(),
            revealed_content: None,
            revealed: false,
            kind: WaveRevealType::default(),
            source: None,
            duration: 1.6,
            colors: Vec::new(),
            distortion: 26.,
            on_reveal_complete: None,
            style: StyleRefinement::default(),
        }
    }

    /// The screen the wave carries in when [`revealed`](Self::revealed) turns on.
    pub fn revealed_content(mut self, content: impl IntoElement) -> Self {
        self.revealed_content = Some(content.into_any_element());
        self
    }

    /// Which screen shows. Every change plays the wave towards the other one.
    pub fn revealed(mut self, revealed: bool) -> Self {
        self.revealed = revealed;
        self
    }

    pub fn kind(mut self, kind: WaveRevealType) -> Self {
        self.kind = kind;
        self
    }

    /// The element the wave leaves from, such as a confirm button. Without it the wave leaves from
    /// the last press inside.
    pub fn source(mut self, source: &BoundsTracker) -> Self {
        self.source = Some(source.clone());
        self
    }

    /// How long the wave takes to cross the screen, in seconds: 1.6 by default. Gathering before
    /// it and the glow after it take about 1.3 more.
    pub fn duration(mut self, seconds: f32) -> Self {
        self.duration = seconds;
        self
    }

    /// Colors of the wave and of the glow it leaves on the edges: amber, sky, pink, peach and cyan
    /// by default. It takes up to 64.
    pub fn colors(mut self, colors: impl IntoIterator<Item = impl Into<Hsla>>) -> Self {
        self.colors = colors
            .into_iter()
            .take(MAX_COLORS)
            .map(Into::into)
            .collect();
        self
    }

    /// How far the wave swells the screens under it, in pixels. 26 by default, and 0 turns it off.
    pub fn distortion(mut self, distance: f32) -> Self {
        self.distortion = distance;
        self
    }

    /// Called when a wave finishes, with the `revealed` it carried in.
    pub fn on_reveal_complete(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_reveal_complete = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for WaveReveal {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for WaveReveal {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

const COLORS: [u32; 5] = [0xffc915, 0x7ec4ff, 0xeb64a0, 0xffb07a, 0x7fd9ee];
const MAX_COLORS: usize = 64;

/// The card pulls toward the source and gathers light there, in seconds.
const GATHER: f32 = 0.42;
/// How long the glow on the edges stays after the front has left.
const LINGER: f32 = 0.9;
const REDUCED: f32 = 0.2;
const PULL: f32 = 0.962;
/// Width of the soft seam between the screens.
const SEAM: f32 = 24.;
/// Travel past the farthest corner, so that the color fully leaves.
const OVERSHOOT: f32 = 140.;
/// How much wider or taller an arc is than it is deep.
const ARC: f32 = 1.45;
const BLUR: f32 = 8.;
/// Where the front sits in the lens, as a share of its radius.
const LENS_FRONT: f32 = 0.8;
const DOTS: usize = 26;
const SPARKS: usize = 44;
const SPARK_LIFE: f32 = 0.9;
/// Side of the light that gathers at the source.
const LIGHT: f32 = 112.;
/// In beUI the swell, the tints and the thick part of the glow follow the front one frame late,
/// because of the order in which `motion` updates its values.
const LATE: f32 = 1. / 60.;
/// How long after a press the wave still leaves from there, in seconds.
const PRESS: f64 = 1.5;

/// Leaves briskly and eases as it reaches the far edge, like a wave spreading from a touch.
const WAVE: Ease = Ease(0.3, 0.1, 0.3, 1.);

fn smooth(from: f32, to: f32, value: f32) -> f32 {
    let x = ((value - from) / (to - from)).clamp(0., 1.);
    x * x * (3. - 2. * x)
}

/// A point of light drawn toward the source.
#[derive(Clone, Copy, Debug)]
struct Dot {
    angle: f32,
    reach: f32,
    delay: f32,
    size: f32,
    color: Hsla,
}

/// A point of light thrown off the front.
#[derive(Clone, Copy, Debug)]
struct Spark {
    at: f32,
    angle: f32,
    drift: f32,
    size: f32,
    color: Hsla,
}

/// Where a wave leaves from and how far it goes, in pixels from the screens' top left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Course {
    origin: [f32; 2],
    /// The ellipse's proportions.
    arc: [f32; 2],
    reach: f32,
    duration: f32,
}

impl Course {
    fn new(kind: WaveRevealType, size: [f32; 2], from: Option<[f32; 2]>, duration: f32) -> Self {
        let [width, height] = size;
        let (fallback, arc) = match kind {
            WaveRevealType::Vertical => ([width / 2., height], [ARC, 1.]),
            WaveRevealType::Horizontal => ([0., height / 2.], [1., ARC]),
            WaveRevealType::Center => ([width / 2., height / 2.], [1., 1.]),
        };
        let origin = from
            .filter(|_| kind != WaveRevealType::Center)
            .unwrap_or(fallback);
        let far = [[0., 0.], [width, 0.], [0., height], [width, height]]
            .map(|[x, y]| ((x - origin[0]) / arc[0]).hypot((y - origin[1]) / arc[1]))
            .into_iter()
            .fold(0., f32::max);
        Self {
            origin,
            arc,
            reach: far + OVERSHOOT,
            duration: duration.max(0.01),
        }
    }

    /// The whole run, in seconds.
    fn length(&self) -> f32 {
        GATHER + self.duration + LINGER
    }

    /// How far the front has traveled, from 0 to 1.
    fn front(&self, time: f32) -> f32 {
        WAVE.at(((time - GATHER) / self.duration).clamp(0., 1.))
    }

    /// A point at `distance` from the origin, on the ellipse.
    fn point(&self, angle: f32, distance: f32) -> [f32; 2] {
        let (sin, cos) = angle.sin_cos();
        [
            self.origin[0] + cos * distance * self.arc[0],
            self.origin[1] + sin * distance * self.arc[1],
        ]
    }
}

/// The wave at one moment.
#[derive(Clone, Copy, Debug)]
struct Moment {
    time: f32,
    radius: f32,
    /// Opacity of the color, of its bright core, and of the glow on the edges.
    band: f32,
    core: f32,
    rim: f32,
    /// Strength of the swell.
    energy: f32,
    gather: f32,
    gather_scale: f32,
}

impl Moment {
    fn new(course: &Course, time: f32) -> Self {
        let progress = ((time - GATHER) / course.duration).clamp(0., 1.);
        let radius = (course.front(time) * course.reach).max(0.5);
        let released = smooth(GATHER, GATHER + 0.14, time);
        let band = released * (1. - smooth(0.62, 1., progress));
        let gathered = smooth(0., GATHER, time);
        Self {
            time,
            radius,
            band,
            // Lights once the front has room, or the first frames would be a white disc.
            core: band * smooth(24., 110., radius),
            rim: released * (1. - smooth(0., LINGER, time - GATHER - course.duration)),
            energy: released * (1. - smooth(0.45, 1., progress)),
            gather: 0.55 * gathered * (1. - smooth(GATHER, GATHER + 0.3, time)),
            gather_scale: 0.55 + 0.45 * gathered,
        }
    }
}

#[derive(Clone)]
struct Run {
    id: usize,
    target: bool,
    /// Seconds on the app's clock.
    started: f64,
    course: Course,
    dots: Rc<[Dot]>,
    sparks: Rc<[Spark]>,
}

struct State {
    revealed: bool,
    /// The settled screen. A run carries the other one in.
    shown: bool,
    run: Option<Run>,
    runs: usize,
    /// The last press, in window coordinates, and when it was.
    press: Option<(gpui::Point<Pixels>, f64)>,
}

fn lights(colors: &[Hsla], duration: f32, cx: &mut App) -> (Rc<[Dot]>, Rc<[Spark]>) {
    let mut random = || crate::env::random(cx);
    let dots = (0..DOTS)
        .map(|index| Dot {
            angle: index as f32 / DOTS as f32 * TAU + random() * 0.4,
            reach: 46. + random() * 90.,
            delay: random() * GATHER * 0.45,
            size: 1. + random(),
            color: colors[index % colors.len()],
        })
        .collect();
    let sparks = (0..SPARKS)
        .map(|index| Spark {
            at: GATHER + random() * duration * 0.7,
            angle: random() * TAU,
            drift: 14. + random() * 30.,
            size: 0.7 + random() * 1.1,
            color: match index % 3 {
                0 => gpui::white(),
                _ => colors[index % colors.len()],
            },
        })
        .collect();
    (dots, sparks)
}

impl RenderOnce for WaveReveal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let reduce = motion::reduced_motion(cx);
        let now = motion::now(cx);
        let colors = if self.colors.is_empty() {
            COLORS.map(|color| rgb(color).into()).to_vec()
        } else {
            self.colors
        };
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let state = window.use_keyed_state("state", cx, |_, _| State {
                revealed: self.revealed,
                shown: self.revealed,
                run: None,
                runs: 0,
                press: None,
            });
            let bounds = bounds_tracker("bounds", window, cx);
            let focus =
                window.use_keyed_state("focus", cx, |_, cx| [cx.focus_handle(), cx.focus_handle()]);
            let focus = focus.read(cx).clone();

            if state.read(cx).revealed != self.revealed {
                let stage = bounds.get(cx).unwrap_or_default();
                let source = self.source.as_ref().and_then(|source| source.get(cx));
                let from = source.map(|source| source.center()).or_else(|| {
                    let (at, when) = state.read(cx).press?;
                    (now - when < PRESS).then_some(at)
                });
                let from = from.map(|at| {
                    let at = at - stage.origin;
                    [f32::from(at.x), f32::from(at.y)]
                });
                let size = [stage.size.width, stage.size.height].map(f32::from);
                let (dots, sparks) = lights(&colors, self.duration, cx);
                state.update(cx, |state, _| {
                    state.revealed = self.revealed;
                    state.press = None;
                    state.runs += 1;
                    state.run = Some(Run {
                        id: state.runs,
                        target: self.revealed,
                        started: now,
                        course: Course::new(self.kind, size, from, self.duration),
                        dots,
                        sparks,
                    });
                });
                hand_over_focus(&focus, self.revealed, window, cx);
            }

            let run = state.read(cx).run.clone();
            let time = run.as_ref().map_or(0., |run| (now - run.started) as f32);
            // A clock a hair short of the end is at the end.
            let ended = |run: &Run| {
                let length = if reduce { REDUCED } else { run.course.length() };
                time >= length - 1e-4
            };
            let run = match run {
                Some(run) if ended(&run) => {
                    state.update(cx, |state, _| {
                        state.shown = run.target;
                        state.run = None;
                    });
                    if let Some(on_complete) = self.on_reveal_complete {
                        window.defer(cx, move |window, cx| on_complete(run.target, window, cx));
                    }
                    None
                }
                run => run,
            };
            if run.is_some() {
                window.request_animation_frame();
            }
            let target = run.as_ref().map_or(state.read(cx).shown, |run| run.target);

            let pressed = state.clone();
            let mut root = div()
                .id(id)
                .relative()
                .capture_any_mouse_down(move |event, _, cx| {
                    let press = Some((event.position, motion::now(cx)));
                    pressed.update(cx, |state, _| state.press = press);
                });
            root.style().refine(&self.style);
            let corner = root.style().corner_radii.top_left;
            let radius = corner.map_or(0., |radius| f32::from(radius.to_pixels(window.rem_size())));
            let border = root.style().border_widths.left;
            let border = border.map_or(0., |width: AbsoluteLength| {
                f32::from(width.to_pixels(window.rem_size()))
            });

            let wave = run.clone().filter(|_| !reduce);
            let course = wave.as_ref().map(|run| run.course);
            let moment = course.map(|course| Moment::new(&course, time));
            let late = course.map(|course| Moment::new(&course, time - LATE));
            let scale = wave.as_ref().map_or(1., |run| {
                let (to, transition) = if time < GATHER {
                    (PULL, Transition::tween(GATHER, Ease::OUT))
                } else {
                    (1., motion::SPRING_PRESS)
                };
                animated_from(("scale", run.id), 1., to, transition, window, cx)
            });
            let stage = bounds.get(cx).unwrap_or_default().size;
            let [width, height] = [stage.width, stage.height].map(|side| f32::from(side).max(1.));
            // Each part moves on its own, because the blur needs the page itself behind it and not
            // a layer that has only this.
            let pull = |part: crate::Effect, inside: bool| {
                let [x, y] = course.map_or([0.; 2], |course| course.origin);
                // beUI counts the origin from outside the border.
                let (from, more) = if inside {
                    (border, 0.)
                } else {
                    (0., border * 2.)
                };
                part.transform(Transform::new().scale(scale))
                    .origin((x - from) / (width + more), (y - from) / (height + more))
            };

            let screens = [
                div().children(self.children),
                div().children(self.revealed_content),
            ];
            let layers =
                screens
                    .into_iter()
                    .zip(&focus)
                    .enumerate()
                    .map(|(index, (screen, focus))| {
                        let active = (index == 1) == target;
                        let screen = screen
                            .id(("screen", index))
                            .track_focus(focus)
                            .col_start(1)
                            .row_start(1);
                        let layer = effect(Layer {
                            state: match (active, &run) {
                                (true, _) => LayerState::Active,
                                (false, Some(_)) => LayerState::Leaving,
                                (false, None) => LayerState::Hidden,
                            },
                            screen: screen.into_any_element(),
                        });
                        match (&course, &moment) {
                            (Some(course), Some(moment)) => {
                                let (behind, ahead) = if active { (1., 0.) } else { (0., 1.) };
                                layer.mask(edge(
                                    course,
                                    moment.radius,
                                    &[(-SEAM, behind), (0., ahead)],
                                ))
                            }
                            _ if run.is_some() => {
                                let gone = (time / REDUCED).min(1.);
                                layer.opacity(if active { gone } else { 1. - gone })
                            }
                            _ => layer,
                        }
                    });
            let screens = div()
                .relative()
                .grid()
                .grid_cols(1)
                .child(bounds.probe())
                .children(layers.collect::<Vec<_>>());
            let mut screens = effect(screens).rounded(px((radius - border).max(0.)));
            if let (Some(course), Some(moment)) = (&course, &late)
                && self.distortion > 0.
            {
                screens = screens.shader(shaders::LENS, lens(course, moment, self.distortion));
            }

            let mut base = div().absolute().inset(px(-border)).border(px(border));
            base.style().corner_radii = root.style().corner_radii.clone();
            base.style().background = root.style().background.take();
            base.style().border_color = root.style().border_color.take();
            let overlays = wave.zip(moment).map(|(run, moment)| {
                let clip = px((radius - border).max(0.));
                let inside = |part: crate::Effect| pull(part.rounded(clip), true);
                let blur = (moment.band > 0.).then(|| {
                    inside(effect(div().size_full()))
                        .backdrop(Filter::Blur(BLUR))
                        .mask(edge(&run.course, moment.radius, &BLURRED))
                        .opacity(moment.band)
                });
                let color = (moment.rim > 0.).then(|| {
                    let uniforms = color(
                        &run.course,
                        &moment,
                        self.kind,
                        radius,
                        f32::from(clip),
                        &colors,
                    );
                    inside(effect(shader(shaders::WAVE).uniforms(uniforms).size_full()))
                });
                let light = (moment.gather > 0.).then(|| light(&run.course, &moment, &colors));
                let points = points(run, moment.time);
                [
                    blur.map(IntoElement::into_any_element),
                    color.map(IntoElement::into_any_element),
                    Some(
                        inside(effect(div().size_full().children(light).child(points)).clip())
                            .into_any_element(),
                    ),
                ]
                .into_iter()
                .flatten()
                .map(|part| div().cover().child(part))
                .collect::<Vec<_>>()
            });
            root.child(pull(effect(base), false))
                .child(pull(screens.clip(), true))
                .children(overlays.into_iter().flatten())
        })
    }
}

/// How blurred the screens are around the front: most at it, and trailing far behind.
const BLURRED: [(f32, f32); 6] = [
    (-320., 0.),
    (-230., 0.2),
    (-110., 0.7),
    (0., 1.),
    (40., 0.55),
    (95., 0.),
];

/// A mask of opacities by how far ahead of the front they are.
fn edge(course: &Course, radius: f32, stops: &[(f32, f32)]) -> impl IntoElement + use<> {
    let mut uniforms = vec![ellipse(course), [radius, stops.len() as f32, 0., 0.]];
    uniforms.extend(
        stops
            .iter()
            .map(|&(offset, opacity)| [offset, opacity, 0., 0.]),
    );
    shader(shaders::EDGE).uniforms(uniforms).size_full()
}

fn ellipse(course: &Course) -> [f32; 4] {
    let ([x, y], [ax, ay]) = (course.origin, course.arc);
    [x, y, ax, ay]
}

fn lens(course: &Course, moment: &Moment, distortion: f32) -> [[f32; 4]; 2] {
    let [x, y, ax, ay] = ellipse(course);
    let radius = moment.radius / LENS_FRONT;
    let strength = moment.energy * distortion * 2.;
    [
        // beUI's lens is never less than a pixel wide.
        [x, y, (radius * ax).max(0.5), (radius * ay).max(0.5)],
        [strength * 0.72, strength, strength * 1.28, 0.],
    ]
}

fn color(
    course: &Course,
    moment: &Moment,
    kind: WaveRevealType,
    radius: f32,
    clip: f32,
    colors: &[Hsla],
) -> Vec<[f32; 4]> {
    let kind = match kind {
        WaveRevealType::Vertical => 0.,
        WaveRevealType::Center => 1.,
        WaveRevealType::Horizontal => 2.,
    };
    let late = Moment::new(course, moment.time - LATE).radius;
    let mut uniforms = vec![
        ellipse(course),
        [moment.radius, moment.time, kind, colors.len() as f32],
        [moment.band, moment.core, moment.rim, radius],
        [clip, late, 0., 0.],
    ];
    uniforms.extend(colors.iter().map(|&color| channels(color)));
    uniforms
}

fn channels(color: Hsla) -> [f32; 4] {
    let Rgba { r, g, b, a } = color.into();
    [r, g, b, a]
}

/// Light gathering at the source before the wave leaves.
fn light(course: &Course, moment: &Moment, colors: &[Hsla]) -> impl IntoElement + use<> {
    let [x, y] = course.origin;
    let far = colors
        .get(2)
        .copied()
        .unwrap_or_else(|| rgb(COLORS[2]).into());
    let uniforms = [gpui::white().opacity(0.9), colors[0], far].map(channels);
    let light = shader(shaders::GATHER).uniforms(uniforms);
    div()
        .absolute()
        .left(px(x - LIGHT / 2.))
        .top(px(y - LIGHT / 2.))
        .size(px(LIGHT))
        .child(
            effect(light.size_full())
                .blur(10.)
                .opacity(moment.gather)
                .transform(Transform::new().scale(moment.gather_scale)),
        )
}

/// The dots drawn to the source and the sparks thrown off the front.
fn points(run: Run, time: f32) -> impl IntoElement {
    let paint = move |bounds: Bounds<Pixels>, window: &mut Window, _: &mut App| {
        let mut point = |[x, y]: [f32; 2], radius: f32, color: Hsla, opacity: f32| {
            let circle = SvgPath::builder()
                .move_to(x - radius, y)
                .arc_to(radius, radius, false, true, [x + radius, y])
                .arc_to(radius, radius, false, true, [x - radius, y])
                .close();
            let place = Placement::at(bounds.origin, 1.);
            circle.build().fill(place, alpha(color, opacity), window);
        };
        let course = &run.course;
        for spark in run.sparks.iter() {
            let age = time - spark.at;
            if age <= 0. || age >= SPARK_LIFE {
                continue;
            }
            // Leaves the crest where that is as it is born, and drifts a little further out.
            let life = age / SPARK_LIFE;
            let born = course.front(spark.at) * course.reach;
            let out = born + spark.drift * (1. - (-age * 3.).exp());
            let at = course.point(spark.angle, out);
            point(
                at,
                spark.size * (1. - life * 0.5),
                spark.color,
                (PI * life).sin() * 0.9,
            );
        }
        if time > GATHER + 0.1 {
            return;
        }
        for dot in run.dots.iter() {
            let k = ((time - dot.delay) / (GATHER - dot.delay)).clamp(0., 1.);
            if k <= 0. {
                continue;
            }
            let at = course.point(dot.angle, dot.reach * (1. - k).powi(3));
            let opacity = (PI * k).sin() * (1. - smooth(GATHER, GATHER + 0.1, time));
            point(at, dot.size, dot.color, opacity.max(0.));
        }
    };
    drawing(paint).cover()
}

/// Moves the focus into the incoming screen if it was in the other one.
fn hand_over_focus(focus: &[FocusHandle; 2], revealed: bool, window: &mut Window, cx: &mut App) {
    let [first, second] = focus;
    let (incoming, outgoing) = if revealed {
        (second, first)
    } else {
        (first, second)
    };
    if !outgoing.contains_focused(window, cx) {
        return;
    }
    let incoming = incoming.clone();
    // Once it is on screen, its controls can be found.
    window.on_next_frame(move |window, cx| {
        window.focus(&incoming, cx);
        window.focus_next(cx);
        if !incoming.contains_focused(window, cx) {
            window.focus(&incoming, cx);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: [f32; 2] = [300., 400.];

    #[test]
    fn a_wave_leaves_from_the_press_or_its_own_edge() {
        let origin = |kind, from| Course::new(kind, SIZE, from, 1.6).origin;
        let press = Some([40., 380.]);
        assert_eq!(origin(WaveRevealType::Vertical, press), [40., 380.]);
        assert_eq!(origin(WaveRevealType::Vertical, None), [150., 400.]);
        assert_eq!(origin(WaveRevealType::Horizontal, None), [0., 200.]);
        assert_eq!(origin(WaveRevealType::Center, press), [150., 200.]);
    }

    #[test]
    fn the_front_leaves_every_corner_behind() {
        for kind in [
            WaveRevealType::Vertical,
            WaveRevealType::Horizontal,
            WaveRevealType::Center,
        ] {
            let course = Course::new(kind, SIZE, Some([290., 10.]), 1.6);
            let end = Moment::new(&course, course.length());
            let [x, y] = course.origin;
            for [cx, cy] in [[0., 0.], [300., 0.], [0., 400.], [300., 400.]] {
                let away = ((cx - x) / course.arc[0]).hypot((cy - y) / course.arc[1]);
                assert!(end.radius >= away + OVERSHOOT - 0.01);
            }
            assert_eq!((end.band, end.core, end.rim, end.energy), (0., 0., 0., 0.));
        }
    }

    #[test]
    fn nothing_shows_before_the_wave_leaves_but_the_light() {
        let course = Course::new(WaveRevealType::Vertical, SIZE, None, 0.);
        let start = Moment::new(&course, 0.2);
        assert_eq!((start.radius, start.band, start.rim), (0.5, 0., 0.));
        assert!(start.gather > 0.);
        assert!(Moment::new(&course, 0.6).radius.is_finite());
    }
}

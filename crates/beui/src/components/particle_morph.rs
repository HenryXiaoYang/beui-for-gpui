//! Particle Morph.

mod crowd;
mod ink;
mod word;

use crate::{
    prelude::*,
    vector::{Placement, SvgPath, SvgPathBuilder, drawing},
};
use crowd::{Crowd, Point, Push};
use gpui::{Bounds, Font, HoverListenerMode, Role};
use ink::Ink;
use std::{rc::Rc, time::Duration};

/// An icon made of SVG path data.
///
/// ```
/// # use beui::{particle_morph::ParticleIcon, vector::SvgPath};
/// ParticleIcon::new(SvgPath::parse("M20 6 9 17l-5-5"), "Check").stroke_width(3.);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct ParticleIcon {
    path: SvgPath,
    label: SharedString,
    view_box: f32,
    stroke_width: Option<f32>,
}

impl ParticleIcon {
    /// `label` is what the icon means, for assistive technology.
    pub fn new(path: SvgPath, label: impl Into<SharedString>) -> Self {
        Self {
            path,
            label: label.into(),
            view_box: 24.,
            stroke_width: None,
        }
    }

    /// Side of the square the path was drawn in. 24 by default.
    pub fn view_box(mut self, side: f32) -> Self {
        self.view_box = side;
        self
    }

    /// Draws the path as a line this wide, in units of the view box, with round ends. Without it
    /// the path is filled.
    pub fn stroke_width(mut self, width: f32) -> Self {
        self.stroke_width = Some(width);
        self
    }
}

/// What the dots form.
#[derive(Clone, Debug, PartialEq)]
pub enum ParticleShape {
    /// A word, as large as fits, in the element's font. It is bold unless the element says
    /// otherwise.
    Word(SharedString),
    /// An icon in the middle, four fifths as large as the shorter side of the element.
    Icon(ParticleIcon),
}

impl From<&'static str> for ParticleShape {
    fn from(word: &'static str) -> Self {
        Self::Word(word.into())
    }
}

impl From<SharedString> for ParticleShape {
    fn from(word: SharedString) -> Self {
        Self::Word(word)
    }
}

impl From<String> for ParticleShape {
    fn from(word: String) -> Self {
        Self::Word(word.into())
    }
}

impl From<ParticleIcon> for ParticleShape {
    fn from(icon: ParticleIcon) -> Self {
        Self::Icon(icon)
    }
}

/// Share of the box a shape fills, leaving room for dots to scatter into.
const FIT: f32 = 0.8;

impl ParticleShape {
    fn label(&self) -> SharedString {
        match self {
            Self::Word(word) => word.clone(),
            Self::Icon(icon) => icon.label.clone(),
        }
    }

    /// Where its dots are in a box of this size.
    fn dots(
        &self,
        [width, height]: [f32; 2],
        gap: f32,
        font: &Font,
        window: &Window,
    ) -> Vec<Point> {
        let mut ink = Ink::new(width, height);
        match self {
            Self::Word(word) => word::draw(word, font, [width, height], &mut ink, window),
            Self::Icon(icon) => {
                let side = width.min(height) * FIT;
                let scale = side / icon.view_box;
                let (left, top) = ((width - side) / 2., (height - side) / 2.);
                let mut lines = icon.path.flatten();
                for [x, y] in lines.iter_mut().flatten() {
                    (*x, *y) = (left + *x * scale, top + *y * scale);
                }
                match icon.stroke_width {
                    Some(width) if width > 0. => ink.stroke(&lines, width * scale),
                    _ => ink.fill(&lines),
                }
            }
        }
        ink.dots(gap.into())
    }
}

type OnSettled = Rc<dyn Fn(&mut Window, &mut App)>;

/// A word or icon made of dots. When its shape changes, every dot flies along a curve into the new
/// one. The pointer pushes the dots apart until they spring back, and a press throws them.
///
/// It is as wide as its parent and 160px high. Set the height, the color of the dots and the font
/// of words as on any element. Words need an app that was started with
/// [`application`](crate::application) or [`platform`](crate::platform), and have no dots in
/// others.
///
/// ```
/// # use beui::{particle_morph::ParticleMorph, prelude::*};
/// ParticleMorph::new("greeting", "hello").h(px(208.));
/// ```
#[derive(IntoElement)]
pub struct ParticleMorph {
    id: ElementId,
    shape: ParticleShape,
    gap: f32,
    dot_size: Option<f32>,
    duration: f32,
    scatter_radius: f32,
    on_settled: Option<OnSettled>,
    style: StyleRefinement,
}

impl ParticleMorph {
    /// `shape` is a word or a [`ParticleIcon`]. `id` is unique among its siblings: another shape
    /// under the same one makes the dots fly into it.
    pub fn new(id: impl Into<ElementId>, shape: impl Into<ParticleShape>) -> Self {
        Self {
            id: id.into(),
            shape: shape.into(),
            gap: 4.,
            dot_size: None,
            duration: 0.9,
            scatter_radius: 48.,
            on_settled: None,
            style: StyleRefinement::default(),
        }
    }

    /// Distance between dots in pixels, 4 by default and at least 2. Less is sharper and takes
    /// more dots, of which there are never more than 5,000.
    pub fn gap(mut self, gap: impl Into<Pixels>) -> Self {
        self.gap = f32::from(gap.into());
        self
    }

    /// Diameter of a dot in pixels. Three quarters of the [`gap`](Self::gap) by default.
    pub fn dot_size(mut self, size: impl Into<Pixels>) -> Self {
        self.dot_size = Some(f32::from(size.into()));
        self
    }

    /// About how long a morph takes: 0.9 seconds by default.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration.as_secs_f32();
        self
    }

    /// How far around the pointer dots are pushed away, in pixels. 48 by default, and 0 turns it
    /// off.
    pub fn scatter_radius(mut self, radius: impl Into<Pixels>) -> Self {
        self.scatter_radius = f32::from(radius.into());
        self
    }

    /// Called when the dots come to rest in a new shape.
    pub fn on_settled(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_settled = Some(Rc::new(handler));
        self
    }
}

impl Styled for ParticleMorph {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Everything that decides where the dots are at rest.
#[derive(Clone, PartialEq)]
struct Form {
    shape: ParticleShape,
    size: [f32; 2],
    gap: f32,
    font: Font,
}

/// When the dots last moved, in seconds of the app's clock.
#[derive(Clone, Copy)]
enum Loop {
    Asleep,
    /// They move from the next frame on.
    Woken(f64),
    Running(f64),
}

struct Morph {
    crowd: Crowd,
    form: Option<Form>,
    pointer: Option<Point>,
    clock: Loop,
    /// On the way to a new shape, whose arrival is still to be reported.
    morphing: bool,
    /// When a shape changed under reduced motion, which fades it in.
    faded: Option<f64>,
}

/// How long that fade takes, in seconds.
const REDUCED: f32 = 0.2;

impl Morph {
    fn wake(&mut self, now: f64) {
        if matches!(self.clock, Loop::Asleep) {
            self.clock = Loop::Woken(now);
        }
    }

    /// Takes on a form. A new shape is flown to, and any other change is made in place.
    /// Returns whether the change is already complete and should be reported.
    fn form(&mut self, form: Form, duration: f32, reduce: bool, now: f64, window: &Window) -> bool {
        if self.form.as_ref() == Some(&form) {
            return false;
        }
        let points = form.shape.dots(form.size, form.gap, &form.font, window);
        let width = f64::from(form.size[0]);
        let reshaped = self
            .form
            .as_ref()
            .is_some_and(|old| old.shape != form.shape);
        self.form = Some(form);
        if reshaped && !reduce {
            self.crowd.form(&points, width, Some(duration.into()));
            self.morphing = true;
            self.wake(now);
            return false;
        }
        self.crowd.form(&points, width, None);
        if reshaped {
            self.faded = Some(now);
        }
        reshaped
    }

    /// Moves the dots up to `now`. Returns whether a morph just finished.
    fn step(&mut self, now: f64, duration: f32, radius: f32) -> bool {
        let dt = match self.clock {
            Loop::Woken(at) if now > at => 1. / 60.,
            // A dropped frame slows the dots a little rather than making them jump.
            Loop::Running(at) if now > at => (now - at).min(1. / 30.),
            _ => return false,
        };
        let push = self.push(radius);
        let moving = self.crowd.step(dt, duration.into(), push);
        if moving {
            self.clock = Loop::Running(now);
            return false;
        }
        self.clock = Loop::Asleep;
        if push.is_none() {
            self.crowd.rest();
        }
        std::mem::take(&mut self.morphing)
    }

    fn push(&self, radius: f32) -> Option<Push> {
        let radius = f64::from(radius);
        self.pointer
            .filter(|_| radius > 0.)
            .map(|at| Push { at, radius })
    }
}

impl RenderOnce for ParticleMorph {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let reduce = motion::reduced_motion(cx);
        let now = motion::now(cx);
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let state = window.use_keyed_state("dots", cx, |_, _| Morph {
                crowd: Crowd::default(),
                form: None,
                pointer: None,
                clock: Loop::Asleep,
                morphing: false,
                faded: None,
            });
            let bounds = bounds_tracker("bounds", window, cx);
            let radius = if reduce { 0. } else { self.scatter_radius };

            let mut root = div()
                .id(id)
                .relative()
                .h_40()
                .w_full()
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(cx.theme().foreground)
                .role(Role::Image)
                .aria_label(self.shape.label());
            root.style().refine(&self.style);
            let mut text = window.text_style();
            text.refine(&root.style().text);

            let (duration, on_settled) = (self.duration, self.on_settled);
            let (shape, gap, font) = (self.shape, self.gap, text.font());
            let moving = state.clone();
            let settle = move |window: &mut Window, cx: &mut App| {
                if let Some(on_settled) = &on_settled {
                    let on_settled = on_settled.clone();
                    window.defer(cx, move |window, cx| on_settled(window, cx));
                }
            };
            // The dots depend on the size, which is known once everything is laid out.
            let mover = gpui::canvas(
                move |bounds: Bounds<Pixels>, window, cx| {
                    let size = [bounds.size.width, bounds.size.height].map(f32::from);
                    let form = Form {
                        shape,
                        size,
                        gap,
                        font,
                    };
                    let (settled, asleep) = moving.update(cx, |morph, _| {
                        let arrived = morph.step(now, duration, radius);
                        let changed = morph.form(form, duration, reduce, now, window);
                        let fading = morph.faded.is_some_and(|at| now - at < f64::from(REDUCED));
                        let asleep = matches!(morph.clock, Loop::Asleep) && !fading;
                        (arrived || changed, asleep)
                    });
                    if !asleep {
                        window.request_animation_frame();
                    }
                    if settled {
                        settle(window, cx);
                    }
                },
                |_, _, _, _| {},
            )
            .cover();

            let painted = state.clone();
            let dot = self.dot_size.unwrap_or(self.gap * 0.75) / 2.;
            let dots = drawing(move |bounds, window, cx| {
                let color = window.text_style().color;
                let morph = painted.read(cx);
                let opacity = morph.faded.map_or(1., |at| {
                    Ease::OUT.at((motion::now(cx) - at) as f32 / REDUCED)
                });
                let mut path = SvgPath::builder();
                for [x, y] in morph.crowd.points() {
                    path = circle(path, x as f32, y as f32, dot);
                }
                let place = Placement::at(bounds.origin, 1.);
                path.build().fill(place, alpha(color, opacity), window);
            });

            let root = root.child(bounds.probe()).child(mover).child(dots.cover());
            if radius <= 0. {
                return root;
            }
            let (moved, left, pressed) = (state.clone(), state.clone(), state);
            let local = move |at: gpui::Point<Pixels>, cx: &App| {
                let at = bounds.local(at, cx)?;
                Some([f64::from(f32::from(at.x)), f64::from(f32::from(at.y))])
            };
            let track = local.clone();
            root.hover_listener_mode(HoverListenerMode::InputModalityIndependent)
                .on_mouse_move(move |event, _, cx| {
                    let now = motion::now(cx);
                    let at = track(event.position, cx);
                    moved.update(cx, |morph, cx| {
                        morph.pointer = at;
                        morph.wake(now);
                        cx.notify();
                    });
                })
                .on_hover(move |hovered, _, cx| {
                    let now = motion::now(cx);
                    left.update(cx, |morph, cx| {
                        if !hovered && morph.pointer.take().is_some() {
                            morph.wake(now);
                            cx.notify();
                        }
                    });
                })
                .on_any_mouse_down(move |event, _, cx| {
                    let now = motion::now(cx);
                    let at = local(event.position, cx);
                    pressed.update(cx, |morph, cx| {
                        morph.pointer = at;
                        if let Some(push) = morph.push(radius) {
                            morph.crowd.burst(push);
                        }
                        morph.wake(now);
                        cx.notify();
                    });
                })
        })
    }
}

fn circle(path: SvgPathBuilder, x: f32, y: f32, r: f32) -> SvgPathBuilder {
    // The control points of the cubics closest to quarters of a circle.
    let c = r * 0.552_284_8;
    path.move_to(x + r, y)
        .cubic_to([x + r, y + c], [x + c, y + r], [x, y + r])
        .cubic_to([x - c, y + r], [x - r, y + c], [x - r, y])
        .cubic_to([x - r, y - c], [x - c, y - r], [x, y - r])
        .cubic_to([x + c, y - r], [x + r, y - c], [x + r, y])
        .close()
}

#[cfg(test)]
mod tests;

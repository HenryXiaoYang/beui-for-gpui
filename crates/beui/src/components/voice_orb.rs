//! Voice orb.

use crate::{Transform, prelude::*, shader};
use gpui::{Entity, Rgba};

/// How loud the voice is, for [`VoiceOrb::activity`].
pub enum Activity {
    /// The level itself, from 0 to 1.
    Level(f32),
    /// Where the app keeps the level. An app that writes it many times a second needn't render the
    /// view with the orb for it: a moving orb looks in every frame.
    Shared(Entity<f32>),
}

impl From<f32> for Activity {
    fn from(level: f32) -> Self {
        Self::Level(level)
    }
}

impl From<Entity<f32>> for Activity {
    fn from(level: Entity<f32>) -> Self {
        Self::Shared(level)
    }
}

/// How active a stretch of audio is, from 0 to 1, for [`VoiceOrb::activity`]. The samples are from
/// -1 to 1, and about 2048 of the latest ones give the orb a natural pace.
pub fn audio_level(samples: &[f32]) -> f32 {
    let energy: f32 = samples.iter().map(|sample| sample * sample).sum();
    level((energy / samples.len() as f32).sqrt() * 3.)
}

/// `value` between 0 and 1, and 0 for what isn't a number.
fn level(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0., 1.)
    } else {
        0.
    }
}

/// A grainy liquid sphere whose surface and silhouette respond to voice activity.
///
/// It listens to nothing itself: the app says how loud the voice is, as often as it likes. It
/// stops drawing while it is out of sight.
///
/// ```
/// # use beui::{prelude::*, voice_orb::VoiceOrb};
/// VoiceOrb::new("orb").activity(0.4).aria_label("The assistant is speaking");
/// ```
#[derive(IntoElement)]
pub struct VoiceOrb {
    id: ElementId,
    activity: Activity,
    colors: [Rgba; 3],
    paused: bool,
    speed: f32,
    aria_label: Option<SharedString>,
    unavailable: SharedString,
    style: StyleRefinement,
}

impl VoiceOrb {
    /// An orb at rest, 256px wide. `id` is unique among its siblings, as its movement is kept under
    /// it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            activity: Activity::Level(0.),
            colors: [rgb(0xe8754d), rgb(0xffe0ac), rgb(0x346b52)],
            paused: false,
            speed: 1.,
            aria_label: None,
            unavailable: "Orb rendering unavailable".into(),
            style: StyleRefinement::default(),
        }
    }

    /// The level of the voice from 0 to 1, or an `Entity<f32>` that holds it. [`audio_level`]
    /// measures it.
    pub fn activity(mut self, activity: impl Into<Activity>) -> Self {
        self.activity = activity.into();
        self
    }

    /// The three colors of the material: base pigment, highlight and shadow. Orange, cream and dark
    /// green by default. Their alpha is ignored.
    pub fn colors(mut self, colors: [impl Into<Rgba>; 3]) -> Self {
        self.colors = colors.map(Into::into);
        self
    }

    /// Stops the material where it is, at rest.
    pub fn paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }

    /// How fast the material flows, 1 by default. 0 holds it still.
    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }

    /// What it is, for assistive technology. Without it the orb is only decoration.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Shown on a plain circle where shaders can't be drawn, "Orb rendering unavailable" by
    /// default.
    pub fn unavailable_label(mut self, label: impl Into<SharedString>) -> Self {
        self.unavailable = label.into();
        self
    }
}

impl Styled for VoiceOrb {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The material's own time, which only passes while it moves in sight.
#[derive(Default)]
struct Clock {
    started: bool,
    seconds: f64,
    /// When the last frame was, if it moved.
    previous: Option<f64>,
    hidden: bool,
    /// The last level seen.
    level: f32,
}

impl Clock {
    fn step(&mut self, now: f64, speed: Option<f32>) -> f32 {
        if let (Some(speed), Some(previous)) = (speed, self.previous) {
            self.seconds += (now - previous).min(0.05) * f64::from(speed);
        }
        self.previous = speed.map(|_| now);
        self.seconds as f32
    }
}

impl RenderOnce for VoiceOrb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let still = self.paused || motion::reduced_motion(cx);
        let speed = if self.speed.is_finite() {
            self.speed.max(0.)
        } else {
            1.
        };
        let orb = window.with_id(self.id.clone(), |window| {
            let clock = window.use_keyed_state("clock", cx, |_, _| Clock::default());
            let Clock {
                hidden,
                level: last,
                ..
            } = *clock.read(cx);
            let activity = match &self.activity {
                _ if still => 0.,
                Activity::Level(value) => level(*value),
                // Reading it has the view rendered again for every change, which an orb out of
                // sight doesn't need.
                Activity::Shared(_) if hidden => last,
                Activity::Shared(value) => level(*value.read(cx)),
            };
            // The level rises from nothing when the orb appears.
            if !clock.update(cx, |clock, _| std::mem::replace(&mut clock.started, true)) {
                motion::follow("smooth", 0., motion::SPRING_GLIDE, window, cx);
            }
            let smooth = motion::follow("smooth", activity, motion::SPRING_GLIDE, window, cx);
            let smooth = if motion::reduced_motion(cx) {
                0.
            } else {
                smooth
            };
            let energy = if still { 0. } else { level(smooth) };
            let moves = !still && speed > 0.;
            let now = motion::now(cx);
            let time = clock.update(cx, |clock, _| {
                clock.level = activity;
                clock.step(now, moves.then_some(speed * (1. + energy * 0.6)))
            });
            let color = |color: Rgba| [color.r, color.g, color.b, 1.];
            let surface = shader(include_str!("voice_orb/orb.wgsl"))
                .uniforms(
                    [[time, energy, 0., 0.]]
                        .into_iter()
                        .chain(self.colors.map(color)),
                )
                .size_full();
            // Only an orb in sight asks for the next frame, and time stands still for the others.
            let watch = gpui::canvas(
                move |bounds, window, cx| {
                    let hidden = !bounds.intersects(&window.content_mask().bounds);
                    let returns = clock.update(cx, |clock, _| {
                        if hidden {
                            clock.previous = None;
                        }
                        std::mem::replace(&mut clock.hidden, hidden) && !hidden
                    });
                    if returns || moves && !hidden {
                        window.request_animation_frame();
                    }
                },
                |_, _, _, _| {},
            );
            let transform = Transform::new()
                .translate(0., -smooth * 2.)
                .scale_xy(1. + smooth * 0.04, 1. - smooth * 0.018);
            div()
                .size_full()
                .child(effect(surface).transform(transform))
                .child(watch.cover())
        });
        let orb = if beui_enhance::effects_available() {
            orb
        } else {
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .border_1()
                .border_color(theme.border)
                .bg(theme.card)
                .p_8()
                .text_center()
                .type_xs()
                .text_color(theme.muted_foreground)
                .child(text(self.unavailable).id("unavailable"))
        };
        let mut root = div()
            .id(self.id)
            .relative()
            .aspect_square()
            .w_64()
            .flex_none()
            .when_some(self.aria_label, |this, label| {
                this.role(gpui::Role::Image).aria_label(label)
            })
            .child(orb);
        root.style().refine(&self.style);
        root
    }
}

#[cfg(test)]
mod tests;

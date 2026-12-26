use super::{
    coast::{Coast, spring},
    state::{Options, slider, slider_options, snap, whole_steps},
};
use crate::{
    interaction::{DragEvent, DragPhase},
    prelude::*,
};
use gpui::{CursorStyle, relative};

/// How far the pointer moves before a press becomes a drag.
const THRESHOLD: f64 = 3.;
/// How much of a pull past an end the scale gives in to.
const ELASTIC: f64 = 0.03;
const SNAP: Transition = Transition::spring(500., 40., 0.6);

/// A scale that scrolls under a fixed needle. A flick carries on and settles on the nearest tick.
///
/// ```
/// # use beui::{range_slider::RulerSlider, prelude::*};
/// RulerSlider::new("weight")
///     .aria_label("Weight")
///     .min(40.)
///     .max(120.)
///     .step(0.5)
///     .major_every(10)
///     .unit("kg")
///     .default_value(72.5);
/// ```
#[derive(IntoElement)]
pub struct RulerSlider {
    id: ElementId,
    options: Options,
    gap: f32,
    major_every: usize,
    unit: Option<SharedString>,
    style: StyleRefinement,
}

impl RulerSlider {
    /// `id` is unique among its siblings: the value is kept under it. It goes from 0 to 100 in
    /// steps of 1, 14px apart.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            options: Options::default(),
            gap: 14.,
            major_every: 5,
            unit: None,
            style: StyleRefinement::default(),
        }
    }

    /// Pixels between two steps. 14 by default.
    pub fn gap(mut self, gap: impl Into<Pixels>) -> Self {
        self.gap = f32::from(gap.into());
        self
    }

    /// Makes every nth tick tall and gives it a label. 5 by default, and 0 for none.
    pub fn major_every(mut self, steps: usize) -> Self {
        self.major_every = steps;
        self
    }

    /// A unit after the value, which assistive technology says too.
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = Some(unit.into());
        self
    }
}

slider_options!(RulerSlider);

/// What moves the scale.
#[derive(Clone, Copy, Debug)]
enum Phase {
    /// Nothing: it stands where the value is.
    Rest,
    /// Stopped by a press while it was moving.
    Held,
    Drag {
        origin: f64,
    },
    Coast {
        coast: Coast,
        since: f64,
    },
    Snap {
        from: f64,
        to: f64,
        velocity: f64,
        since: f64,
    },
}

struct Press {
    start: gpui::Point<Pixels>,
    at: gpui::Point<Pixels>,
}

struct Strip {
    /// How far the scale is from having its start under the needle. Zero or less.
    x: f64,
    /// When it was last moved, and from where.
    last: (f64, f64),
    phase: Phase,
    press: Option<Press>,
    /// Where the value is.
    resting: f64,
}

/// The scale: pixels per step and where it ends.
#[derive(Clone, Copy)]
struct Scale {
    min: f64,
    max: f64,
    step: f64,
    gap: f64,
}

impl Scale {
    fn place(&self, value: f64) -> f64 {
        -(value - self.min) / self.step * self.gap
    }

    fn value(&self, x: f64) -> f64 {
        self.min - x / self.gap * self.step
    }

    /// The place of the tick nearest to `x`.
    fn nearest(&self, x: f64) -> f64 {
        self.place(snap(self.value(x), self.min, self.max, self.step))
    }
}

impl Strip {
    fn press(&mut self, event: &DragEvent, scale: Scale, reduce: bool, now: f64) {
        match event.phase {
            DragPhase::Start => {
                self.press = Some(Press {
                    start: event.position,
                    at: event.position,
                });
                if !matches!(self.phase, Phase::Rest) {
                    self.phase = Phase::Held;
                }
            }
            DragPhase::Move => {
                if let Some(press) = &mut self.press {
                    press.at = event.position;
                }
            }
            DragPhase::End => {
                if self.press.take().is_none() {
                    return;
                }
                let velocity = match self.phase {
                    Phase::Drag { .. } if !reduce => f64::from(f32::from(event.velocity.x)),
                    Phase::Drag { .. } | Phase::Held => 0.,
                    _ => return,
                };
                self.phase = Phase::Coast {
                    coast: Coast::new(self.x, velocity, scale.place(scale.max), 0.),
                    since: now,
                };
            }
        }
    }

    /// Moves on to `now`. Returns whether the value has to follow.
    fn frame(&mut self, scale: Scale, reduce: bool, now: f64) -> bool {
        if now <= self.last.0 {
            return false;
        }
        let before = self.x;
        let follows = !matches!(self.phase, Phase::Rest | Phase::Snap { .. });
        if let Some(press) = &mut self.press {
            let offset = press.at - press.start;
            let [dx, dy] = [offset.x, offset.y].map(|d| f64::from(f32::from(d)));
            if !matches!(self.phase, Phase::Drag { .. }) && dx.hypot(dy) >= THRESHOLD {
                self.phase = Phase::Drag { origin: self.x };
            }
            if let Phase::Drag { origin } = self.phase {
                let end = scale.place(scale.max);
                let to = origin + dx;
                let inside = to.min(0.).max(end);
                self.x = inside + (to - inside) * ELASTIC;
            }
        }
        match self.phase {
            Phase::Coast { coast, since } => {
                let (x, done) = coast.at((now - since) * 1000.);
                self.x = x;
                if done {
                    let to = scale.nearest(x);
                    if reduce {
                        self.x = to;
                        self.phase = Phase::Rest;
                    } else {
                        self.phase = Phase::Snap {
                            from: x,
                            to,
                            velocity: (x - before) / (now - self.last.0).min(0.03),
                            since: now,
                        };
                    }
                }
            }
            Phase::Snap {
                from,
                to,
                velocity,
                since,
            } => {
                let (x, speed) = spring(SNAP, [from, to], velocity, now - since);
                // The value's owner wanted another one than the scale was heading for.
                if self.resting != to {
                    self.phase = Phase::Snap {
                        from: x,
                        to: self.resting,
                        velocity: speed,
                        since: now,
                    };
                    (self.x, self.last) = (x, (now, before));
                    return false;
                }
                let (slow, near) = if (to - from).abs() < 5. {
                    (0.01, 0.005)
                } else {
                    (2., 0.5)
                };
                self.x = x;
                if speed.abs() <= slow && (x - to).abs() <= near {
                    self.x = to;
                    self.phase = Phase::Rest;
                }
            }
            Phase::Rest | Phase::Held | Phase::Drag { .. } => {}
        }
        self.last = (now, before);
        follows && self.x != before
    }

    fn moves(&self) -> bool {
        self.press.is_some() || matches!(self.phase, Phase::Coast { .. } | Phase::Snap { .. })
    }
}

/// CSS `linear-gradient(to right, transparent, black 18%, black 82%, transparent)`.
const FADE: &str = "
fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    return vec4<f32>(clamp(min(p.x, size.x - p.x) / (size.x * 0.18), 0.0, 1.0));
}";

impl RenderOnce for RulerSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let id = self.id.clone();
        let mut options = self.options;
        // As many decimals as the step has, so that the value doesn't change width as it rolls.
        let step = options.step.to_string();
        let decimals = step
            .split_once('.')
            .map_or(0, |(_, decimals)| decimals.len());
        let readout = move |value: f64| format!("{value:.decimals$}");
        if let (None, Some(unit)) = (&options.format_value_text, self.unit.clone()) {
            options.format_value_text = Some(std::rc::Rc::new(move |value| {
                format!("{} {unit}", readout(value)).into()
            }));
        }
        window.with_id(id.clone(), |window| {
            let slider = slider(options, window, cx);
            let scale = Scale {
                min: slider.min,
                max: slider.max,
                step: slider.step,
                gap: f64::from(self.gap.max(1.)),
            };
            let resting = scale.place(slider.current);
            let strip = window.use_keyed_state("strip", cx, |_, _| Strip {
                x: resting,
                last: (0., resting),
                phase: Phase::Rest,
                press: None,
                resting,
            });
            let (x, moves, held) = strip.update(cx, |strip, _| {
                strip.resting = resting;
                if slider.disabled {
                    (strip.phase, strip.press) = (Phase::Rest, None);
                }
                if matches!(strip.phase, Phase::Rest) && strip.press.is_none() {
                    strip.x = resting;
                }
                (strip.x, strip.moves(), strip.press.is_some())
            });
            if moves {
                // Between frames rather than while rendering, because the value's owner hears
                // of every step.
                let (strip, commit) = (strip.clone(), slider.commit.clone());
                window.on_next_frame(move |window, cx| {
                    let now = motion::now(cx);
                    let (follows, x) = strip.update(cx, |strip, cx| {
                        cx.notify();
                        (strip.frame(scale, reduce, now), strip.x)
                    });
                    if follows {
                        commit(scale.value(x), window, cx);
                    }
                });
            }

            let bounds = bounds_tracker("bounds", window, cx);
            let width = bounds
                .get(cx)
                .map_or(2000., |bounds| f64::from(f32::from(bounds.size.width)));
            let whole = whole_steps(scale.min, scale.max, scale.step);
            let end = -scale.place(scale.max);
            // Only the ticks in sight, however long the scale is.
            let reach = width / 2. + 60.;
            let first = ((-x - reach) / scale.gap).floor().max(0.) as usize;
            let last = ((-x + reach) / scale.gap).ceil().min(whole).max(0.) as usize;
            let mut ticks: Vec<(f64, f64, bool)> = (first..=last)
                .map(|i| {
                    let value = super::clean(scale.min + i as f64 * scale.step);
                    let major = i.checked_rem(self.major_every) == Some(0);
                    (value, i as f64 * scale.gap, major)
                })
                .collect();
            if end > whole * scale.gap && end < -x + reach {
                ticks.push((scale.max, end, true));
            }
            let half_gap = scale.gap / 2.;
            let ticks = ticks.into_iter().flat_map(|(value, offset, major)| {
                let at = px((offset + half_gap) as f32);
                let (height, ink) = if major { (28., 0.7) } else { (14., 0.45) };
                let line = div()
                    .absolute()
                    .left(at - px(0.5))
                    .bottom(px(18.))
                    .w(px(1.))
                    .h(px(height))
                    .rounded_full()
                    .bg(alpha(theme.foreground, ink));
                let label = major.then(|| {
                    div()
                        .absolute()
                        .left(at)
                        .bottom_0()
                        .w_0()
                        .flex()
                        .justify_center()
                        .type_ratio(11.)
                        .text_color(theme.muted_foreground)
                        .child(
                            div()
                                .flex_none()
                                .child(text(value.to_string()).nowrap().tabular()),
                        )
                });
                [Some(line), label].into_iter().flatten()
            });
            // Layout keeps to whole device pixels. The rest is moved as a picture, as in Chrome.
            let pixels = f64::from(window.scale_factor());
            let whole_x = (x * pixels).round() / pixels;
            let surface = div()
                .id("strip")
                .absolute()
                .top_0()
                .bottom_0()
                .left(relative(0.5))
                .ml(px((whole_x - half_gap) as f32))
                .w(px((end + scale.gap) as f32))
                .children(ticks);
            let pressed = strip.clone();
            let surface = slider.drag(surface, held, window, cx, move |event, _, cx| {
                let now = motion::now(cx);
                pressed.update(cx, |strip, cx| {
                    strip.press(event, scale, reduce, now);
                    cx.notify();
                });
            });
            let needle = div()
                .absolute()
                .bottom_5()
                .left(relative(0.5))
                .ml(px(-1.5))
                .h_9()
                .w(px(3.))
                .rounded_full()
                .bg(theme.primary);
            let scale = div()
                .relative()
                .h_12()
                .overflow_hidden()
                .child(
                    effect(surface)
                        .transform(crate::Transform::new().translate((x - whole_x) as f32, 0.)),
                )
                .child(needle);

            let value = div()
                .flex()
                .items_start()
                .justify_center()
                .gap_1()
                .pt_1()
                .pb_3()
                .child(
                    div()
                        .type_3xl()
                        .semibold()
                        .text_color(theme.foreground)
                        .child(text(readout(slider.current)).nowrap().tabular()),
                )
                .children(self.unit.map(|unit| {
                    // Puts both on one baseline, which GPUI's layout can't ask text for.
                    div()
                        .mt(px(14.))
                        .type_sm()
                        .text_color(theme.muted_foreground)
                        .child(text(unit).nowrap())
                }));
            let mut root = div()
                .id(id)
                .relative()
                .w_full()
                .child(bounds.probe())
                .child(value)
                .child(effect(scale).mask(crate::shader(FADE).size_full()))
                .when(slider.ring, |this| {
                    this.child(box_shadow(
                        px(16.),
                        [ring(4., alpha(theme.foreground, 0.3))],
                    ))
                });
            root.style().refine(&self.style);
            let mut root = slider.controls(root, |_| None);
            if !slider.disabled {
                // A key takes the scale back from a drag or a flick.
                root = root
                    .cursor(CursorStyle::OpenHand)
                    .capture_key_down(move |_, _, cx| {
                        strip.update(cx, |strip, _| {
                            (strip.phase, strip.press) = (Phase::Rest, None);
                        });
                    });
            }
            effect(root).opacity(if slider.disabled { 0.5 } else { 1. })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refused_value_is_glided_back_to() {
        let scale = Scale {
            min: 0.,
            max: 100.,
            step: 1.,
            gap: 10.,
        };
        let mut strip = Strip {
            x: -303.,
            last: (0., -303.),
            phase: Phase::Held,
            press: Some(Press {
                start: point(px(0.), px(0.)),
                at: point(px(0.), px(0.)),
            }),
            resting: -200.,
        };
        let end = DragEvent {
            phase: DragPhase::End,
            position: point(px(0.), px(0.)),
            offset: point(px(0.), px(0.)),
            velocity: point(px(0.), px(0.)),
        };
        strip.press(&end, scale, false, 0.);
        let mut last = strip.x;
        for frame in 1..200 {
            strip.frame(scale, false, f64::from(frame) * 0.016);
            assert!(
                (strip.x - last).abs() < 25.,
                "jumped from {last} to {}",
                strip.x
            );
            last = strip.x;
        }
        assert_eq!(strip.x, -200.);
        assert!(!strip.moves());
    }
}

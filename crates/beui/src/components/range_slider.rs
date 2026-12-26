//! Sliders: one value on a track, in six designs.

mod bubble;
mod coast;
mod fluid;
mod inline;
mod ruler;
mod shapes;
mod state;
#[cfg(test)]
mod tests;
mod wave;

pub use bubble::BubbleSlider;
pub use fluid::FluidSlider;
pub use inline::InlineSlider;
pub use ruler::RulerSlider;
pub use wave::WaveSlider;

use crate::{prelude::*, vector::drawing};
use shapes::{Shape, shape};
use state::{Options, Slider, clean, slider, slider_options, whole_steps};

/// Bouncy grab feedback for the height of a thumb.
const SPRING_BOUNCY: Transition = Transition::spring(500., 14., 0.7);
/// `rounded-lg`.
const RADIUS: f32 = 8.;

/// A slider with a dot per step and a thin thumb that grows as it is grabbed.
///
/// Press or drag anywhere on it, or use the arrow keys, Page Up and Down, Home and End. Like all
/// sliders here it keeps its own value, starting from [`default_value`](Self::default_value).
/// Pass [`value`](Self::value) to keep the value yourself.
///
/// ```
/// # use beui::{range_slider::RangeSlider, prelude::*};
/// RangeSlider::new("volume")
///     .aria_label("Volume")
///     .default_value(40.)
///     .step(5.)
///     .on_change(|volume, _, _| println!("volume: {volume}"));
/// ```
#[derive(IntoElement)]
pub struct RangeSlider {
    id: ElementId,
    options: Options,
    show_ticks: bool,
    style: StyleRefinement,
}

impl RangeSlider {
    /// `id` is unique among its siblings: the value is kept under it. It goes from 0 to 100 in
    /// steps of 1.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            options: Options::default(),
            show_ticks: true,
            style: StyleRefinement::default(),
        }
    }

    /// Whether to draw a dot at each step, when there are at most 50. On by default.
    pub fn show_ticks(mut self, show: bool) -> Self {
        self.show_ticks = show;
        self
    }
}

slider_options!(RangeSlider);

/// `percent`, as the fill and thumb of a slider follow it.
fn glide(percent: f32, window: &mut Window, cx: &mut App) -> f32 {
    if motion::reduced_motion(cx) {
        percent
    } else {
        motion::follow("glide", percent, motion::SPRING_GLIDE, window, cx)
    }
}

/// How far along the track, from 0 to 1, each step is. Stops at the last whole one when the steps
/// don't divide the range.
fn ticks(slider: &Slider) -> Vec<f32> {
    let steps = whole_steps(slider.min, slider.max, slider.step);
    if !(1. ..=50.).contains(&steps) {
        return Vec::new();
    }
    (0..=steps as usize)
        .map(|i| {
            let at = clean(slider.min + i as f64 * slider.step);
            ((at - slider.min) / (slider.max - slider.min)) as f32
        })
        .collect()
}

/// The part of a track up to `right`, whose left end stays out of sight.
fn fill(right: f32, width: f32, height: f32, color: Hsla) -> Shape {
    let inner = (width - 4.).max(0.);
    shape(right - inner, 0., inner, height, color)
        .radius(RADIUS)
        .within([2., 0., inner, height])
}

/// A dot whose left edge is at `left`, on whole device pixels as Chrome puts them.
fn dot(left: f32, height: f32, color: Hsla, window: &Window) -> Shape {
    let scale = window.scale_factor();
    let snap = |v: f32| (v * scale).round() / scale;
    shape(snap(left), snap(height / 2. - 2.), 4., 4., color)
}

/// The outline of a track that has keyboard focus, inside its edge.
fn focus_outline(color: Hsla) -> impl IntoElement {
    box_shadow(px(RADIUS), [ring(2., color).inset()])
}

impl RenderOnce for RangeSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let slider = slider(self.options, window, cx);
            let percent = glide(slider.percent, window, cx);
            let grown = slider.dragging && !motion::reduced_motion(cx);
            let grown = if grown { 1.35 } else { 1. };
            let grown = animated("grown", grown, SPRING_BOUNCY, window, cx);
            let ticks = if self.show_ticks {
                ticks(&slider)
            } else {
                Vec::new()
            };
            let face = drawing(move |bounds, window, _| {
                let (width, height) = (bounds.size.width.into(), bounds.size.height.into());
                let x = 8. + f32::max(0., width - 20.) * percent / 100.;
                let right = if percent >= 100. { width - 2. } else { x + 8. };
                let mut shapes = vec![fill(right, width, height, alpha(theme.primary, 0.15))];
                shapes.extend(ticks.iter().map(|tick| {
                    let left = 8. + f32::max(0., width - 20.) * tick;
                    dot(left, height, alpha(theme.foreground, 0.25), window)
                }));
                shapes.push(shape(x, height / 2. - 12., 4., 24., theme.primary).stretch(grown));
                shapes::paint(bounds, &shapes, window);
            });

            let bounds = bounds_tracker("bounds", window, cx);
            let mut track = div()
                .id(id)
                .relative()
                .h_10()
                .w_full()
                .overflow_hidden()
                .rounded(px(RADIUS))
                .bg(theme.muted)
                .child(bounds.probe())
                // Under the fill, where Chrome paints the track's own outline.
                .when(slider.ring, |this| {
                    this.child(focus_outline(theme.muted_foreground))
                })
                .child(face.cover());
            track.style().refine(&self.style);
            let track = slider.track(track, bounds, 1., window, cx);
            effect(track).opacity(if slider.disabled { 0.5 } else { 1. })
        })
    }
}

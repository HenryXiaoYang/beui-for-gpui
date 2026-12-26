use super::{
    shapes::{self, shape},
    state::{Options, slider, slider_options},
};
use crate::{prelude::*, vector::drawing};

/// Soft enough that the crest wobbles as it travels.
const SPRING_BAR: Transition = Transition::spring(420., 20., 0.5);
/// How many bars wide the crest is.
const SPREAD: f32 = 2.6;
const HEIGHT: f32 = 56.;
const GAP: f32 = 4.;

/// An equalizer: bars rise into a crest around the value and fall back as it passes. Bars up to
/// the value are filled.
///
/// ```
/// # use beui::{range_slider::WaveSlider, prelude::*};
/// WaveSlider::new("gain").aria_label("Gain").default_value(45.);
/// ```
#[derive(IntoElement)]
pub struct WaveSlider {
    id: ElementId,
    options: Options,
    bars: usize,
    style: StyleRefinement,
}

impl WaveSlider {
    /// `id` is unique among its siblings: the value is kept under it. It goes from 0 to 100 in
    /// steps of 1, over 32 bars.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            options: Options::default(),
            bars: 32,
            style: StyleRefinement::default(),
        }
    }

    /// How many bars there are. 32 by default.
    pub fn bars(mut self, bars: usize) -> Self {
        self.bars = bars;
        self
    }
}

slider_options!(WaveSlider);

impl RenderOnce for WaveSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let slider = slider(self.options, window, cx);
            let head = slider.percent / 100. * self.bars.saturating_sub(1) as f32;
            let rise = if slider.dragging { 0.78 } else { 0.6 };
            let bars: Vec<(f32, Hsla)> = (0..self.bars)
                .map(|i| {
                    let distance = (i as f32 - head).abs();
                    let crest = (-distance.powi(2) / (2. * SPREAD.powi(2))).exp();
                    let (scale, transition) = if reduce {
                        (0.4, Transition::NONE)
                    } else {
                        let delay = (distance * 0.012).min(0.12);
                        (0.22 + crest * rise, SPRING_BAR.delay(delay))
                    };
                    let color = if i as f32 <= (head + 0.5).floor() {
                        theme.primary
                    } else {
                        alpha(theme.foreground, 0.45)
                    };
                    (animated(("bar", i), scale, transition, window, cx), color)
                })
                .collect();
            let wave = drawing(move |bounds, window, _| {
                let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
                let pixels = window.scale_factor();
                let gaps = GAP * bars.len().saturating_sub(1) as f32;
                let bar = ((width - gaps) / bars.len().max(1) as f32).max(0.);
                let shapes: Vec<_> = bars
                    .iter()
                    .enumerate()
                    .map(|(i, (scale, color))| {
                        let left = i as f32 * (bar + GAP);
                        // On whole device pixels, as Chrome puts them.
                        let [left, right] =
                            [left, left + bar].map(|x| (x * pixels).round() / pixels);
                        let top = (height - HEIGHT) / 2.;
                        shape(left, top, right - left, HEIGHT, *color).stretch(*scale)
                    })
                    .collect();
                shapes::paint(bounds, &shapes, window);
            });

            let bounds = bounds_tracker("bounds", window, cx);
            let mut track = div()
                .id(id)
                .relative()
                .h_20()
                .w_full()
                .child(bounds.probe())
                .child(wave.cover())
                .when(slider.focused, |this| {
                    this.child(box_shadow(
                        px(16.),
                        [ring(4., alpha(theme.foreground, 0.3))],
                    ))
                });
            track.style().refine(&self.style);
            let track = slider.track(track, bounds, 1., window, cx);
            effect(track).opacity(if slider.disabled { 0.5 } else { 1. })
        })
    }
}

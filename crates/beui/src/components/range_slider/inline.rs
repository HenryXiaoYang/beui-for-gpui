use super::{
    RADIUS, SPRING_BOUNCY, dot, fill, focus_outline,
    shapes::{self, shape},
    state::{Format, Options, slider, slider_options, snap},
};
use crate::{interaction::DragPhase, prelude::*, text::tracking, vector::drawing};
use gpui::relative;
use std::rc::Rc;

const STOP_COUNT: usize = 10;
const HANDLE_START: f32 = 8.;
const HANDLE_END_INSET: f32 = 12.;
const TEXT_INSET: f32 = 20.;

/// A slider with its label and value inside the track. The thumb parts around them, so that they
/// stay readable as it passes, and comes to rest on one of ten evenly spaced stops.
///
/// ```
/// # use beui::{range_slider::InlineSlider, prelude::*};
/// InlineSlider::new("size")
///     .label("Icon size")
///     .min(8.)
///     .max(128.)
///     .step(8.)
///     .default_value(48.)
///     .format_value_text(|size| format!("{size} pixels"));
/// ```
#[derive(IntoElement)]
pub struct InlineSlider {
    id: ElementId,
    options: Options,
    label: SharedString,
    format: Format,
    show_ticks: bool,
    style: StyleRefinement,
}

impl InlineSlider {
    /// Its [`step`](Self::step) rounds the values of the stops. A drag passes through the values
    /// between them, with as many decimals as the step has.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            options: Options::default(),
            label: SharedString::default(),
            format: Rc::new(|value| value.to_string().into()),
            show_ticks: true,
            style: StyleRefinement::default(),
        }
    }

    /// Short text on the left, which also names the slider for assistive technology.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Formats the value on the right.
    pub fn format<S: Into<SharedString>>(mut self, format: impl Fn(f64) -> S + 'static) -> Self {
        self.format = Rc::new(move |value| format(value).into());
        self
    }

    /// Whether to draw a dot at each stop that isn't behind text. On by default.
    pub fn show_ticks(mut self, show: bool) -> Self {
        self.show_ticks = show;
        self
    }
}

slider_options!(InlineSlider);

/// A place where the thumb rests, and what it means.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Stop {
    value: f64,
    x: f32,
}

/// The stops span the whole track evenly. The text only hides their dots.
fn stops(min: f64, max: f64, step: f64, end: f32) -> Vec<Stop> {
    let mut values: Vec<f64> = (0..STOP_COUNT)
        .map(|i| {
            let along = i as f64 / (STOP_COUNT - 1) as f64;
            snap(min + along * (max - min), min, max, step)
        })
        .collect();
    values.dedup();
    let last = values.len().saturating_sub(1).max(1) as f32;
    let stop = |(i, value)| Stop {
        value,
        x: HANDLE_START + i as f32 / last * (end - HANDLE_START),
    };
    values.into_iter().enumerate().map(stop).collect()
}

/// What `at` is on the other scale: values and places agree at every stop, and in between.
fn between_stops(
    stops: &[Stop],
    at: f64,
    from: impl Fn(&Stop) -> f64,
    to: impl Fn(&Stop) -> f64,
) -> f64 {
    let above = stops.partition_point(|stop| from(stop) < at);
    let Some(upper) = stops.get(above).or(stops.last()) else {
        return at;
    };
    let lower = &stops[above.saturating_sub(1).min(stops.len() - 1)];
    if from(lower) == from(upper) {
        return to(upper);
    }
    let along = (at - from(lower)) / (from(upper) - from(lower));
    to(lower) + along * (to(upper) - to(lower))
}

/// How many decimals a step implies.
fn precision(step: f64) -> i32 {
    let step = if step > 0. { step } else { 1. };
    let digits = format!("{step:.6}");
    let decimals = digits.split_once('.').map_or("", |(_, decimals)| decimals);
    decimals.trim_end_matches('0').len() as i32
}

struct Thumb {
    /// Where it was last drawn.
    x: f32,
    held: Option<Held>,
    /// Where it is going, or `None` if it has to set off anew. Every trip starts from a
    /// standstill, so each has its own animation.
    target: Option<f32>,
    trip: usize,
    from: f32,
}

#[derive(Clone, Copy)]
struct Held {
    /// Where the thumb is held, from its left edge.
    offset: f32,
    x: f32,
}

impl RenderOnce for InlineSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let id = self.id.clone();
        let mut options = self.options;
        let step = if options.step > 0. { options.step } else { 1. };
        options.step = 10f64.powi(-precision(step));
        if options.aria_label.is_none() && !self.label.is_empty() {
            options.aria_label = Some(self.label.clone());
        }
        options
            .format_value_text
            .get_or_insert_with(|| self.format.clone());
        window.with_id(id.clone(), |window| {
            let slider = slider(options, window, cx);
            let bounds = bounds_tracker("bounds", window, cx);
            let label_bounds = bounds_tracker("label", window, cx);
            let readout_bounds = bounds_tracker("readout", window, cx);
            let width_of = |tracker: &crate::interaction::BoundsTracker, otherwise| {
                tracker
                    .get(cx)
                    .map_or(otherwise, |bounds| f32::from(bounds.size.width))
            };
            // beUI's own guesses for before the first layout.
            let width = width_of(&bounds, 292.);
            let label_end = TEXT_INSET + width_of(&label_bounds, 22.);
            let readout_start = width - TEXT_INSET - width_of(&readout_bounds, 24.);

            let end = (width - HANDLE_END_INSET).max(HANDLE_START);
            let stops = stops(slider.min, slider.max, step, end);
            let (value_of, place_of) = (|stop: &Stop| stop.value, |stop: &Stop| f64::from(stop.x));
            let resting = between_stops(&stops, slider.current, value_of, place_of) as f32;

            let thumb = window.use_keyed_state("thumb", cx, |_, _| Thumb {
                x: resting,
                held: None,
                target: Some(resting),
                trip: 0,
                from: resting,
            });
            let (held, trip, from) = thumb.update(cx, |thumb, _| {
                if slider.disabled {
                    thumb.held = None;
                }
                if thumb.held.is_none() && thumb.target != Some(resting) {
                    thumb.trip += 1;
                    thumb.from = thumb.x;
                    thumb.target = Some(resting);
                }
                (thumb.held, thumb.trip, thumb.from)
            });
            let x = match held {
                Some(held) => held.x,
                None if reduce => resting,
                None => animated_from(
                    ("glide", trip),
                    from,
                    resting,
                    motion::SPRING_GLIDE,
                    window,
                    cx,
                ),
            };
            thumb.update(cx, |thumb, _| thumb.x = x);

            // Parts over six pixels at each edge of a text, rather than at once.
            let overlap = |start: f32, end: f32| ((x + 4. - start) / 6.).min((end - x) / 6.);
            let split = overlap(TEXT_INSET, label_end)
                .max(overlap(readout_start, width - TEXT_INSET))
                .clamp(0., 1.);
            let grown = if held.is_some() && !reduce { 1.35 } else { 1. };
            let grown = animated("grown", grown, SPRING_BOUNCY, window, cx);

            let hides = |x: f32, start: f32, end: f32| x + 2. >= start && x - 2. <= end;
            let ticks: Vec<f32> = stops
                .iter()
                .map(|stop| stop.x)
                .filter(|&x| {
                    self.show_ticks
                        && !hides(x, TEXT_INSET, label_end)
                        && !hides(x, readout_start, width - TEXT_INSET)
                })
                .collect();
            let under = drawing(move |bounds, window, _| {
                let height = bounds.size.height.into();
                let right = if x >= end { width - 2. } else { x + 8. };
                let mut shapes = vec![fill(right, width, height, alpha(theme.foreground, 0.15))];
                let color = alpha(theme.foreground, 0.25);
                shapes.extend(ticks.iter().map(|&x| dot(x, height, color, window)));
                shapes::paint(bounds, &shapes, window);
            });
            let over = drawing(move |bounds, window, _| {
                let part = if reduce { 0. } else { split };
                let cap = |top: f32| {
                    let middle = 20. + (top + 2. - 20.) * grown;
                    shape(x, middle - 2., 4., 4., theme.foreground).stretch(grown)
                };
                let stem = shape(x, 8., 4., 24., alpha(theme.foreground, 1. - split));
                let shapes = [cap(8. - part), stem.stretch(grown), cap(28. + part)];
                shapes::paint(bounds, &shapes, window);
            });

            // A text that is cut short is as wide as it may be, not as what is left of it. The copy
            // without height sees to that.
            let words = |content: crate::text::Text,
                         whole: crate::text::Text,
                         tracker: &crate::interaction::BoundsTracker| {
                div()
                    .absolute()
                    .top(relative(0.5))
                    .mt(px(-10.))
                    .max_w(relative(0.4))
                    .overflow_hidden()
                    .type_sm()
                    .medium()
                    .text_color(theme.foreground)
                    .child(tracker.probe())
                    .child(content.truncate())
                    .child(div().h_0().overflow_hidden().child(whole.nowrap()))
            };
            let label = || text(self.label.clone());
            let readout = (self.format)(slider.current);
            let readout = || text(readout.clone()).tracking(tracking::TIGHT).tabular();
            let mut track = div()
                .id(id)
                .relative()
                .h_10()
                .w_full()
                .overflow_hidden()
                .rounded(px(RADIUS))
                .bg(theme.muted)
                .child(bounds.probe())
                .child(under.cover())
                .child(words(label(), label(), &label_bounds).left_5())
                .child(words(readout(), readout(), &readout_bounds).right_5())
                .child(over.cover())
                .when(slider.ring, |this| {
                    this.child(focus_outline(theme.muted_foreground))
                });
            track.style().refine(&self.style);

            let (current, min, max) = (slider.current, slider.min, slider.max);
            let values: Vec<f64> = stops.iter().map(|stop| stop.value).collect();
            let track = slider.controls(track, move |key| match key {
                "right" | "up" => values.iter().copied().find(|v| *v > current).or(Some(max)),
                "left" | "down" => values.iter().copied().rfind(|v| *v < current).or(Some(min)),
                "pageup" => Some(max),
                "pagedown" => Some(min),
                _ => None,
            });
            let (press, commit) = (slider.follow_press(), slider.commit.clone());
            let track = slider.drag(
                track,
                slider.dragging,
                window,
                cx,
                move |event, window, cx| {
                    let Some(at) = bounds.local(event.position, cx) else {
                        return;
                    };
                    let at = f32::from(at.x);
                    press(event.phase, cx);
                    match event.phase {
                        // Holding the thumb keeps the exact point. A press elsewhere waits for the
                        // release, so that it glides to a stop without a jump on the way.
                        DragPhase::Start => thumb.update(cx, |thumb, _| {
                            let on_thumb = (at - thumb.x - 2.).abs() <= 12.;
                            thumb.held = Some(Held {
                                offset: if on_thumb { at - thumb.x } else { 2. },
                                x: thumb.x,
                            });
                        }),
                        DragPhase::Move => {
                            let moved = thumb.update(cx, |thumb, cx| {
                                let held = thumb.held.as_mut()?;
                                held.x = (at - held.offset).max(HANDLE_START).min(end);
                                cx.notify();
                                Some(held.x)
                            });
                            if let Some(x) = moved {
                                commit(
                                    between_stops(&stops, x.into(), place_of, value_of),
                                    window,
                                    cx,
                                );
                            }
                        }
                        DragPhase::End => {
                            let Some(held) = thumb.update(cx, |thumb, _| {
                                thumb.target = None;
                                thumb.held.take()
                            }) else {
                                return;
                            };
                            let away = |stop: &&Stop| (stop.x - (at - held.offset)).abs();
                            let nearest = stops.iter().min_by(|a, b| away(a).total_cmp(&away(b)));
                            if let Some(stop) = nearest {
                                commit(stop.value, window, cx);
                            }
                        }
                    }
                },
            );
            effect(track).opacity(if slider.disabled { 0.5 } else { 1. })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stops_are_even_and_within_the_range() {
        let stops = stops(8., 128., 8., 372.);
        assert_eq!(stops.len(), 10);
        assert_eq!((stops[0].value, stops[0].x), (8., 8.));
        assert_eq!((stops[9].value, stops[9].x), (128., 372.));
        assert_eq!(stops[3].value, 48.);
    }

    #[test]
    fn a_short_range_has_a_stop_per_value() {
        let values = |min, max| -> Vec<f64> {
            let stops = stops(min, max, 1., 100.);
            stops.iter().map(|stop| stop.value).collect()
        };
        assert_eq!(values(0., 3.), [0., 1., 2., 3.]);
        assert_eq!(values(5., 5.), [5.]);
    }

    #[test]
    fn places_and_values_agree() {
        let stops = stops(0., 90., 1., 98.);
        let place = |value| between_stops(&stops, value, |s| s.value, |s| s.x.into());
        let value = |x| between_stops(&stops, x, |s| s.x.into(), |s| s.value);
        assert_eq!((place(0.), place(90.)), (8., 98.));
        assert!((place(15.) - 23.).abs() < 1e-4);
        assert!((value(place(47.)) - 47.).abs() < 1e-4);
        let single = [Stop { value: 5., x: 8. }];
        assert_eq!(between_stops(&single, 5., |s| s.value, |s| s.x.into()), 8.);
    }

    #[test]
    fn decimals_come_from_the_step() {
        assert_eq!([8., 0.5, 0.25, 10.].map(precision), [0, 1, 2, 0]);
    }
}

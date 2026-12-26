use super::{
    coast::spring,
    glide,
    state::{Format, Options, slider, slider_options},
};
use crate::prelude::*;
use gpui::relative;

/// Loose enough that the bubble keeps leaning a beat after the pointer stops.
const SPRING_TILT: [f64; 3] = [260., 22., 0.4];
/// The speed, in percent of the track per second, at which it leans the most.
const FULL_TILT: f32 = 320.;

/// A slider whose value pops out of the thumb in a bubble while you hold it. The bubble leans and
/// squashes with the speed of the drag, and settles upright when it stops.
///
/// ```
/// # use beui::{range_slider::BubbleSlider, prelude::*};
/// BubbleSlider::new("zoom").aria_label("Zoom").format(|value| format!("{value}%"));
/// ```
#[derive(IntoElement)]
pub struct BubbleSlider {
    id: ElementId,
    options: Options,
    format: Option<Format>,
    style: StyleRefinement,
}

impl BubbleSlider {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            options: Options::default(),
            format: None,
            style: StyleRefinement::default(),
        }
    }

    /// Formats the value in the bubble.
    pub fn format<S: Into<SharedString>>(mut self, format: impl Fn(f64) -> S + 'static) -> Self {
        self.format = Some(std::rc::Rc::new(move |value| format(value).into()));
        self
    }
}

slider_options!(BubbleSlider);

/// How far the bubble leans, from -1 to 1, against the direction the thumb moves in: a `useSpring`
/// on the `useVelocity` of its place.
struct Lean {
    at: f64,
    speed: f64,
    to: f64,
    since: f64,
    /// Where the thumb was, how fast, and where it was going.
    percent: f32,
    thumb_speed: f32,
    goal: f32,
    dragging: bool,
    /// Whether `useVelocity` reads before the thumb has moved, and so a frame late. It does from
    /// when the thumb gets a new goal on its way until the slider renders again.
    late: bool,
}

impl Lean {
    fn new(percent: f32, now: f64) -> Self {
        Self {
            at: 0.,
            speed: 0.,
            to: 0.,
            since: now,
            percent,
            thumb_speed: 0.,
            goal: percent,
            dragging: false,
            late: false,
        }
    }

    /// Returns where it is, and whether it has more to do.
    fn step(&mut self, percent: f32, goal: f32, dragging: bool, now: f64) -> (f32, bool) {
        if now > self.since {
            let passed = now - self.since;
            (self.at, self.speed) = spring(SPRING_TILT, [self.at, self.to], self.speed, passed);
            if self.speed.abs() <= 0.01 && (self.at - self.to).abs() <= 0.001 {
                (self.at, self.speed) = (self.to, 0.);
            }
            // `motion` counts no more than this, which a thumb that sets off has always waited.
            let longest = 0.03;
            let moved = self.thumb_speed != 0.;
            let passed = if moved { passed.min(longest) } else { longest };
            let thumb_speed = (percent - self.percent) / passed as f32;
            let renders = goal != self.goal || dragging != self.dragging;
            let read = if self.late && !renders {
                self.thumb_speed
            } else {
                thumb_speed
            };
            if renders {
                self.late = goal != self.goal && moved;
            }
            self.to = f64::from(-(read / FULL_TILT).clamp(-1., 1.));
            (self.percent, self.thumb_speed, self.since) = (percent, thumb_speed, now);
            (self.goal, self.dragging) = (goal, dragging);
        }
        let moves = self.at != self.to || self.to != 0. || self.thumb_speed != 0.;
        (self.at as f32, moves)
    }
}

impl RenderOnce for BubbleSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let id = self.id.clone();
        let mut options = self.options;
        if options.format_value_text.is_none() {
            options.format_value_text = self.format.clone();
        }
        window.with_id(id.clone(), |window| {
            let slider = slider(options, window, cx);
            let percent = glide(slider.percent, window, cx);
            let left = relative(percent / 100.);
            let now = motion::now(cx);
            let lean = window.use_keyed_state("lean", cx, |_, _| Lean::new(percent, now));
            let (lean, leaning) = lean.update(cx, |lean, _| {
                lean.step(percent, slider.percent, slider.dragging, now)
            });
            if leaning {
                window.request_animation_frame();
            }
            let grown = if slider.dragging && !reduce { 1.25 } else { 1. };
            let grown = animated("grown", grown, motion::SPRING_PRESS, window, cx);
            let black = gpui::black();
            let thumb = div()
                .size_5()
                .rounded_full()
                .border_2()
                .border_color(theme.primary)
                .bg(theme.background)
                .child(
                    box_shadow(
                        px(10.),
                        [
                            shadow(0., 1., 3., 0., alpha(black, 0.1)),
                            shadow(0., 1., 2., -1., alpha(black, 0.1)),
                        ],
                    )
                    .border(2.),
                );
            let thumb = div()
                .absolute()
                .left(left)
                .top(px(-6.))
                .ml(px(-10.))
                .child(effect(thumb).transform(crate::Transform::new().scale(grown)));

            let leave = Transition::tween(0.12, Ease::CSS_OUT);
            let enter = if reduce { leave } else { motion::SPRING_PANEL };
            let bubble = presence("bubble", slider.dragging, enter, leave, window, cx);
            let bubble = bubble.map(|presence| {
                let readout = match &self.format {
                    Some(format) => format(slider.current),
                    None => slider.current.to_string().into(),
                };
                let bubble = div()
                    .relative()
                    .flex_none()
                    .rounded_full()
                    .bg(theme.primary)
                    .px_3()
                    .py_1()
                    .type_sm()
                    .medium()
                    .text_color(theme.primary_foreground)
                    .child(box_shadow(
                        px(9999.),
                        [
                            shadow(0., 4., 6., -1., alpha(black, 0.1)),
                            shadow(0., 2., 4., -2., alpha(black, 0.1)),
                        ],
                    ))
                    .child(text(readout).nowrap().tabular())
                    .child(
                        div()
                            .absolute()
                            .bottom(px(-4.))
                            .left(relative(0.5))
                            .ml(px(-5.))
                            .child(
                                effect(div().size_2p5().rounded(px(3.)).bg(theme.primary))
                                    .transform(crate::Transform::new().rotate(45.)),
                            ),
                    );
                let transform = if reduce {
                    crate::Transform::new()
                } else {
                    let (scale, y) = if presence.open { (1., 0.) } else { (0.5, 8.) };
                    let move_to = if presence.open { enter } else { leave };
                    let scale = animated_from("scale", 0.4, scale, move_to, window, cx);
                    let y = animated_from("y", 10., y, move_to, window, cx);
                    crate::Transform::new()
                        .translate(0., y)
                        .scale(scale)
                        .scale_xy(1. + lean.abs() * 0.18, 1. - lean.abs() * 0.12)
                        .rotate(lean * 16.)
                };
                div()
                    .absolute()
                    .bottom_6()
                    .left(left)
                    .w_0()
                    .flex()
                    .justify_center()
                    .child(
                        effect(bubble)
                            .origin(0.5, 1.)
                            .opacity(presence.progress)
                            .transform(transform),
                    )
            });

            let bounds = bounds_tracker("bounds", window, cx);
            // The thumb can be grabbed where it hangs over an end, too.
            let width = bounds
                .get(cx)
                .map_or(0., |bounds| f32::from(bounds.size.width));
            let place = width * percent / 100.;
            // Eight pixels are hard to hit, so what takes the pointer is taller than the track.
            let handle = div()
                .id("handle")
                .absolute()
                .top(px(-20.))
                .bottom(px(-20.))
                .left(px((place - 10.).min(0.)))
                .right(px((width - place - 10.).min(0.)));
            let outline = slider.focused.then(|| {
                div()
                    .absolute()
                    .top(px(-20.))
                    .bottom(px(-20.))
                    .left_0()
                    .right_0()
                    .child(box_shadow(
                        px(24.),
                        [ring(4., alpha(theme.foreground, 0.3))],
                    ))
            });
            let track = div()
                .relative()
                .h_2()
                .w_full()
                .rounded_full()
                .bg(theme.muted)
                .child(bounds.probe())
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .top_0()
                        .h_full()
                        .w(left)
                        .rounded_full()
                        .bg(theme.primary),
                )
                .child(thumb)
                .children(bubble)
                .children(outline)
                .child(slider.track(handle, bounds, 1., window, cx));
            let mut root = div()
                .id(id)
                .relative()
                .flex()
                .items_end()
                .h_20()
                .w_full()
                .px_5()
                .pb_5()
                .child(track);
            root.style().refine(&self.style);
            effect(root).opacity(if slider.disabled { 0.5 } else { 1. })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ten moves of a pointer, a frame apart, and what follows. From `motion`'s own `useSpring`.
    #[test]
    fn it_leans_with_the_speed_and_comes_to_rest() {
        let mut lean = Lean::new(28., 0.);
        let thumb = [28., 28.547, 29.977, 32.206, 35.078, 38.449, 42.204, 46.253];
        let mut at = 0.;
        for (nth, percent) in thumb.into_iter().enumerate() {
            let goal = 33. + 5. * nth as f32;
            (at, _) = lean.step(percent, goal, true, (nth + 1) as f64 * 0.016);
        }
        assert!((-0.35..-0.25).contains(&at), "{at}");
        let mut moves = true;
        for nth in 9..200 {
            (at, moves) = lean.step(46.253, 68., true, f64::from(nth) * 0.016);
        }
        assert_eq!((at, moves), (0., false));
    }
}

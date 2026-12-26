//! beUI's `axis.tsx`: grid lines and labels at round values.

use super::{Format, placed};
use crate::{
    prelude::*,
    vector::{Placement, Stroke, SvgPath},
};
use gpui::Bounds;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Axis {
    /// Values from left to right.
    X,
    /// Values from top to bottom.
    Y,
}

#[derive(Clone, Copy)]
pub(crate) struct Tick {
    pub value: f64,
    pub at: f32,
    pub opacity: f32,
}

/// The ticks as this frame shows them. One that stays when the scale changes glides to its new
/// place, a new one fades in where it belongs, and an old one fades out on its way.
pub(crate) fn ticks(
    values: &[f64],
    position: impl Fn(f64) -> f32,
    window: &mut Window,
    cx: &mut App,
) -> Vec<Tick> {
    const ENTER: Transition = Transition::tween(0.16, Ease::OUT);
    const EXIT: Transition = Transition::tween(0.1, Ease::OUT);
    // Zero has two signs.
    let keys: Vec<u64> = values.iter().map(|value| (value + 0.).to_bits()).collect();
    let present = motion::presence_list("ticks", &keys, ENTER, EXIT, window, cx);
    let spring = spring(cx);
    let ticks = present.into_iter().map(|tick| {
        let value = f64::from_bits(tick.key);
        window.with_id(("tick", tick.key), |window| {
            let heading = window.use_keyed_state("heading", cx, |_, _| position(value));
            let heading = heading.update(cx, |heading, _| {
                if tick.presence.open {
                    *heading = position(value);
                }
                *heading
            });
            let opacity = if tick.initial && tick.presence.open {
                1.
            } else {
                tick.presence.progress
            };
            Tick {
                value,
                at: animated("at", heading, spring, window, cx),
                opacity,
            }
        })
    });
    ticks.collect()
}

/// What marks and labels move on.
pub(crate) fn spring(cx: &App) -> Transition {
    if motion::reduced_motion(cx) {
        Transition::NONE
    } else {
        motion::SPRING_LAYOUT
    }
}

/// Lines across the plot, `from` one side `to` the other.
pub(crate) fn paint_grid(
    ticks: &[Tick],
    axis: Axis,
    (from, to): (f32, f32),
    bounds: Bounds<Pixels>,
    color: Hsla,
    window: &mut Window,
) {
    for tick in ticks {
        let ([ax, ay], [bx, by]) = match axis {
            Axis::X => ([tick.at, from], [tick.at, to]),
            Axis::Y => ([from, tick.at], [to, tick.at]),
        };
        let line = SvgPath::builder().move_to(ax, ay).line_to(bx, by).build();
        let strength = if tick.value == 0. { 0.3 } else { 0.12 };
        let color = color.opacity(strength * tick.opacity);
        let at = Placement::at(bounds.origin, 1.);
        line.stroke(Stroke::new(1.), at, color, window);
    }
}

/// The values, for the left gutter of a plot that is `offset` wide or in a row that starts at
/// `offset`.
pub(crate) fn tick_labels(
    ticks: &[Tick],
    axis: Axis,
    offset: f32,
    format: &Format,
    color: Hsla,
) -> Vec<impl IntoElement + use<>> {
    let label = |tick: &Tick| {
        let label = div()
            .mono()
            .type_ratio(11.)
            .text_color(color.opacity(tick.opacity))
            .child(text(format(tick.value)).tabular().nowrap());
        let at = tick.at;
        placed(label, move |size, _, _, _| match axis {
            Axis::X => point(px(at) - size.width / 2., px(offset)),
            Axis::Y => point(
                px(offset - 8.) - size.width,
                // Chrome rounds the half pixels here up.
                px(at + 0.05) - size.height / 2.,
            ),
        })
    };
    ticks.iter().map(label).collect()
}

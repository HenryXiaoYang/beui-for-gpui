//! The layers over the axes.

use super::{
    Hot, Model, dollars, ink,
    model::{Geometry, HEIGHT, WIDTH},
    plot::{Line, placement, upright},
};
use crate::{
    interaction::focus_visible,
    prelude::*,
    shared::xy::{fill, in_view, measured},
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{Bounds, FontWeight, Role, Task};
use std::{rc::Rc, time::Duration};

/// The radius of the dots.
const DOT: f32 = 3.2;

fn circle([x, y]: [f32; 2], r: f32) -> SvgPath {
    SvgPath::builder()
        .move_to(x - r, y)
        .arc_to(r, r, false, true, [x + r, y])
        .arc_to(r, r, false, true, [x - r, y])
        .close()
        .build()
}

/// The line of the past prices, which draws itself up to now. Goes inside a
/// [`PriceTargetFanSvg`](super::PriceTargetFanSvg).
#[derive(IntoElement)]
pub struct PriceTargetFanHistory {}

impl PriceTargetFanHistory {
    /// Panics when it is drawn outside a [`PriceTargetFan`](super::PriceTargetFan).
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {}
    }
}

impl RenderOnce for PriceTargetFanHistory {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let mut layer = div().id("history").cover();
        let Some(last) = model.history.len().checked_sub(1) else {
            return layer;
        };
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let draw = if reduce {
            Transition::NONE
        } else {
            Transition::tween(0.9, Ease::OUT)
        };
        let from = if reduce { 1. } else { 0. };
        let drawn = animated_from("history", from, 1., draw, window, cx);
        let focus = model.state.read(cx).handles[0].clone();
        let ringed = focus_visible("history-ring", &focus, window, cx);
        let index = model.hot_day().unwrap_or(last);
        let (date, price) = model.history[index];
        let keys = model.clone();
        layer = layer
            .role(Role::Slider)
            .aria_label(model.labels.history.clone())
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(last as f64)
            .aria_numeric_value(index as f64)
            .aria_value(format!("{date}: {}", dollars(price)))
            .track_focus(&focus)
            .on_key_down(move |event, window, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                let next = match event.keystroke.key.as_str() {
                    "left" => Hot::Day(index.saturating_sub(1)),
                    "right" => Hot::Day((index + 1).min(last)),
                    "home" => Hot::Day(0),
                    "end" => Hot::Day(last),
                    "escape" => return keys.inspect(None, window, cx),
                    _ => return,
                };
                cx.stop_propagation();
                keys.inspect(Some(next), window, cx);
            });
        layer.child(
            drawing(move |bounds, window, _| {
                let at = placement(bounds);
                let geometry = &model.geometry;
                let mut path = SvgPath::builder();
                for (index, (x, y)) in geometry.days.iter().zip(&geometry.prices).enumerate() {
                    let [x, y] = [x, y].map(|at| (at * 10.).round() / 10.);
                    path = if index == 0 {
                        path.move_to(x, y)
                    } else {
                        path.line_to(x, y)
                    };
                }
                let path = path.line_to(geometry.now[0], geometry.now[1]).build();
                let stroke = Stroke::round(1.5).trim(0., drawn);
                path.stroke(stroke, at, theme.foreground, window);
                if ringed {
                    ring_around(geometry, at, window);
                }
            })
            .size_full(),
        )
    }
}

/// The focus ring that beUI leaves to the browser. Chrome draws it twice as thick in a drawing as
/// around a button.
fn ring_around(geometry: &Geometry, at: Placement, window: &mut Window) {
    let ys = || geometry.prices.iter().copied().chain([geometry.now[1]]);
    let top = ys().fold(f32::INFINITY, f32::min);
    let bottom = ys().fold(f32::NEG_INFINITY, f32::max);
    let [left, right] = [geometry.days[0], geometry.now[0]];
    let corner = |x: f32, y: f32| at.origin + point(px(x * at.scale), px(y * at.scale));
    let bounds = Bounds::from_corners(corner(left, top), corner(right, bottom));
    for (grow, width, color) in [(7., 2., gpui::white()), (5., 4., Hsla::from(rgb(0x005fcc)))] {
        window.paint_quad(gpui::quad(
            bounds.dilate(px(grow)),
            px(grow + 2.),
            gpui::transparent_black(),
            px(width),
            color,
            gpui::BorderStyle::Solid,
        ));
    }
}

/// The targets and the curves to them. Goes inside a
/// [`PriceTargetFanSvg`](super::PriceTargetFanSvg).
#[derive(IntoElement)]
pub struct PriceTargetFanTargets {}

impl PriceTargetFanTargets {
    /// Panics when it is drawn outside a [`PriceTargetFan`](super::PriceTargetFan).
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {}
    }
}

impl RenderOnce for PriceTargetFanTargets {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let reduce = motion::reduced_motion(cx);
        let reveal = if reduce {
            Transition::NONE
        } else {
            Transition::tween(0.8, Ease::OUT).delay(0.85)
        };
        let from = if reduce { 1. } else { 0. };
        let revealed = animated_from("reveal", from, 1., reveal, window, cx);
        measured("targets", move |bounds, window, cx| {
            let scale = placement(bounds).scale;
            // The fan shows from left to right, dashes and all.
            let left = model.geometry.now[0] * scale;
            let targets: Vec<_> = (0..3)
                .map(|index| {
                    window.with_id(("target", index), |window| {
                        target(&model, index, scale, window, cx)
                    })
                })
                .collect();
            div()
                .absolute()
                .top_0()
                .left(px(left))
                .w(px((WIDTH * scale - left) * revealed))
                .h_full()
                .overflow_hidden()
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .left(px(-left))
                        .w(px(WIDTH * scale))
                        .h(px(HEIGHT * scale))
                        .children(targets),
                )
                .into_any_element()
        })
        .cover()
    }
}

fn target(
    model: &Rc<Model>,
    index: usize,
    scale: f32,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let reduce = motion::reduced_motion(cx);
    let moves = |transition: Transition| if reduce { Transition::NONE } else { transition };
    let page = cx.theme().background;
    let hot = model.hot_target();
    let on = hot == Some(index);
    let opacity = if hot.is_some() && !on { 0.3 } else { 1. };
    let fade = moves(Transition::tween(0.25, Ease::OUT));
    let opacity = animated("opacity", opacity, fade, window, cx);
    let radius = if on { 4.5 } else { DOT };
    let radius = animated("radius", radius, moves(motion::SPRING_PANEL), window, cx);
    // The line fills in every time its target is pointed at.
    const FILL: f32 = 0.35;
    let since = motion::elapsed("since", on, Some(if on { FILL } else { 0. }), window, cx);
    let filled = match (on, reduce) {
        (false, _) => 0.,
        (true, true) => 1.,
        (true, false) => Ease::OUT.at((since / FILL).min(1.)),
    };

    let target = &model.targets[index];
    let color = model.colors[index];
    let geometry = &model.geometry;
    let (now, end) = (geometry.now, [geometry.end, geometry.targets[index]]);
    let bend = geometry.bend(index);
    let marks = drawing(move |bounds, window, _| {
        let at = placement(bounds);
        // A quadratic curve as a cubic one.
        let towards = |from: [f32; 2]| [0, 1].map(|i| from[i] + (bend[i] - from[i]) * 2. / 3.);
        let curve = SvgPath::builder()
            .move_to(now[0], now[1])
            .cubic_to(towards(now), towards(end), end)
            .build();
        let (width, strength) = if on { (2.2, 1.) } else { (1.4, 0.75) };
        let dashes = Stroke::round(width).dash(2., 4., 0.);
        curve.stroke(dashes, at, color.opacity(strength), window);
        if filled > 0. {
            curve.stroke(Stroke::round(2.2).trim(0., filled), at, color, window);
        }
        let dot = circle(end, radius);
        dot.fill(at, page, window);
        dot.stroke(Stroke::new(1.6), at, color, window);
    });
    let price = Line {
        text: target.price.to_string().into(),
        at: [end[0] + 10., end[1] + 4.],
        anchor: 0.,
        size: 11.,
        weight: FontWeight::SEMIBOLD,
        color: ink(color, cx),
    };
    let written = dollars(target.price);
    let analysts = target.analysts.to_string();
    let name = [
        ("key", target.key.as_ref()),
        ("price", &written),
        ("analysts", &analysts),
    ];
    let (toggled, cleared) = (model.clone(), model.clone());
    let button = div()
        .id(("target", index))
        .size_full()
        .relative()
        .role(Role::Button)
        .aria_label(fill(&model.labels.target_button, &name))
        .aria_toggled(on.into())
        .track_focus(&model.state.read(cx).handles[index + 1])
        .on_a11y_action(gpui::AccessibleAction::Click, move |_, window, cx| {
            toggled.inspect((!on).then_some(Hot::Target(index)), window, cx);
        })
        .on_key_down(
            move |event, window, cx| match event.keystroke.key.as_str() {
                "escape" => cleared.inspect(None, window, cx),
                "enter" | "space" => {
                    cx.stop_propagation();
                    cleared.inspect((!on).then_some(Hot::Target(index)), window, cx);
                }
                _ => {}
            },
        )
        .child(marks.cover())
        .child(price.place(scale));
    div().cover().child(effect(button).opacity(opacity))
}

/// The dot at the last trade, which sends out a ring now and then. Goes inside a
/// [`PriceTargetFanSvg`](super::PriceTargetFanSvg).
#[derive(IntoElement)]
pub struct PriceTargetFanNow {}

impl PriceTargetFanNow {
    /// Panics when it is drawn outside a [`PriceTargetFan`](super::PriceTargetFan).
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {}
    }
}

/// The opacity and the scale of the ring that leaves the last trade, `since` seconds after the
/// start, and for how many seconds it stays that way: 0 while it moves.
fn pulse(since: f64) -> (Option<(f32, f32)>, f64) {
    const REST: f64 = 1.6;
    const RUN: f64 = 2.2;
    if since < REST {
        // It waits for its first turn where it will start.
        return ((since > 0.).then_some((0.45, 1.)), REST - since);
    }
    let into = (since - REST) % (RUN + REST);
    let progress = Ease::OUT.at((into / RUN).min(1.) as f32);
    let opacity = 0.45 * (1. - progress);
    // Less than that changes no pixel, long before beUI's ring ends.
    if opacity < 0.002 {
        return (None, RUN + REST - into);
    }
    (Some((opacity, 1. + 1.8 * progress)), 0.)
}

/// When the first ring began to wait, and what draws the next one.
struct Pulse {
    start: f64,
    wake: Option<Task<()>>,
}

/// The ring in this frame. It takes frames only while it moves and can be seen, since each one
/// draws the view around the chart again, all day long.
fn ring(bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) -> Option<(f32, f32)> {
    let now = motion::now(cx);
    let state = window.use_keyed_state("pulse", cx, |_, _| Pulse {
        start: now,
        wake: None,
    });
    let (ring, still) = pulse(now - state.read(cx).start);
    let wake = if !in_view(bounds, 0., window) {
        None
    } else if still == 0. {
        window.request_animation_frame();
        None
    } else {
        // Not a moment too early, or it would find that it has to wait again.
        let wait = Duration::from_secs_f64(still + 0.001);
        let view = window.current_view();
        Some(cx.spawn(async move |cx| {
            cx.background_executor().timer(wait).await;
            cx.update(|cx| cx.notify(view));
        }))
    };
    state.update(cx, |state, _| state.wake = wake);
    ring
}

impl RenderOnce for PriceTargetFanNow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let color = cx.theme().foreground;
        let still = motion::reduced_motion(cx);
        let landed = if still {
            1.
        } else {
            let land = motion::SPRING_PANEL.delay(0.85);
            animated_from("land", 0., 1., land, window, cx)
        };
        measured("now", move |bounds, window, cx| {
            let ring = if still {
                None
            } else {
                ring(bounds, window, cx)
            };
            drawing(move |bounds, window, _| {
                let at = placement(bounds);
                let now = model.geometry.now;
                if landed > 0. {
                    let dot = circle(now, DOT * landed);
                    dot.fill(at, color.opacity(landed.min(1.)), window);
                }
                if let Some((opacity, scale)) = ring {
                    let ring = circle(now, DOT * scale);
                    ring.stroke(Stroke::new(scale), at, color.opacity(opacity), window);
                }
            })
            .size_full()
            .into_any_element()
        })
        .cover()
    }
}

/// The line and dot at the inspected day, which follow the pointer along the history. Goes inside
/// a [`PriceTargetFanSvg`](super::PriceTargetFanSvg).
#[derive(IntoElement)]
pub struct PriceTargetFanCursor {}

impl PriceTargetFanCursor {
    /// Panics when it is drawn outside a [`PriceTargetFan`](super::PriceTargetFan).
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {}
    }
}

impl RenderOnce for PriceTargetFanCursor {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let theme = *cx.theme();
        let glide = if motion::reduced_motion(cx) {
            Transition::NONE
        } else {
            motion::SPRING_GLIDE
        };
        let at = model.hot_day().map(|day| {
            let geometry = &model.geometry;
            let day = [geometry.days[day], geometry.prices[day]];
            animated("cursor", day, glide, window, cx)
        });
        drawing(move |bounds, window, _| {
            let Some([x, y]) = at else { return };
            let at = placement(bounds);
            upright(x, None, theme.border_strong, at, window);
            let dot = circle([x, y], DOT);
            dot.fill(at, theme.foreground, window);
            dot.stroke(Stroke::new(1.5), at, theme.background, window);
        })
        .cover()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ring_leaves_every_few_seconds() {
        let start = Some((0.45, 1.));
        assert_eq!((pulse(0.), pulse(0.5)), ((None, 1.6), (start, 1.1)));
        assert_eq!(pulse(1.6), (start, 0.));
        let (ring, still) = pulse(2.);
        let (opacity, scale) = ring.expect("a ring on its way");
        assert!(still == 0. && opacity < 0.2 && scale > 2.);
        // It can't be seen any more, and the next one leaves on time.
        let (ring, still) = pulse(3.5);
        assert!(ring.is_none() && (still - 1.9).abs() < 1e-9);
        // The same after a week.
        let turns = 3.8 * 160_000.;
        assert!((pulse(turns + 3.5).1 - 1.9).abs() < 1e-6);
    }
}

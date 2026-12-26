//! A paper plane that flies the multiplier up a curve.

use super::{
    game::{GROWTH, Game, growth, time_at},
    scene::{
        Anchor, Burst, H, Label, MINI, Pen, REPLAY, REPLAY_DELAY, Shred, W, browser_frames, circle,
        fade_in, fall, line, miniature, nice_at_least, parachute, polyline, sheet, wrap,
    },
    shell::{Design, Outcome},
};
use crate::{
    format::to_fixed,
    motion::{elapsed, presence_list},
    palette,
    prelude::*,
    shared::casino::{EXIT, fill, format_short, primary_text, swap},
    vector::{Stroke, SvgPath},
};
use gpui::{FontWeight, linear_color_stop, linear_gradient};
use std::collections::HashMap;

/// The y labels sit in the right pad; the left one clears the parked plane's tail.
const LEFT: f32 = 18.;
const RIGHT: f32 = W - 40.;
const TOP: f32 = 20.;
const BOTTOM: f32 = H - 24.;
/// The axes start at 8s and 2.2×, then grow so that the head stays near 82% across and 72% up.
const X_MIN: f64 = 8.;
const Y_MIN: f64 = 2.2;
const HEAD_X: f64 = 0.82;
const HEAD_Y: f64 = 0.72;
const ENTER: Transition = Transition::tween(0.15, Ease::OUT);
/// The crashed plane tumbles out of the sky.
const TUMBLE_SECONDS: f32 = 0.6;

/// The scales of the graph at a moment.
#[derive(Clone, Copy)]
struct Axes {
    x_max: f64,
    y_max: f64,
}

impl Axes {
    fn new(t: f64) -> Self {
        Self {
            x_max: (t / HEAD_X).max(X_MIN),
            y_max: (1. + (growth(t) - 1.) / HEAD_Y).max(Y_MIN),
        }
    }

    fn x(self, seconds: f64) -> f32 {
        LEFT + (seconds / self.x_max) as f32 * (RIGHT - LEFT)
    }

    fn y(self, value: f64) -> f32 {
        BOTTOM - ((value - 1.) / (self.y_max - 1.)) as f32 * (BOTTOM - TOP)
    }

    /// The curve, sampled densely enough that the bend reads as smooth.
    fn curve(self, from: f64, to: f64) -> Vec<[f32; 2]> {
        (0..=48)
            .map(|i| {
                let seconds = from + (to - from) * f64::from(i) / 48.;
                [self.x(seconds), self.y(growth(seconds))]
            })
            .collect()
    }

    /// 1× and round multiples of the step, without one that is too close to the baseline.
    fn y_ticks(self) -> Vec<f64> {
        let step = nice_at_least((self.y_max - 1.) / 4.);
        let first = (1. / step + 1e-9).ceil() as u64;
        let last = ((self.y_max + 1e-9) / step).floor() as u64;
        let ticks = (first..=last)
            .map(|k| k as f64 * step)
            .filter(|value| value - 1. >= step * 0.5)
            .map(|value| to_fixed(value, 6).parse().unwrap_or(value));
        [1.].into_iter().chain(ticks).collect()
    }

    fn x_ticks(self) -> impl Iterator<Item = f64> {
        let step = nice_at_least(self.x_max / 4.);
        let count = (self.x_max / step + 1e-9).floor() as u64;
        (1..=count).map(move |i| i as f64 * step)
    }

    /// The slope of the curve on screen at its head, in degrees.
    fn slope(self, t: f64) -> f32 {
        let rise = f64::from(BOTTOM - TOP) / (self.y_max - 1.) * GROWTH * growth(t);
        let run = f64::from(RIGHT - LEFT) / self.x_max;
        (-rise).atan2(run).to_degrees() as f32
    }
}

/// A label on an axis, which keeps its last place while it fades.
#[derive(Clone)]
struct Tick {
    label: String,
    at: f32,
    /// How a line goes with it: along the baseline or in the grid. The x axis has none.
    line: Option<bool>,
}

#[derive(Clone)]
struct TargetLine {
    y: f32,
    /// It is still above the axes.
    above: bool,
    label: String,
}

/// What stays on show for a moment after it has gone.
#[derive(Default)]
struct Kept {
    ticks: HashMap<SharedString, Tick>,
    target: Option<TargetLine>,
    missed: Vec<[f32; 2]>,
}

pub(super) struct Plane;

impl Design for Plane {
    fn stage(game: &Game, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = *cx.theme();
        let Game { t, reduce, .. } = *game;
        let axes = Axes::new(t);
        let flying = t > 0. && !game.crashed;
        let kept = window.use_keyed_state("kept", cx, |_, _| Kept::default());
        let mut sheets = Vec::new();

        // The speed field only shows in flight. Places derive from t, so a skip would only flicker.
        let shown = if flying && !game.skipping { 1. } else { 0. };
        let fade = Transition::css(0.2, Ease::TAILWIND);
        let field = animated("field", shown, fade, window, cx);
        if field > 0. {
            let foreground = alpha(theme.foreground, field);
            sheets.push(sheet(W, 1., move |pen, window, _| {
                speed_field(pen, t, reduce, foreground, window);
            }));
        }

        let mut current = Vec::new();
        for value in axes.y_ticks() {
            let label = format_short(value);
            let tick = Tick {
                at: axes.y(value),
                line: Some(value == 1.),
                label: label.clone(),
            };
            current.push((SharedString::from(format!("y{label}")), tick));
        }
        for value in axes.x_ticks() {
            let short: f64 = to_fixed(value, 1).parse().unwrap_or(value);
            let seconds = short.to_string();
            let tick = Tick {
                label: fill(&game.labels.seconds, &[("seconds", &seconds)]).to_string(),
                at: axes.x(value),
                line: None,
            };
            current.push((SharedString::from(format!("x{seconds}")), tick));
        }
        let keys: Vec<_> = current.iter().map(|(key, _)| key.clone()).collect();
        let shown = presence_list("ticks", &keys, ENTER, EXIT, window, cx);
        let ticks: Vec<_> = kept.update(cx, |kept, _| {
            kept.ticks.extend(current);
            let ticks: Vec<_> = (shown.iter())
                .filter_map(|present| {
                    let p = if present.initial && present.presence.open {
                        1.
                    } else {
                        present.presence.progress
                    };
                    Some((kept.ticks.get(&present.key)?.clone(), p))
                })
                .collect();
            (kept.ticks).retain(|key, _| shown.iter().any(|present| present.key == *key));
            ticks
        });
        sheets.push(sheet(W, 1., move |pen, window, cx| {
            for (tick, opacity) in ticks {
                tick.paint(pen, opacity, window, cx);
            }
        }));

        let target = game.target.map(|target| {
            let above = target > axes.y_max;
            let value = [("multiplier", &*format_short(target))];
            let label = fill(&game.labels.auto_mark, &value);
            TargetLine {
                y: axes.y(target.min(axes.y_max)),
                above,
                label: format!("{label}{}", if above { " ↑" } else { "" }),
            }
        });
        if let Some(present) = presence("target", target.is_some(), ENTER, EXIT, window, cx) {
            let target = kept.update(cx, |kept, _| {
                if target.is_some() {
                    kept.target = target;
                }
                kept.target.clone()
            });
            if let Some(target) = target {
                sheets.push(sheet(W, 1., move |pen, window, cx| {
                    target.paint(pen, present.progress, window, cx);
                }));
            }
        }

        let cash_t = game.cashed.map(time_at);
        let tone = if game.lost {
            palette::ROSE_500.into()
        } else {
            theme.primary
        };
        let tone = animated("line-tone", tone, Transition::CSS, window, cx);
        let flown = axes.curve(0., cash_t.map_or(t, |cash_t| cash_t.min(t)));
        let base = axes.y(1.);
        sheets.push(sheet(W, 1., move |pen, window, _| {
            let from = flown.first().map_or(LEFT, |from| from[0]);
            let to = flown.last().map_or(LEFT, |to| to[0]);
            let area = flown.iter().copied().chain([[to, base], [from, base]]);
            // The page's own color and not the line's: that is what the gradient inherits in beUI.
            let ink = theme.foreground;
            let shade = linear_gradient(
                180.,
                linear_color_stop(alpha(ink, 0.22), 0.),
                linear_color_stop(alpha(ink, 0.), 1.),
            );
            pen.fill(&polyline(area), shade, window);
            pen.stroke(&polyline(flown), Stroke::round(3.), tone, window);
        }));

        // The trail after a cash out shows what was left on the table, until the crash.
        let missed = cash_t.filter(|cash_t| t > *cash_t && !game.crashed);
        let id = ("missed", game.round as usize);
        if let Some(present) = presence(id, missed.is_some(), ENTER, EXIT, window, cx) {
            let trail = kept.update(cx, |kept, _| {
                if let Some(from) = missed {
                    kept.missed = axes.curve(from, t);
                }
                kept.missed.clone()
            });
            let color = alpha(theme.muted_foreground, 0.5 * present.progress);
            sheets.push(sheet(W, 1., move |pen, window, _| {
                let stroke = Stroke::round(2.).dash(4., 5., 0.);
                pen.stroke(&polyline(trail), stroke, color, window);
            }));
        }

        if let (Some(cash_t), Some(cashed)) = (cash_t, game.cashed) {
            let at = [axes.x(cash_t), axes.y(cashed)];
            sheets.extend(cash_point(game, at, window, cx));
        }
        sheets.extend(head(game, axes, flying, window, cx));
        div()
            .relative()
            .size_full()
            .children(sheets)
            .into_any_element()
    }

    /// The curve replays up to the cash out, runs on dashed to the crash and ends in a cross; a
    /// missed target is a dashed line above. It has its own axes, so a skip to a huge crash still
    /// reads.
    fn miniature(
        outcome: &Outcome,
        serial: usize,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let Outcome { crash, cashed, .. } = *outcome;
        let target = outcome.missed_target();
        let after = |seconds: f32| if reduce { 0. } else { seconds };
        let draw = REPLAY.delay(after(REPLAY_DELAY));
        let from = if reduce { 1. } else { 0. };
        let drawn = animated_from(("curve", serial), from, 1., draw, window, cx);
        let rest = Transition::tween(0.25, Ease::OUT).delay(after(0.8));
        let rest = animated_from(("rest", serial), 0., 1., rest, window, cx);
        let cross = swap().delay(after(0.85));
        let cross = animated_from(("cross", serial), 0., 1., cross, window, cx);
        miniature(move |pen, window, _| {
            let [width, height] = MINI;
            let top = crash.max(target.unwrap_or(1.)).max(1.01);
            let end = time_at(top);
            let x = |seconds: f64| 4. + (seconds / end) as f32 * (width - 8.);
            let y = |value: f64| height - 4. - ((value - 1.) / (top - 1.)) as f32 * (height - 8.);
            let curve = |from: f64, to: f64| {
                polyline((0..=24).map(|i| {
                    let seconds = from + (to - from) * f64::from(i) / 24.;
                    [x(seconds), y(growth(seconds))]
                }))
            };
            let across = |y: f32| line([4., y], [width - 4., y]);
            pen.stroke(&across(height - 4.), Stroke::new(1.), theme.border, window);
            let faint = alpha(theme.muted_foreground, 0.6);
            if let Some(target) = target {
                let dashes = Stroke::new(1.).dash(2., 3., 0.);
                pen.stroke(&across(y(target)), dashes, faint, window);
            }
            let crash_t = time_at(crash);
            let traced = Stroke::round(2.).trim(0., drawn);
            let rose: Hsla = palette::ROSE_500.into();
            match cashed {
                None => pen.stroke(&curve(0., crash_t), traced, rose, window),
                Some(cashed) => {
                    let cash_t = time_at(cashed);
                    pen.stroke(&curve(0., cash_t), traced, theme.primary, window);
                    let dashes = Stroke::round(1.5).dash(2., 3., 0.);
                    pen.stroke(&curve(cash_t, crash_t), dashes, alpha(faint, rest), window);
                    let mark = circle([x(cash_t), y(cashed)], 3.);
                    pen.fill(&mark, theme.card, window);
                    pen.stroke(&mark, Stroke::new(1.5), theme.primary, window);
                }
            }
            let size = if reduce { 1. } else { 0.25 + 0.75 * cross };
            pen.at(x(crash_t), y(crash)).sized(size).stroke(
                &SvgPath::parse("M-2.5,-2.5l5,5m0,-5l-5,5"),
                Stroke::round(1.75),
                alpha(rose, cross),
                window,
            );
        })
    }
}

impl Tick {
    fn paint(self, pen: Pen, opacity: f32, window: &mut Window, cx: &App) {
        let theme = cx.theme();
        let color = alpha(theme.muted_foreground, opacity);
        let mut label = Label {
            text: self.label,
            at: [self.at, H - 8.],
            anchor: Anchor::Middle,
            level: false,
            weight: FontWeight::NORMAL,
            color,
        };
        if let Some(baseline) = self.line {
            // Grid lines fade in from the left, clear of the readout's corner.
            let rule = line([LEFT, self.at], [RIGHT, self.at]);
            if baseline {
                pen.stroke(&rule, Stroke::new(1.), alpha(theme.border, opacity), window);
            } else {
                let color = alpha(theme.foreground, 0.07 * opacity);
                pen.stroke(&rule, Stroke::new(1.), across(color, RIGHT - LEFT), window);
            }
            // On the right, past the head.
            label.at = [W - 2., self.at];
            label.anchor = Anchor::End;
            label.level = true;
        }
        pen.write(label, window);
    }
}

/// `color` for something `width` wide from the left pad, clear at 20% of the stage and full at 60%.
fn across(color: Hsla, width: f32) -> gpui::Background {
    fade_in(color, (0.2 * W - LEFT) / width, (0.6 * W - LEFT) / width)
}

impl TargetLine {
    fn paint(self, pen: Pen, opacity: f32, window: &mut Window, cx: &App) {
        if !self.above {
            // The last dash ends before the line does.
            let width = ((RIGHT - LEFT) / 9.).ceil() * 9. - 4.;
            let color = alpha(cx.theme().primary, 0.75 * opacity);
            pen.stroke(
                &line([LEFT, self.y], [RIGHT, self.y]),
                Stroke::new(1.5).dash(5., 4., 0.),
                across(color, width.min(RIGHT - LEFT)),
                window,
            );
        }
        let label = Label {
            text: self.label,
            at: [RIGHT - 4., if self.above { TOP + 4. } else { self.y - 6. }],
            anchor: Anchor::End,
            level: false,
            weight: FontWeight::MEDIUM,
            color: alpha(primary_text(cx), opacity),
        };
        pen.write(label, window);
    }
}

/// Far dots and near streaks stream past, faster as the plane climbs.
fn speed_field(pen: Pen, t: f64, reduce: bool, color: Hsla, window: &mut Window) {
    let climb = t.min(20.);
    let near = if reduce {
        0.
    } else {
        30. * t + 9. * climb * climb + 360. * (t - 20.).max(0.)
    };
    let far = near * 0.35;
    let plot = f64::from(BOTTOM - TOP);
    let width = f64::from(W);
    for i in 0..22 {
        let i = f64::from(i);
        let y = TOP + (i * 53.7 % plot) as f32;
        let dot = circle([wrap(i * 97.3 % width - far, width), y], 1.);
        pen.fill(&dot, alpha(color, 0.15), window);
    }
    let length = 4. + ((30. + 18. * climb) * 0.035).min(14.) as f32;
    for i in 0..9 {
        let i = f64::from(i);
        let y = TOP + 8. + (i * 71.3 % (plot - 16.)) as f32;
        let x = wrap(i * 151.9 % width - near, width);
        let streak = line([x, y], [x + length, y]);
        pen.stroke(&streak, Stroke::round(1.5), alpha(color, 0.1), window);
    }
}

/// Marks where the player got out, and lets a parachute drift down from there.
fn cash_point(game: &Game, at: [f32; 2], window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
    let theme = *cx.theme();
    let round = game.round as usize;
    let mut sheets = Vec::new();
    let opened = animated_from(("opened", round), 0., 1., swap(), window, cx);
    if !game.reduce {
        let swing = [-12., 9., -6., 4., 0.];
        let fall = fall(("chute", round), [2., 40.], swing, window, cx);
        if fall.opacity > 0. {
            sheets.push(sheet(W, fall.opacity, move |pen, window, _| {
                let size = 0.6 + 0.4 * opened;
                parachute(pen.at(at[0], at[1]), fall, size, theme.primary, window);
            }));
        }
    }
    let size = if game.reduce {
        1.
    } else {
        0.25 + 0.75 * opened
    };
    sheets.push(sheet(W, opened, move |pen, window, _| {
        let pen = pen.at(at[0], at[1]).sized(size);
        let mark = circle([0., 0.], 4.5);
        pen.fill(&mark, theme.card, window);
        pen.stroke(&mark, Stroke::new(2.5), theme.primary, window);
    }));
    sheets
}

/// The plane at the head of the curve, and after the crash its burst, its fall and the mark it
/// leaves.
fn head(
    game: &Game,
    axes: Axes,
    flying: bool,
    window: &mut Window,
    cx: &mut App,
) -> Vec<AnyElement> {
    let theme = *cx.theme();
    let Game { t, reduce, .. } = *game;
    let round = game.round as usize;
    // Red only for a loss, like the readout.
    let tone = if game.lost {
        palette::ROSE_500.into()
    } else if game.cashed.is_some() {
        theme.muted_foreground
    } else {
        theme.primary
    };
    let tone = animated("head-tone", tone, Transition::CSS, window, cx);
    let at = [axes.x(t), axes.y(growth(t))];
    // Banks along the curve, levelling out on the runway and easing up as it takes off. A slight bob
    // keeps it airborne.
    let bob = if flying && !reduce {
        (t * 6.).sin() as f32 * 3.
    } else {
        0.
    };
    let take_off = match (reduce, t > 0.) {
        (true, off) => f32::from(u8::from(off)),
        _ => (t / 0.6).min(1.) as f32,
    };
    let bank = axes.slope(t).max(-70.) * take_off + bob;
    let mut sheets = Vec::new();

    let mut fallen = [0., 0., 0., 1.];
    let mut opacity = 1.;
    if game.crashed && reduce {
        let gone = Transition::tween(0.2, Ease::OUT);
        opacity = 1. - animated_from(("gone", round), 0., 1., gone, window, cx);
    } else if game.crashed {
        let seconds = elapsed(("crash", round), (), Some(TUMBLE_SECONDS), window, cx);
        let burst = Burst {
            seconds,
            from: 5.,
            radius: 28.,
            path: "M0,-2.5L3,2L-3,2Z",
            center: [0., -0.25],
            shreds: shreds(),
            color: tone,
        };
        sheets.push(sheet(W, 1., move |pen, window, _| {
            burst.paint(pen.at(at[0], at[1]), window);
        }));
        let progress = (seconds / TUMBLE_SECONDS).min(1.);
        let t = Ease::IN.at(progress);
        fallen = [16. * t, 70. * t, 150. * t, 1. - 0.25 * t];
        opacity = browser_frames(&[1., 1., 0.], &[0., 0.6, 1.], Ease::CSS_OUT, progress);
    }
    if opacity > 0. {
        let [x, y, rotate, scale] = fallen;
        sheets.push(sheet(W, opacity, move |pen, window, _| {
            let (sin, cos) = bank.to_radians().sin_cos();
            // The middle of the plane's box, 3 up and banked.
            let middle = [cos + 4.5 * sin, sin - 4.5 * cos];
            let pen = pen
                .at(at[0] + x, at[1] + y)
                .around(middle, rotate, scale)
                .turned(bank)
                .at(0., -3.);
            paper_plane(pen, tone, alpha(theme.card, 0.4), window);
        }));
    }
    if game.crashed {
        let enter = swap().delay(if reduce { 0. } else { 0.35 });
        let p = animated_from(("end", round), 0., 1., enter, window, cx);
        let size = if reduce { 1. } else { 0.25 + 0.75 * p };
        sheets.push(sheet(W, p, move |pen, window, _| {
            let pen = pen.at(at[0], at[1]).sized(size);
            pen.fill(&circle([0., 0.], 7.), alpha(tone, 0.15), window);
            let cross = SvgPath::parse("M-3,-3L3,3M3,-3L-3,3");
            pen.stroke(&cross, Stroke::round(2.), tone, window);
        }));
    }
    sheets
}

/// A folded paper plane, nose to the right.
fn paper_plane(pen: Pen, color: Hsla, crease: Hsla, window: &mut Window) {
    pen.fill(
        &SvgPath::parse("M13,0L-4,-1L-8,6Z"),
        alpha(color, 0.55),
        window,
    );
    pen.fill(&SvgPath::parse("M13,0L-11,-9L-4,-1Z"), color, window);
    let fold = SvgPath::parse("M13,0L-4,-1");
    pen.stroke(&fold, Stroke::new(0.75), crease, window);
}

/// Paper shreds, spread round the head and pulled down a little. Every crash has the same shape.
fn shreds() -> Vec<Shred> {
    (0..7u8)
        .map(|i| {
            let odd = i % 2 == 1;
            let i = f32::from(i);
            let turn = if odd { 14. } else { 0. };
            let (sin, cos) = (-160. + i * 50. + turn).to_radians().sin_cos();
            let reach = 20. + i % 3. * 8.;
            Shred {
                from: [0., 0.],
                to: [cos * reach, sin * reach + 12.],
                spin: if odd { 1. } else { -1. } * (140. + i * 30.),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axes_start_fixed_and_then_grow_with_the_flight() {
        let start = Axes::new(0.);
        assert_eq!((start.x_max, start.y_max), (8., 2.2));
        assert_eq!(start.y_ticks(), [1., 1.5, 2.]);
        assert_eq!(start.x_ticks().collect::<Vec<_>>(), [2., 4., 6., 8.]);
        let later = Axes::new(20.);
        assert!((later.x(20.) - (LEFT + 0.82 * (RIGHT - LEFT))).abs() < 0.01);
        assert!((later.y(growth(20.)) - (BOTTOM - 0.72 * (BOTTOM - TOP))).abs() < 0.01);
        assert!(later.slope(20.) < 0.);
    }
}

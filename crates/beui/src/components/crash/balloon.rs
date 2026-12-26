//! A hot-air balloon by an altimeter.

use super::{
    game::{Game, growth, time_at},
    scene::{
        Anchor, Burst, CHUTE_CENTER, H, Label, MINI, Pen, REPLAY, REPLAY_DELAY, Shred, W, canopy,
        circle, clean, ellipse, fall, line, miniature, nice_at_least, parachute, polyline, rect,
        sheet, wrap,
    },
    shell::{Design, Outcome},
};
use crate::{
    motion::elapsed,
    palette,
    prelude::*,
    shared::casino::{EXIT, fill, format_short, primary_text, swap},
    vector::{Stroke, SvgPath},
};
use gpui::{FontWeight, linear_color_stop, linear_gradient, relative};

/// The balloon sits right of the centre, clear of the readout, and the tape at the right edge.
const BX: f32 = 262.;
const TAPE_X: f32 = 348.;
/// The middle of the envelope once aloft, and the tape's caret beside it.
const LEVEL: f32 = 112.;
/// The highest a target's mark sits, so that its flag stays on the stage.
const TARGET_PIN: f32 = 14.;
const GROUND: f32 = H - 24.;
/// The basket's bottom is 51 units under the envelope's middle.
const PARKED: f32 = GROUND - 51.;
/// Units of tape to a natural logarithm: 1× to 2× spans about 166.
const PER_LN: f64 = 240.;
/// The lift-off takes this long before the balloon holds and the world scrolls.
const LIFT: f64 = 1.2;
const DROP_SECONDS: f32 = 0.6;
const QUIET: Transition = Transition::css(0.2, Ease::TAILWIND);

/// Where an altitude is on screen while the balloon is at `m`.
fn level(value: f64, m: f64) -> f32 {
    LEVEL - ((value.ln() - m.ln()) * PER_LN) as f32
}

/// What stays on show for a moment after it has gone.
#[derive(Default)]
struct Kept {
    target: Option<f64>,
    y: f32,
}

pub(super) struct Balloon;

impl Design for Balloon {
    fn stage(game: &Game, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = *cx.theme();
        let Game { t, reduce, .. } = *game;
        let round = game.round as usize;
        let m = growth(t);
        // Everything that scrolls derives from ln(m), so a skip just scrolls faster.
        let climb = PER_LN * m.ln();
        let lift = match (t > 0., reduce) {
            (false, _) => 0.,
            (true, true) => 1.,
            _ => Ease::IN_OUT.at((t / LIFT).min(1.) as f32),
        };
        let by = PARKED + (LEVEL - PARKED) * lift;
        let mut sheets = Vec::new();

        let streaming = if game.skipping { 0. } else { 1. };
        let streaming = animated("streaming", streaming, QUIET, window, cx);
        let grounded = if reduce && t > 0. { 0. } else { 1. };
        let grounded = animated("grounded", grounded, QUIET, window, cx);
        if streaming > 0. {
            sheets.push(sheet(W, streaming, move |pen, window, cx| {
                clouds(pen, climb, reduce, window, cx);
                let climb = if reduce { 0. } else { climb as f32 };
                ground(pen.at(0., climb), lift, grounded, window, cx);
                if !reduce {
                    landmarks(pen, t, m, window, cx);
                }
            }));
        }

        // Ties the balloon to its reading on the tape once it holds its altitude.
        let tie = alpha(theme.foreground, 0.15 * lift);
        sheets.push(sheet(W, 1., move |pen, window, _| {
            let dashes = Stroke::new(1.).dash(2., 4., 0.);
            let tied = line([BX + 34., LEVEL], [TAPE_X - 10., LEVEL]);
            pen.stroke(&tied, dashes, tie, window);
        }));
        sheets.push(tape(m));

        let target = game.target;
        if let Some(ghost) = game.ghost {
            let id = ElementId::from(SharedString::from(format!("ghost-{ghost}")));
            let p = animated_from(id, 0., 1., swap(), window, cx);
            let y = level(ghost, m);
            // Dropped when it would print over the target's label.
            let labelled =
                target.is_none_or(|target| (y - level(target, m).max(TARGET_PIN)).abs() >= 12.);
            sheets.push(sheet(W, p, move |pen, window, _| {
                let pen = pen.at(TAPE_X, y);
                let quiet = alpha(theme.muted_foreground, 0.6);
                let dashes = Stroke::new(1.).dash(2., 2., 0.);
                pen.stroke(&line([0., 0.], [12., 0.]), dashes, quiet, window);
                let cross = SvgPath::parse("M-8.5,-2.5L-3.5,2.5M-3.5,-2.5L-8.5,2.5");
                pen.stroke(&cross, Stroke::new(1.25), quiet, window);
                if labelled {
                    pen.write(beside(format_short(ghost), theme.muted_foreground), window);
                }
            }));
        }

        let kept = window.use_keyed_state("kept", cx, |_, _| Kept::default());
        let shown = window.use_keyed_state("first", cx, |_, _| target.is_some());
        let first = shown.update(cx, |first, _| std::mem::take(first));
        let from = if first { 1. } else { 0. };
        let (to, change) = if target.is_some() {
            (1., swap())
        } else {
            (0., EXIT)
        };
        let p = animated_from("target", from, to, change, window, cx);
        if p > 0. {
            let (target, y) = kept.update(cx, |kept, _| {
                if let Some(target) = target {
                    kept.target = Some(target);
                    kept.y = level(target, m);
                }
                (kept.target, kept.y)
            });
            if let Some(target) = target {
                let labels = &game.labels;
                let above = y < TARGET_PIN;
                let label = if above {
                    let value = [("multiplier", &*format_short(target))];
                    format!("{} ↑", fill(&labels.target_mark_value, &value))
                } else {
                    labels.target_mark.to_string()
                };
                sheets.push(sheet(W, p, move |pen, window, cx| {
                    let pen = pen.at(TAPE_X, y.max(TARGET_PIN));
                    let color = alpha(theme.primary, 0.7);
                    if !above {
                        let dashes = Stroke::new(1.25).dash(3., 3., 0.);
                        pen.stroke(&line([0., 0.], [W - TAPE_X, 0.]), dashes, color, window);
                    }
                    let mut flag = Stroke::new(1.);
                    flag.join = Stroke::round(1.).join;
                    pen.stroke(&SvgPath::parse("M0,0V-10L8,-7L0,-4"), flag, color, window);
                    pen.write(beside(label, primary_text(cx)), window);
                }));
            }
        }

        if let Some(cashed) = game.cashed {
            let p = animated_from(("flag", round), 0., 1., swap(), window, cx);
            let size = if reduce { 1. } else { 0.25 + 0.75 * p };
            let y = level(cashed, m);
            sheets.push(sheet(W, p, move |pen, window, _| {
                // The middle of the pole, the flag and the line at its foot.
                let pen = pen.at(TAPE_X, y).around([7., -5.], 0., size);
                pen.stroke(
                    &line([0., 0.], [14., 0.]),
                    Stroke::new(1.5),
                    theme.primary,
                    window,
                );
                pen.fill(
                    &SvgPath::parse("M0,0V-10L8,-7L0,-4Z"),
                    theme.primary,
                    window,
                );
            }));
        }

        let caret = if game.lost {
            palette::ROSE_500.into()
        } else {
            theme.primary
        };
        let caret = animated("caret", caret, Transition::CSS, window, cx);
        let pulse = if game.pulse > 0 && !reduce {
            let swell = Transition::spring_for(0.35, 0.3);
            let id = SharedString::from(format!("pulse-{round}-{}", game.pulse));
            animated_from(ElementId::from(id), 1.5, 1., swell, window, cx)
        } else {
            1.
        };
        sheets.push(sheet(W, 1., move |pen, window, _| {
            let pen = pen.at(TAPE_X, LEVEL);
            let across = line([0., 0.], [W - TAPE_X, 0.]);
            pen.stroke(&across, Stroke::new(1.), alpha(caret, 0.5), window);
            let pen = pen.around([-5.5, 0.], 0., pulse);
            pen.fill(&SvgPath::parse("M-9,-4.5L-2,0L-9,4.5Z"), caret, window);
        }));

        // The player bails out once the balloon is aloft; on the ground there is no drop.
        if game.cashed.is_some_and(|cashed| time_at(cashed) >= LIFT) && !reduce {
            let swing = [-10., 8., -5., 3., 0.];
            let fall = fall(("chute", round), [0., 96.], swing, window, cx);
            let opened = animated_from(("opened", round), 0.5, 1., swap(), window, cx);
            if fall.opacity > 0. {
                sheets.push(sheet(W, fall.opacity, move |pen, window, _| {
                    let pen = pen.at(BX + 8., by + 48.);
                    parachute(pen, fall, opened, theme.primary, window);
                }));
            }
        }
        sheets.extend(balloon(game, lift, by, window, cx));
        div()
            .relative()
            .size_full()
            .children(sheets)
            .into_any_element()
    }

    /// A tiny altimeter: the climb rises up the tape, a parachute hangs where the player bailed out,
    /// the balloon pops at the crash, and a missed target is a dashed line above.
    fn miniature(
        outcome: &Outcome,
        serial: usize,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        const TAPE: f32 = 12.;
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let Outcome { crash, cashed, .. } = *outcome;
        let target = outcome.missed_target();
        let after = |extra: f32| if reduce { 0. } else { REPLAY_DELAY + extra };
        let from = if reduce { 1. } else { 0. };
        let draw = REPLAY.delay(after(0.));
        let drawn = animated_from(("climb", serial), from, 1., draw, window, cx);
        let rest = Transition::tween(0.25, Ease::OUT).delay(after(0.5));
        let rest = animated_from(("rest", serial), 0., 1., rest, window, cx);
        let chute = swap().delay(after(0.45));
        let chute = animated_from(("chute", serial), 0., 1., chute, window, cx);
        let pop = swap().delay(after(0.55));
        let pop = animated_from(("pop", serial), 0., 1., pop, window, cx);
        let size = move |p: f32| if reduce { 1. } else { 0.25 + 0.75 * p };
        let [width, height] = MINI;
        let top = crash.max(target.unwrap_or(1.)).max(1.01);
        // Room above the top for the popped balloon.
        let y = move |value: f64| height - 4. - (value.ln() / top.ln()) as f32 * (height - 14.);
        let rose: Hsla = palette::ROSE_500.into();
        let faint = theme.muted_foreground;
        let scale = miniature(move |pen, window, _| {
            let thin = Stroke::new(1.);
            let edge = theme.border;
            pen.stroke(&line([TAPE, 4.], [TAPE, height - 4.]), thin, edge, window);
            let foot = line([TAPE - 3., height - 4.], [TAPE + 3., height - 4.]);
            pen.stroke(&foot, thin, edge, window);
            if let Some(target) = target {
                let dashes = thin.dash(2., 3., 0.);
                let over = line([TAPE, y(target)], [width - 4., y(target)]);
                pen.stroke(&over, dashes, alpha(faint, 0.6), window);
            }
            let climbed = line([TAPE, y(1.)], [TAPE, y(cashed.unwrap_or(crash))]);
            let color = if cashed.is_some() {
                theme.primary
            } else {
                rose
            };
            pen.stroke(&climbed, Stroke::round(2.5).trim(0., drawn), color, window);
            if let Some(cashed) = cashed {
                let on = line([TAPE, y(cashed)], [TAPE, y(crash)]);
                let dashes = Stroke::new(1.5).dash(2., 3., 0.);
                pen.stroke(&on, dashes, alpha(faint, 0.6 * rest), window);
                let out = line([TAPE, y(cashed)], [34., y(cashed)]);
                pen.stroke(
                    &out,
                    thin.dash(1., 2., 0.),
                    alpha(theme.primary, 0.5),
                    window,
                );
            }
            let end = line([TAPE, y(crash)], [56., y(crash)]);
            pen.stroke(&end, thin.dash(1., 2., 0.), alpha(faint, 0.5), window);
        });
        let chute = cashed.map(|cashed| {
            sheet(width, chute, move |pen, window, _| {
                let pen = pen.at(40., y(cashed) - 5.).sized(0.6).around(
                    [0., CHUTE_CENTER],
                    0.,
                    size(chute),
                );
                canopy(pen, theme.primary, window);
            })
        });
        let faded = {
            let color = if cashed.is_some() { faint } else { rose };
            // The popped balloon, faded, with the crash's cross over it.
            sheet(width, 0.45 * pop, move |pen, window, _| {
                let pen = pen.at(64., y(crash)).around([0., POPPED], 0., size(pop));
                envelope(pen.sized(0.26), color, alpha(theme.card, 0.25), window);
            })
        };
        let cross = sheet(width, pop, move |pen, window, _| {
            let pen = pen.at(64., y(crash)).around([0., POPPED], 0., size(pop));
            let cross = SvgPath::parse("M-3,-3L3,3M3,-3L-3,3");
            pen.stroke(&cross, Stroke::round(1.75), rose, window);
        });
        div()
            .relative()
            .child(scale)
            .children(chute)
            .child(faded)
            .child(cross)
            .into_any_element()
    }
}

/// The middle of the miniature's balloon.
const POPPED: f32 = 2.5 * 0.26;

/// A label left of the tape.
fn beside(text: String, color: Hsla) -> Label {
    Label {
        text,
        at: [-12., 0.],
        anchor: Anchor::End,
        level: true,
        weight: FontWeight::NORMAL,
        color,
    }
}

/// Two depths: far clouds are small, faint and slow; near ones bigger and quicker. They speed up
/// as the climb goes on, up to 100×.
fn clouds(pen: Pen, climb: f64, reduce: bool, window: &mut Window, cx: &App) {
    const CLOUDS: [(f32, f64, f32, f64, f32); 6] = [
        (60., 40., 0.7, 0.45, 0.04),
        (200., 150., 0.6, 0.45, 0.04),
        (310., 250., 0.75, 0.45, 0.04),
        (150., 90., 1.1, 1.4, 0.07),
        (290., 20., 1.2, 1.4, 0.07),
        (90., 220., 1., 1.4, 0.07),
    ];
    let eased = climb.min(PER_LN * 100f64.ln());
    let travel = if reduce {
        0.
    } else {
        climb + eased * eased / 600. + eased / 300. * (climb - eased)
    };
    let foreground = cx.theme().foreground;
    for (x, y, size, speed, opacity) in CLOUDS {
        let y = wrap(y + travel * speed, f64::from(H) + 40.) - 20.;
        // One outline, so that its parts don't show through each other.
        let cloud = SvgPath::builder()
            .move_to(-13., -4.)
            .arc_to(8., 8., false, true, [CLOUD_DIP[0], CLOUD_DIP[1]])
            .arc_to(6., 6., false, true, [12.657, -4.])
            .line_to(13., -4.)
            .arc_to(5., 5., false, true, [13., 6.])
            .line_to(-13., 6.)
            .arc_to(5., 5., false, true, [-13., -4.])
            .close()
            .build();
        pen.at(x, y)
            .sized(size)
            .fill(&cloud, alpha(foreground, opacity), window);
    }
}

/// Where the two puffs of a cloud meet above it.
const CLOUD_DIP: [f32; 2] = [2.697, -6.181];

fn ground(pen: Pen, lift: f32, opacity: f32, window: &mut Window, cx: &App) {
    let theme = cx.theme();
    let soil = rect([0., GROUND], W, H - GROUND, 0.);
    pen.fill(&soil, alpha(theme.foreground, 0.05 * opacity), window);
    let edge = line([0., GROUND], [W, GROUND]);
    pen.stroke(&edge, Stroke::new(1.), alpha(theme.border, opacity), window);
    let shade = ellipse([BX, GROUND + 3.], 14., 2.5);
    let color = alpha(theme.foreground, 0.1 * (1. - lift) * opacity);
    pen.fill(&shade, color, window);
}

/// A flock at 3×, a jet at 10× and a satellite at 100×, each brighter as the balloon passes it.
fn landmarks(pen: Pen, t: f64, m: f64, window: &mut Window, cx: &App) {
    let theme = cx.theme();
    for (value, x) in [
        (3., 208.),
        // The jet crosses slowly, nose left.
        (10., 204. - ((t - time_at(10.)) * 2.5) as f32),
        (100., 210.),
    ] {
        let y = level(value, m);
        if !(-30. ..=H + 30.).contains(&y) {
            continue;
        }
        let off = (y - LEVEL).abs();
        let near = if off < 40. {
            0.5 + 0.5 * (std::f32::consts::PI * off / 40.).cos()
        } else {
            0.
        };
        let color = alpha(theme.foreground, 0.4 + 0.4 * near);
        let pen = pen.at(x, y);
        if value == 3. {
            for (x, y, phase) in [(0., 0., 0.), (-11., 7., 1.3), (10., 9., 2.6)] {
                let tip = y - (t * 9. + phase).sin() as f32 * 2.5;
                let bird = polyline([[x - 4., tip], [x, y], [x + 4., tip]]);
                pen.stroke(&bird, Stroke::round(1.25), color, window);
            }
        } else if value == 10. {
            let trail = line([9., 0.], [30., 0.]);
            pen.stroke(&trail, Stroke::round(1.5), alpha(color, 0.35), window);
            pen.fill(
                &SvgPath::parse("M-7,0L-4,-1.5H7L9,-4.5H10L9.5,0Z"),
                color,
                window,
            );
            pen.fill(
                &SvgPath::parse("M-1,-0.5L4,4.5H5.5L3.5,-0.5Z"),
                color,
                window,
            );
        } else {
            pen.fill(&rect([-3., -2.5], 6., 5., 1.), color, window);
            let thin = Stroke::new(1.);
            pen.stroke(&rect([-13., -2.], 8., 4., 0.), thin, color, window);
            pen.stroke(&rect([5., -2.], 8., 4., 0.), thin, color, window);
            pen.stroke(
                &SvgPath::parse("M-5,0H-3M3,0H5M0,-2.5V-6"),
                thin,
                color,
                window,
            );
            let blink = if (t * 5.).sin() > 0.2 { 1. } else { 0.15 };
            let light = alpha(theme.primary, (0.4 + 0.4 * near) * blink);
            pen.fill(&circle([0., -7.], 1.25), light, window);
        }
    }
}

/// A tick of the altimeter, and how much of it and its label show.
#[derive(Debug, PartialEq)]
struct Tick {
    value: f64,
    y: f32,
    tick: f32,
    label: f32,
}

/// The next step up the 1, 2, 5 ladder.
fn next_step(step: f64) -> f64 {
    let unit = (step / 10f64.powf((step.log10() + 1e-9).floor())).round();
    clean(step * if unit == 2. { 2.5 } else { 2. })
}

/// The ticks in view. Denser ones further up fade out by their spacing, so steps hand over without
/// a jump.
fn ticks(m: f64) -> Vec<Tick> {
    let edge = |y: f32| m * (f64::from(LEVEL - y) / PER_LN).exp();
    let (top, bottom) = (edge(0.), edge(H).max(1.));
    // The finest step still 8 units apart where ticks sit widest.
    let base = nice_at_least(bottom * 8. / PER_LN);
    let first = (bottom / base - 1e-9).ceil() as u64;
    (first..)
        .map(|k| k as f64 * base)
        .take_while(|value| *value <= top)
        .filter_map(|value| {
            let value = clean(value);
            // A tick weighs as much as the coarsest step it lands on.
            let mut weight = base;
            let mut step = base;
            while step <= value {
                let times = value / step;
                if (times - times.round()).abs() < 1e-6 {
                    weight = step;
                }
                step = next_step(step);
            }
            let gap = (PER_LN * (weight / value).ln_1p()) as f32;
            let tick = ((gap - 8.) / 10.).clamp(0., 1.);
            (tick > 0.).then(|| Tick {
                value,
                y: level(value, m),
                tick,
                label: ((gap - 56.) / 16.).clamp(0., 1.),
            })
        })
        .collect()
}

/// The altimeter, scrolling down on a log scale as the balloon climbs. It fades out at its ends like
/// a drum turning away.
fn tape(m: f64) -> AnyElement {
    let drum = sheet(W, 1., move |pen, window, cx| {
        let theme = *cx.theme();
        let paper = rect([TAPE_X, 0.], W - TAPE_X, H, 0.);
        pen.fill(&paper, alpha(theme.foreground, 0.03), window);
        let edge = line([TAPE_X, 0.], [TAPE_X, H]);
        pen.stroke(&edge, Stroke::new(1.), theme.border, window);
        for tick in ticks(m) {
            let pen = pen.at(TAPE_X, tick.y);
            let mark = line([0., 0.], [5. + 7. * tick.label, 0.]);
            let color = alpha(theme.foreground, 0.3 * tick.tick);
            pen.stroke(&mark, Stroke::new(1.), color, window);
            if tick.label > 0. {
                let label = Label {
                    at: [W - TAPE_X - 2., 0.],
                    ..beside(
                        format_short(tick.value),
                        alpha(theme.muted_foreground, tick.label),
                    )
                };
                pen.write(label, window);
            }
        }
    });
    let fade = |from: f32| {
        let clear = |opacity| gpui::white().opacity(opacity);
        div().w_full().h(relative(0.18)).bg(linear_gradient(
            180.,
            linear_color_stop(clear(from), 0.),
            linear_color_stop(clear(1. - from), 1.),
        ))
    };
    let mask = div()
        .size_full()
        .flex()
        .flex_col()
        .child(fade(0.))
        .child(div().w_full().flex_1().bg(gpui::white()))
        .child(fade(1.));
    let drum = effect(div().relative().size_full().child(drum)).mask(mask);
    div().cover().child(drum).into_any_element()
}

/// The balloon, which holds while the world scrolls. At the crash the envelope pops and the basket
/// drops.
fn balloon(game: &Game, lift: f32, by: f32, window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
    let theme = *cx.theme();
    let Game { t, reduce, .. } = *game;
    let round = game.round as usize;
    let tone = if game.lost {
        palette::ROSE_500.into()
    } else if game.cashed.is_some() {
        theme.muted_foreground
    } else {
        theme.primary
    };
    let tone = animated("tone", tone, Transition::CSS, window, cx);
    // Sway eases in with the lift and freezes at the crash with the clock.
    let sway = if reduce { 0. } else { lift };
    let tilt = (t * 1.6).sin() as f32 * 2. * sway;
    let drift = (t * 1.1 + 0.6).sin() as f32 * 2. * sway;
    let mut sheets = Vec::new();

    // Falls clear of the stage, or stays put if it never left the ground.
    let (mut fallen, mut turned, mut size, mut whole) = (0., 0., 1., 1.);
    if game.crashed && !reduce {
        let seconds = elapsed(("crash", round), (), Some(DROP_SECONDS), window, cx);
        let burst = Burst {
            seconds,
            from: 12.,
            radius: 48.,
            path: "M-3,-2Q0,-4 3,-2L2,2Q0,1 -2,2Z",
            center: [0., -0.5],
            shreds: shards(),
            color: tone,
        };
        sheets.push(sheet(W, 1., move |pen, window, _| {
            burst.paint(pen.at(BX, by), window);
        }));
        let t = Ease::IN.at((seconds / DROP_SECONDS).min(1.));
        fallen = (H + 10. - (by + 42.)) * lift * t;
        turned = 14. * t;
        let popped = Ease::OUT.at((seconds / 0.12).min(1.));
        size = 1. + 0.15 * popped;
        whole = 1. - popped;
    }
    // A new balloon fades in where the last one popped.
    let from = if game.round > 0 { 0. } else { 1. };
    let to = if game.crashed && reduce { 0. } else { 1. };
    let change = Transition::tween(0.2, Ease::OUT);
    let present = animated_from(("balloon", round), from, to, change, window, cx);
    if present <= 0. {
        return sheets;
    }
    let placed = move |pen: Pen| pen.at(BX + drift, by).turned(tilt);
    sheets.push(sheet(W, present, move |pen, window, _| {
        let pen = placed(pen).at(0., fallen).around([0., 41.], turned, 1.);
        let ropes = SvgPath::parse("M-6,31L-5,42M6,31L5,42");
        pen.stroke(&ropes, Stroke::new(0.75), alpha(tone, 0.6), window);
        let basket = rect([-6., 42.], 12., 9., 1.5);
        pen.fill(&basket, alpha(theme.foreground, 0.6), window);
        let rim = line([-6.5, 42.5], [6.5, 42.5]);
        pen.stroke(&rim, Stroke::new(1.5), alpha(theme.foreground, 0.7), window);
    }));
    if whole > 0. {
        sheets.push(sheet(W, present * whole, move |pen, window, _| {
            let pen = placed(pen).around([0., 2.5], 0., size);
            envelope(pen, tone, alpha(theme.card, 0.25), window);
        }));
    }
    sheets
}

/// A teardrop with a lighter gore in the middle and a throat, around the origin.
fn envelope(pen: Pen, color: Hsla, gore: Hsla, window: &mut Window) {
    let skin = "M0,-26C16,-26 26,-14 26,-2C26,12 12,20 7,28L-7,28C-12,20 -26,12 -26,-2C-26,-14 -16,-26 0,-26Z";
    pen.fill(&SvgPath::parse(skin), color, window);
    let middle = "M0,-26C10,-12 10,14 4,28L-4,28C-10,14 -10,-12 0,-26Z";
    pen.fill(&SvgPath::parse(middle), gore, window);
    pen.fill(&rect([-6., 28.], 12., 3., 1.), alpha(color, 0.7), window);
}

/// Fabric torn from the envelope, thrown round it and pulled down a little.
fn shards() -> Vec<Shred> {
    (0..8u8)
        .map(|i| {
            let odd = i % 2 == 1;
            let i = f32::from(i);
            let (sin, cos) = (i * 45. + if odd { 12. } else { 0. })
                .to_radians()
                .sin_cos();
            let reach = 30. + i % 3. * 9.;
            Shred {
                from: [cos * 12., sin * 12.],
                to: [cos * reach, sin * reach + 14.],
                spin: if odd { 1. } else { -1. } * (120. + i * 25.),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tape_shows_round_numbers_at_any_height() {
        for m in [1., 2.37, 48., 12_345.6, 1e9] {
            let ticks = ticks(m);
            assert!((4..80).contains(&ticks.len()), "{m}: {}", ticks.len());
            assert!(ticks.iter().any(|tick| tick.label > 0.), "{m}");
            assert!(ticks.iter().all(|tick| (-1. ..=H + 1.).contains(&tick.y)));
        }
        assert_eq!(ticks(1.)[0].value, 1.);
    }

    #[test]
    fn steps_climb_the_ladder() {
        let mut step = 0.1;
        let ladder = [(); 5].map(|()| {
            step = next_step(step);
            step
        });
        assert_eq!(ladder, [0.2, 0.5, 1., 2., 5.]);
    }
}

//! The frame every design sits in: the recent rounds, the stage with the readout on it, the ticket
//! at the end of a round, and the controls.

use super::{
    Options,
    game::{Game, State, growth},
};
use crate::{
    Transform,
    button::Button,
    format::to_fixed,
    motion::{elapsed, keyframes, presence_list},
    number::NumberTicker,
    palette,
    prelude::*,
    select::{Select, SelectItem},
    shadow::ring,
    shared::casino::{
        self, EXIT, Eyebrow, Heat, History, RoundState, SHAKE_SECONDS, fill, format_multiplier,
        format_odds, format_short, primary_text, swap,
        ticket::{self, Backdrop, Ticket},
    },
    text::tracking,
};
use gpui::{Entity, FocusHandle, FontFeatures, KeyDownEvent, Role};
use std::{rc::Rc, time::Duration};

/// What a design draws.
pub(super) trait Design: 'static {
    /// The scenery, which has to keep the corner at the top left clear.
    fn stage(game: &Game, window: &mut Window, cx: &mut App) -> AnyElement;

    /// Its replay of the round on the ticket. `serial` tells the tickets apart.
    fn miniature(outcome: &Outcome, serial: usize, window: &mut Window, cx: &mut App)
    -> AnyElement;
}

/// A round that is over.
#[derive(Clone)]
pub(super) struct Outcome {
    pub crash: f64,
    /// Seconds the flight took.
    t: f64,
    pub cashed: Option<f64>,
    pub cashed_t: Option<f64>,
    auto: Option<f64>,
    fair: bool,
}

impl Outcome {
    /// The target, if the round crashed short of it.
    pub(super) fn missed_target(&self) -> Option<f64> {
        self.auto.filter(|_| self.cashed.is_none())
    }
}

/// Seconds after a crash until its ticket rises, when most of the crash has played.
const TICKET_DELAY: f32 = 0.7;

/// The ticket and what can be focused.
struct Shell {
    /// The round whose ticket was shown, and whether it still is.
    told: u64,
    open: bool,
    section: FocusHandle,
    main: FocusHandle,
    backdrop: FocusHandle,
}

pub(super) fn render<D: Design>(
    mut options: Options,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<D> {
    let theme = *cx.theme();
    let id = options.id.clone();
    let mut root = div()
        .id(id.clone())
        .relative()
        .w_full()
        .max_w(px(448.))
        .role(Role::Region)
        .aria_label(options.labels.region.clone());
    root.style().refine(&std::mem::take(&mut options.style));
    window.with_id(id, |window| {
        let options = Rc::new(options);
        let state = window.use_keyed_state("game", cx, |_, _| {
            State::new(options.default_auto, options.default_sound)
        });
        let shell = window.use_keyed_state("shell", cx, |_, cx| Shell {
            told: 0,
            open: false,
            section: cx.focus_handle(),
            main: cx.focus_handle(),
            backdrop: cx.focus_handle(),
        });
        let game = Game::new(&state, &options, window, cx);
        let open = follow_ticket(&shell, &game, window, cx);
        let (section, main) = {
            let shell = shell.read(cx);
            (shell.section.clone(), shell.main.clone())
        };

        let toggle = {
            let game = game.clone();
            let label = game.labels.sound.clone();
            casino::sound_toggle(game.sound, label, window, cx, move |window, cx| {
                game.toggle_sound(window, cx);
            })
        };
        let header = div()
            .flex()
            .h_8()
            .items_center()
            .gap_2()
            .pl_1()
            .child(
                lucide::ROTATE_CCW_CLOCK
                    .size_3p5()
                    .text_color(theme.muted_foreground)
                    .flex_none(),
            )
            .child(History::new(
                game.history.clone(),
                game.labels.recent_crashes.clone(),
                game.labels.recent_empty.clone(),
            ))
            .child(toggle);

        let measured = bounds_tracker("stage", window, cx);
        let width = measured
            .get(cx)
            .map_or(422., |bounds| bounds.size.width.into());
        let scenery = window.with_id("scenery", |window| D::stage(&game, window, cx));
        let radius = px(12.);
        let stage = div()
            .relative()
            .w_full()
            .aspect_ratio(10. / 7.)
            .rounded(radius)
            .bg(alpha(theme.muted, 0.4))
            .child(measured.probe())
            .child(
                div().cover().child(
                    effect(div().size_full().child(scenery))
                        .rounded(radius)
                        .clip(),
                ),
            )
            .child(
                div()
                    .absolute()
                    .top_4()
                    .left_4()
                    .child(readout(&game, width, window, cx)),
            )
            .children(result::<D>(&shell, &game, open, width, window, cx));

        let controls = div()
            .flex()
            .items_center()
            .gap_2()
            .child(auto_menu(&game))
            .child(main_button(&game, &main, cx));
        root.track_focus(&section)
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" && open {
                    cx.stop_propagation();
                    close(&shell, window, cx);
                }
            })
            .child(crate::aria::announcement(
                "announcement",
                game.announcement.clone(),
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded_3xl()
                    .border_1()
                    .border_color(theme.border)
                    .p_3()
                    .child(header)
                    .child(stage)
                    .child(controls),
            )
    })
}

/// Opens the ticket once the crash has played, and says whether it is open.
fn follow_ticket(shell: &Entity<Shell>, game: &Game, window: &mut Window, cx: &mut App) -> bool {
    if !game.crashed {
        return false;
    }
    if shell.read(cx).told != game.round {
        let delay = if game.reduce { 0.15 } else { TICKET_DELAY };
        let waited = elapsed("ticket", game.round, Some(delay), window, cx);
        if waited < delay - 1e-4 {
            return false;
        }
        shell.update(cx, |shell, _| {
            shell.told = game.round;
            shell.open = true;
        });
    }
    shell.read(cx).open
}

fn close(shell: &Entity<Shell>, window: &mut Window, cx: &mut App) {
    let main = shell.update(cx, |shell, cx| {
        shell.open = false;
        cx.notify();
        shell.main.clone()
    });
    window.focus(&main, cx);
}

/// The state, the multiplier and a line of context, at the top left of the stage.
fn readout(game: &Game, width: f32, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let state = match (game.crashed, game.lost) {
        (true, true) => RoundState::Lost,
        (true, false) => RoundState::Won,
        _ if game.running && game.cashed.is_none() => RoundState::Live,
        _ => RoundState::Idle,
    };
    // Smaller on narrow stages, so that the readout leaves the design room.
    let multiplier = multiplier(game, width >= 320., window, cx);
    div()
        .child(div().flex().child(Eyebrow::new(game.eyebrow(), state)))
        .child(div().flex().mt_1().child(multiplier))
        .child(div().mt_2().child(status(game, window, cx)))
}

/// The multiplier warms as it climbs, and becomes the result at the crash: red and shaking on a
/// loss, the player's own cash out on a win.
fn multiplier(
    game: &Game,
    large: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let round = game.round as usize;
    let last = game.cashed.filter(|_| game.crashed);
    let color = if game.lost {
        if theme.dark {
            palette::ROSE_400.into()
        } else {
            palette::ROSE_600.into()
        }
    } else if last.is_some() {
        theme.primary
    } else {
        Heat::of(game.multiplier).text(cx)
    };
    let color = animated(("heat", round), color, Transition::CSS, window, cx);
    let x = if game.lost && !game.reduce {
        let seconds = elapsed(("shake", round), (), Some(SHAKE_SECONDS), window, cx);
        let steps = [0., -6., 6., -3., 3., 0.];
        keyframes(&steps, &[], Ease::OUT, seconds / SHAKE_SECONDS)
    } else {
        0.
    };
    // Swells at each milestone, and blurs in once more as the cash out.
    let (opacity, scale, blur) = if last.is_some() {
        let p = animated_from(("last", round), 0., 1., swap(), window, cx);
        let still = game.reduce;
        let (scale, blur) = if still {
            (1., 0.)
        } else {
            (0.96 + 0.04 * p, 4. * (1. - p))
        };
        (p, scale, blur)
    } else if game.pulse > 0 && !game.reduce {
        let id = ElementId::from(SharedString::from(format!("pulse-{round}-{}", game.pulse)));
        let pulse = Transition::spring_for(0.35, 0.3);
        (1., animated_from(id, 1.08, 1., pulse, window, cx), 0.)
    } else {
        (1., 1., 0.)
    };
    let label = format_multiplier(last.unwrap_or(game.multiplier));
    let label = text(label)
        .tabular()
        .tracking(tracking::TIGHT)
        .nowrap()
        .id("multiplier");
    let number = div()
        .flex_none()
        .semibold()
        .text_color(color)
        .map(|this| {
            if large {
                this.type_4xl()
            } else {
                this.type_3xl()
            }
        })
        .child(label);
    effect(number)
        .origin(0., 0.5)
        .opacity(opacity.clamp(0., 1.))
        .blur(blur.max(0.))
        .transform(Transform::new().translate(x, 0.).scale(scale))
}

/// What the line under the multiplier shows.
#[derive(Clone, PartialEq)]
enum Status {
    /// A badge from the cash out until the crash.
    Cashed(SharedString),
    Text(SharedString),
}

fn status(game: &Game, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let current = match game.cashed {
        Some(cashed) if !game.crashed => {
            let value = format_multiplier(cashed);
            Status::Cashed(fill(&game.labels.cashed_badge, &[("multiplier", &value)]))
        }
        _ => Status::Text(game.status()),
    };
    let shown = presence_list("status", &[current], swap(), EXIT, window, cx);
    let lines = shown.into_iter().map(|present| {
        let open = present.presence.open;
        let p = if present.initial && open {
            1.
        } else {
            present.presence.progress.clamp(0., 1.)
        };
        let still = game.reduce || !open;
        let blur = if still { 0. } else { 4. * (1. - p) };
        // One on its way out has been read.
        let named = |label| {
            let label = text(label).tabular().nowrap();
            if open { label.id("status") } else { label }
        };
        let (line, transform) = match present.key {
            Status::Cashed(label) => {
                let badge = div()
                    .flex()
                    .flex_none()
                    .h_6()
                    .items_center()
                    .gap_1()
                    .rounded_full()
                    .bg(theme.primary)
                    .pl_2()
                    .pr_2p5()
                    .type_xs()
                    .medium()
                    .text_color(theme.primary_foreground)
                    .child(lucide::CHECK.size_3p5().stroke_width(2.5))
                    .child(named(label));
                let scale = if still { 1. } else { 0.96 + 0.04 * p };
                (badge, Transform::new().scale(scale))
            }
            Status::Text(label) => {
                let line = div()
                    .flex_none()
                    .type_xs()
                    .text_color(theme.muted_foreground)
                    .child(named(label));
                let y = if still { 0. } else { 4. * (1. - p) };
                (line, Transform::new().translate(0., y))
            }
        };
        div()
            .absolute()
            .top_0()
            .left_0()
            .h_6()
            .flex()
            .items_center()
            .child(effect(line).opacity(p).blur(blur).transform(transform))
    });
    div().relative().h_6().children(lines.collect::<Vec<_>>())
}

/// The target to cash out at by itself.
fn auto_menu(game: &Game) -> impl IntoElement + use<> {
    let (labels, handler) = (game.labels.clone(), game.clone());
    let items = game
        .auto_options()
        .into_iter()
        .map(|step| SelectItem::new(step.to_string()).label(format_short(step)));
    let value = match game.auto {
        None => SharedString::from("off"),
        Some(auto) => auto.to_string().into(),
    };
    let menu = Select::new("auto")
        .value(Some(value))
        .aria_label(labels.auto.clone())
        .disabled(game.running || game.starting)
        .trigger_style(|trigger| {
            let digits = FontFeatures(std::sync::Arc::new(vec![("tnum".into(), 1)]));
            trigger.h_10().font_features(digits)
        })
        .item(SelectItem::new("off").label(labels.auto_off.clone()))
        .items(items)
        .on_change(move |value, window, cx| {
            // Anything but a number is "off".
            handler.set_auto(value.parse().ok(), window, cx);
        })
        .trigger_content(move |value, _, cx| {
            let muted = cx.theme().muted_foreground;
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap_1p5()
                .child(
                    // On the value's baseline, which is half a pixel under the middle.
                    div()
                        .flex_none()
                        .relative()
                        .top(px(0.75))
                        .type_xs()
                        .text_color(muted)
                        .child(text(labels.auto.clone())),
                )
                .child(div().flex_1().min_w_0().child(value))
        });
    div().w_32().flex_none().child(menu)
}

/// Starts, cashes out or skips. In flight it fills up with the way to the target.
fn main_button(game: &Game, focus: &FocusHandle, cx: &mut App) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let label = game.action(cx);
    // On the scale that the multiplier grows on, so it fills at a steady pace.
    let filled = game.target.filter(|_| game.running).map(|target| {
        let part = (growth(game.t).ln() / target.ln()).min(1.) as f32;
        let bar = div()
            .absolute()
            .bottom_0()
            .left_0()
            .h(px(3.))
            .w(gpui::relative(part))
            .bg(alpha(theme.primary_foreground, 0.45));
        div().cover().child(
            effect(div().relative().size_full().child(bar))
                .rounded(px(20.))
                .clip(),
        )
    });
    Button::new("main")
        .track_focus(focus)
        .flex_1()
        .min_w_0()
        .press_scale(0.96)
        .busy(game.busy(cx))
        .aria_label(label.clone())
        .child(div().min_w_0().text_center().child(text(label).tabular()))
        .children(filled)
        .on_click({
            let game = game.clone();
            move |_, window, cx| game.act(window, cx)
        })
}

fn result<D: Design>(
    shell: &Entity<Shell>,
    game: &Game,
    open: bool,
    width: f32,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let outcome = open.then(|| {
        Rc::new(Outcome {
            crash: game.multiplier,
            t: game.t,
            cashed: game.cashed,
            cashed_t: game.cashed_t,
            auto: game.round_auto,
            fair: game.fair,
        })
    });
    let shown = ticket::shown(outcome, window, cx)?;
    let theme = *cx.theme();
    let labels = game.labels.clone();
    let outcome = shown.outcome.clone();
    let rose = if theme.dark {
        palette::ROSE_400
    } else {
        palette::ROSE_700
    };
    let last = match (outcome.cashed, outcome.fair) {
        // The built-in round reaches m with a chance of 1 in m; another promises nothing.
        (Some(cashed), true) => {
            let odds = fill(&labels.odds, &[("odds", &format_odds(cashed))]);
            (labels.odds_beaten.clone(), odds)
        }
        (Some(cashed), false) => (labels.left_at.clone(), format_multiplier(cashed).into()),
        (None, _) => {
            let auto = match outcome.auto {
                None => labels.auto_off.clone(),
                Some(auto) => format_short(auto).into(),
            };
            (labels.auto_target.clone(), auto)
        }
    };
    let seconds = to_fixed(outcome.t, 1);
    let miniature = D::miniature(&outcome, shown.serial, window, cx);
    let won = outcome.cashed.is_some();
    let ticket = Ticket {
        tint: if won {
            alpha(theme.primary, 0.1)
        } else {
            alpha(palette::ROSE_500, 0.1)
        },
        title: if won {
            labels.state_cashed_out.clone()
        } else {
            labels.state_crashed.clone()
        },
        title_color: if won { primary_text(cx) } else { rose.into() },
        readout: match outcome.cashed {
            Some(cashed) => NumberTicker::new(("payout", shown.serial), cashed)
                .decimals(2)
                .format(format_odds)
                .suffix("×")
                .start_on_view(false)
                .duration(Duration::from_millis(600))
                .stagger(Duration::from_millis(50))
                .into_any_element(),
            None => {
                let label = format_multiplier(outcome.crash);
                ticket::struck(label, ticket::STRIKE_3XL, theme.muted_foreground).into_any_element()
            }
        },
        rows: vec![
            (
                labels.crashed_at.clone(),
                format_multiplier(outcome.crash).into(),
            ),
            (
                labels.flight.clone(),
                fill(&labels.seconds, &[("seconds", &seconds)]),
            ),
            last,
        ],
        // A narrow ticket keeps its figures on one line each instead.
        miniature: (width - 32. >= 240.).then_some(miniature),
        // It is about 200px tall, and a short stage shrinks it rather than clipping it.
        scale: match width {
            ..272. => 0.72,
            ..336. => 0.85,
            _ => 1.,
        },
    };
    let focus = shell.read(cx).backdrop.clone();
    let backdrop = Backdrop {
        label: labels.hide_result.clone(),
        focus: &focus,
        radius: 12.,
        ring: ring(2., theme.primary).inset(),
    };
    let shell = shell.clone();
    let on_close = move |window: &mut Window, cx: &mut App| close(&shell, window, cx);
    let name = labels.result.clone();
    Some(shown.element(name, backdrop, ticket, window, cx, on_close))
}

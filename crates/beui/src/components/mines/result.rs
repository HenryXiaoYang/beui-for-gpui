//! The ticket that sums up a round.

use super::{
    Round,
    game::{Game, Phase},
};
use crate::{
    number::NumberTicker,
    palette,
    prelude::*,
    shadow::ring,
    shared::casino::{
        fill, format_multiplier, format_odds,
        ticket::{self, Backdrop, Ticket},
    },
    vector::{Placement, Stroke, SvgPath, drawing},
};
use std::{rc::Rc, time::Duration};

/// When the round is replayed on the small map, and how much later each pick is.
const REPLAY_START: f32 = 0.3;
const REPLAY_STEP: f32 = 0.05;

/// Covers the board while the result is open or on its way out.
pub(super) fn element(
    round: &Round,
    game: &Game,
    open: bool,
    with_map: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let shown = ticket::shown(open.then(|| Rc::new(game.clone())), window, cx)?;
    let theme = *cx.theme();
    let labels = round.labels.clone();
    let game = shown.outcome.clone();
    let cashed = game.phase == Phase::Cashed;
    let multiplier = game.multiplier();
    let gems = game.gems().to_string();
    let total = (game.tiles() - game.mine_count()).to_string();
    let last = if cashed {
        let odds = format_odds(multiplier);
        let value = fill(&labels.odds_beaten_value, &[("odds", &odds)]);
        (labels.odds_beaten.clone(), value)
    } else {
        let picks = game.picked.len().to_string();
        (labels.lost_on_pick.clone(), picks.into())
    };
    let rose = if theme.dark {
        palette::ROSE_400
    } else {
        palette::ROSE_600
    };
    let ticket = Ticket {
        tint: if cashed {
            alpha(theme.primary, 0.1)
        } else {
            alpha(palette::ROSE_500, 0.1)
        },
        title: if cashed {
            labels.cashed_out.clone()
        } else {
            labels.mine_hit.clone()
        },
        title_color: if cashed { theme.primary } else { rose.into() },
        readout: if cashed {
            NumberTicker::new(("payout", shown.serial), multiplier)
                .decimals(2)
                .format(format_odds)
                .suffix("×")
                .start_on_view(false)
                .duration(Duration::from_millis(600))
                .stagger(Duration::from_millis(50))
                .into_any_element()
        } else {
            ticket::struck(
                format_multiplier(multiplier),
                ticket::STRIKE_3XL,
                theme.muted_foreground,
            )
            .into_any_element()
        },
        rows: vec![
            (
                labels.gems.clone(),
                fill(&labels.gems_of, &[("gems", &gems), ("total", &total)]),
            ),
            (labels.mines.clone(), game.mine_count().to_string().into()),
            last,
        ],
        miniature: with_map.then(|| map(&game, shown.serial, window, cx).into_any_element()),
        scale: 1.,
    };
    let focus = round.state.read(cx).backdrop.clone();
    let backdrop = Backdrop {
        label: labels.hide_result.clone(),
        focus: &focus,
        radius: 24.,
        ring: ring(2., theme.ring),
    };
    let round = round.clone();
    let name = labels.round_result.clone();
    let on_close = move |window: &mut Window, cx: &mut App| round.close_result(window, cx);
    Some(shown.element(name, backdrop, ticket, window, cx, on_close))
}

/// The board in small, where the picks arrive in their order.
fn map(game: &Rc<Game>, serial: usize, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = *cx.theme();
    let size = game.size as f32;
    // Big boards leave the figures room.
    let gap = if game.size > 10 { 1. } else { 3. };
    let width = (size * 8. + (size - 1.) * gap).min(88.);
    let cell = ((width - (size - 1.) * gap) / size).max(0.);
    let reduce = motion::reduced_motion(cx);
    let game = game.clone();
    let picks: Vec<f32> = (0..game.picked.len())
        .map(|order| {
            let delay = REPLAY_START + order as f32 * REPLAY_STEP;
            let pop = Transition::spring_for(0.3, 0.3).delay(delay);
            let id = ElementId::from(SharedString::from(format!("cell-{serial}-{order}")));
            let from = if reduce { 1. } else { 0. };
            animated_from(id, from, 1., pop, window, cx)
        })
        .collect();
    drawing(move |bounds, window, _| {
        let at = Placement::at(bounds.origin, 1.);
        for tile in 0..game.tiles() {
            let [column, row] = [tile % game.size, tile / game.size].map(|n| n as f32);
            let [x, y] = [column, row].map(|n| n * (cell + gap) + cell / 2.);
            let square = |side: f32, radius| square(x, y, side, radius);
            match (game.order(tile), game.is_mine(tile)) {
                (Some(order), mine) => {
                    let p = picks.get(order).copied().unwrap_or(1.);
                    let scale = 0.4 + 0.6 * p;
                    let color: Hsla = if mine {
                        palette::ROSE_500.into()
                    } else {
                        theme.primary
                    };
                    square(cell * scale, 2. * scale).fill(
                        at,
                        alpha(color, p.clamp(0., 1.)),
                        window,
                    );
                }
                (None, true) => square(cell - 1., 1.5).stroke(
                    Stroke::new(1.),
                    at,
                    alpha(palette::ROSE_500, 0.6),
                    window,
                ),
                (None, false) => square(cell, 2.).fill(at, alpha(theme.foreground, 0.1), window),
            }
        }
    })
    .size(px(width))
}

/// A square around `x` and `y` with round corners.
fn square(x: f32, y: f32, side: f32, radius: f32) -> SvgPath {
    let half = side / 2.;
    let r = radius.min(half);
    let (left, top, right, bottom) = (x - half, y - half, x + half, y + half);
    SvgPath::builder()
        .move_to(left + r, top)
        .line_to(right - r, top)
        .arc_to(r, r, false, true, [right, top + r])
        .line_to(right, bottom - r)
        .arc_to(r, r, false, true, [right - r, bottom])
        .line_to(left + r, bottom)
        .arc_to(r, r, false, true, [left, bottom - r])
        .line_to(left, top + r)
        .arc_to(r, r, false, true, [left + r, top])
        .close()
        .build()
}

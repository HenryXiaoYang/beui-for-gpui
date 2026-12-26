//! The tiles.

use super::{
    MinesTile, Round, State,
    game::{Game, PULSE_SECONDS, PULSE_STEP, Phase, RIPPLE_STEP},
    mine_icon,
};
use crate::{
    Transform,
    interaction::focus_visible,
    motion::keyframes,
    palette,
    prelude::*,
    shadow::ring,
    shared::casino::{SHAKE_SECONDS, fill},
};
use gpui::{CursorStyle, FocusHandle, KeyDownEvent, Role, canvas};

const GAP: f32 = 8.;
/// The board fades back in along its diagonals as a round starts.
const WAVE_SECONDS: f32 = 0.2;
const WAVE_STEP: f32 = 0.025;
const SHOCK_SECONDS: f32 = 0.45;
const LEAVE_SECONDS: f32 = 0.12;

/// The icon on a tile as it is drawn.
#[derive(Clone, Copy, Debug)]
pub(super) struct Icon {
    tile: usize,
    kind: MinesTile,
    opacity: f32,
    scale: f32,
    blur: f32,
}

impl Icon {
    fn element(self, cx: &App) -> impl IntoElement + use<> {
        let theme = cx.theme();
        let icon = match self.kind {
            MinesTile::Gem => lucide::GEM
                .size_5()
                .text_color(theme.primary)
                .into_any_element(),
            MinesTile::Mine => {
                let rose = if theme.dark {
                    palette::ROSE_400
                } else {
                    palette::ROSE_500
                };
                mine_icon(20., rose.into()).into_any_element()
            }
        };
        effect(div().flex_none().child(icon))
            .opacity(self.opacity.clamp(0., 1.))
            .blur(self.blur.max(0.))
            .transform(Transform::new().scale(self.scale))
    }
}

/// What a frame of the board has to know besides the game.
struct Moment {
    now: f64,
    serial: usize,
    started: Option<f64>,
    ended: Option<f64>,
    reduce: bool,
}

pub(super) fn element(
    round: &Round,
    game: &Game,
    covered: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let state = round.state.read(cx);
    let moment = Moment {
        now: motion::now(cx),
        serial: state.serial,
        started: state.started,
        ended: state.ended,
        reduce: motion::reduced_motion(cx),
    };
    let gone = ((moment.now - state.left) as f32 / LEAVE_SECONDS).clamp(0., 1.);
    let leaving = if gone < 1. {
        window.request_animation_frame();
        state.leaving.clone()
    } else {
        Vec::new()
    };
    let (cursor, handles) = (state.cursor, state.tiles.clone());

    let mut icons = Vec::new();
    let mut shock = None;
    let mut tiles = Vec::with_capacity(game.tiles());
    window.with_id("board", |window| {
        for (tile, focus) in handles.iter().enumerate() {
            let icon = game
                .shown(tile)
                .map(|kind| icon(game, tile, kind, &moment, window, cx));
            icons.extend(icon);
            // It fades from how it was drawn last.
            let old = leaving.iter().find(|icon| icon.tile == tile).map(|icon| {
                let t = Ease::OUT.at(gone);
                let shrunk = if moment.reduce { icon.scale } else { 0.9 };
                Icon {
                    opacity: icon.opacity * (1. - t),
                    scale: icon.scale + (shrunk - icon.scale) * t,
                    ..*icon
                }
            });
            let focus = focus
                .clone()
                .tab_index(0)
                .tab_stop(tile == cursor && !covered);
            let shown = [icon, old];
            let element = Tile {
                round,
                game,
                tile,
                focus,
                covered,
                moment: &moment,
            };
            let (element, x) = element.element(shown, window, cx);
            tiles.push(element);
            if game.phase == Phase::Busted && game.picked.last() == Some(&tile) && !moment.reduce {
                shock = Some((tile, x));
            }
        }
    });
    round.state.update(cx, |state, _| state.icons = icons);

    let size = game.size;
    let shock = shock.zip(moment.ended).and_then(|((tile, x), ended)| {
        let t = (moment.now - ended) as f32 / SHOCK_SECONDS;
        (t < 1.).then(|| {
            window.request_animation_frame();
            shockwave(tile, size, x, Ease::OUT.at(t))
        })
    });
    div()
        .id("tiles")
        .relative()
        .grid()
        .grid_cols(size as u16)
        .gap_2()
        .min_w_0()
        .role(Role::Group)
        .aria_label(round.labels.tiles.clone())
        .children(tiles)
        .children(shock)
}

impl Game {
    /// What a tile shows.
    fn shown(&self, tile: usize) -> Option<MinesTile> {
        (self.is_over() || self.picked.contains(&tile)).then(|| {
            if self.is_mine(tile) {
                MinesTile::Mine
            } else {
                MinesTile::Gem
            }
        })
    }
}

/// Follows a revealed icon. A round's closing reveal ripples outward from the last pick, and a cash
/// out pulses through the picked gems.
fn icon(
    game: &Game,
    tile: usize,
    kind: MinesTile,
    moment: &Moment,
    window: &mut Window,
    cx: &mut App,
) -> Icon {
    let order = game.order(tile);
    let pulse = order
        .filter(|_| game.phase == Phase::Cashed && !moment.reduce)
        .map(|order| order as f32 * PULSE_STEP);
    let enter = match (pulse, order) {
        (Some(delay), _) => Transition::tween(PULSE_SECONDS, Ease::OUT).delay(delay),
        (None, Some(_)) => Transition::spring_for(0.3, 0.),
        (None, None) => Transition::spring_for(0.3, 0.).delay(game.ring(tile) as f32 * RIPPLE_STEP),
    };
    let opacity = if order.is_some() { 1. } else { 0.4 };
    let (small, soft) = if moment.reduce { (1., 0.) } else { (0.25, 4.) };
    // A new board has new icons.
    let key = moment.serial * game.tiles() + tile;
    let opacity = animated_from(("opacity", key), 0., opacity, enter, window, cx);
    let scale = animated_from(("scale", key), small, 1., enter, window, cx);
    let blur = animated_from(("blur", key), soft, 0., enter, window, cx);
    let scale = match (pulse, moment.ended) {
        (Some(delay), Some(ended)) => {
            let t = ((moment.now - ended) as f32 - delay) / PULSE_SECONDS;
            if t < 1. {
                window.request_animation_frame();
            }
            keyframes(&[1., 1.2, 1.], &[], Ease::OUT, t.clamp(0., 1.))
        }
        _ => scale,
    };
    Icon {
        tile,
        kind,
        opacity,
        scale,
        blur,
    }
}

struct Tile<'a> {
    round: &'a Round,
    game: &'a Game,
    tile: usize,
    focus: FocusHandle,
    /// Whether the result is over the board.
    covered: bool,
    moment: &'a Moment,
}

impl Tile<'_> {
    /// The tile, and how far it is shaken to the right.
    fn element(
        self,
        icons: [Option<Icon>; 2],
        window: &mut Window,
        cx: &mut App,
    ) -> (AnyElement, f32) {
        let theme = *cx.theme();
        let clear = gpui::transparent_black();
        let Self {
            game, tile, moment, ..
        } = self;
        let content = game.shown(tile);
        let order = game.order(tile);
        let hit = order.is_some() && content == Some(MinesTile::Mine);
        let interactive = game.phase == Phase::Playing && order.is_none();
        let pointer = pointer(("pointer", tile), window, cx);
        let hovered = interactive && pointer.hovered;
        let pressed = interactive && pointer.pressed;

        let fill = match content {
            None if interactive => theme.card,
            None => alpha(theme.card, 0.6),
            Some(MinesTile::Mine) if hit => alpha(palette::ROSE_500, 0.2),
            Some(MinesTile::Gem) if order.is_some() => alpha(theme.primary, 0.15),
            Some(_) => alpha(theme.card, 0.4),
        };
        let edge = match (interactive, hovered) {
            (false, _) => clear,
            (true, false) => theme.border,
            (true, true) => theme.border_strong,
        };
        const CHANGE: Transition = Transition::css(0.15, Ease::OUT);
        let fill = animated(("fill", tile), fill, CHANGE, window, cx);
        let edge = animated(("edge", tile), edge, CHANGE, window, cx);
        let lift = if hovered { -2. } else { 0. };
        let lift = animated(("lift", tile), lift, CHANGE, window, cx);
        let press = if pressed { 0.96 } else { 1. };
        let press = animated(("press", tile), press, CHANGE, window, cx);

        let since = |start: Option<f64>| start.map(|start| (moment.now - start) as f32);
        // A mine shakes once, quickly.
        let shake = since(moment.ended).filter(|t| hit && !moment.reduce && *t < SHAKE_SECONDS);
        let x = shake.map_or(0., |t| {
            window.request_animation_frame();
            let steps = [0., -5., 5., -3., 3., 0.];
            keyframes(&steps, &[], Ease::OUT, t / SHAKE_SECONDS)
        });
        let wave = (tile / game.size + tile % game.size) as f32 * WAVE_STEP;
        let start = since(moment.started)
            .filter(|t| !moment.reduce && *t > 0. && *t < wave + WAVE_SECONDS)
            .map(|t| Ease::OUT.at((t - wave) / WAVE_SECONDS));
        if !moment.reduce && since(moment.started).is_some_and(|t| t < wave + WAVE_SECONDS) {
            window.request_animation_frame();
        }
        // A found gem's tile springs back from a slight squash.
        let pop = if order.is_some() && !hit && !moment.reduce {
            let key = moment.serial * game.tiles() + tile;
            let spring = Transition::spring_for(0.35, 0.4);
            animated_from(("pop", key), 0.92, 1., spring, window, cx)
        } else {
            start.map_or(1., |t| 0.94 + 0.06 * t)
        };
        let opacity = start.map_or(1., |t| 0.5 + 0.5 * t);

        let number = order.filter(|_| !hit).map(|order| {
            let key = moment.serial * game.tiles() + tile;
            let enter = Transition::tween(0.15, Ease::OUT).delay(0.1);
            let shown = animated_from(("number", key), 0., 1., enter, window, cx);
            div()
                .absolute()
                .top_1p5()
                .left_2()
                .type_ratio(11.)
                .medium()
                .text_color(alpha(theme.primary, 0.7 * shown))
                .child(text((order + 1).to_string()).tabular())
        });
        let ringed = focus_visible(("ring", tile), &self.focus, window, cx);

        let mut element = div()
            .id(("tile", tile))
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .aspect_square()
            .rounded(px(12.))
            .border_1()
            .border_color(edge)
            .bg(fill)
            .role(Role::Button)
            .aria_label(self.label(content))
            .aria_disabled(!interactive)
            .when(ringed, |this| {
                this.child(box_shadow(px(12.), [ring(2., theme.ring)]).border(1.))
            })
            .children(number)
            .children(
                (icons.into_iter().flatten())
                    .map(|icon| {
                        div()
                            .cover()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icon.element(cx))
                    })
                    .collect::<Vec<_>>(),
            );
        element = pointer.track(element).cursor(if interactive {
            CursorStyle::PointingHand
        } else {
            CursorStyle::Arrow
        });
        if !self.covered {
            let (round, size) = (self.round.clone(), game.size);
            let picked = round.clone();
            element = element
                .track_focus(&self.focus)
                .on_mouse_down(gpui::MouseButton::Left, {
                    let state = round.state.clone();
                    move |_, _, cx| state.update(cx, |state, _| state.cursor = tile)
                })
                .on_click(move |_, window, cx| picked.pick(tile, window, cx))
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let Some(target) = step(&event.keystroke.key, tile, size) else {
                        return;
                    };
                    cx.stop_propagation();
                    let focus = round.state.update(cx, |state: &mut State, cx| {
                        state.cursor = target;
                        cx.notify();
                        state.tiles.get(target).cloned()
                    });
                    if let Some(focus) = focus {
                        window.focus(&focus, cx);
                    }
                });
        }
        let transform = Transform::new()
            .translate(0., lift)
            .scale(press)
            .translate(x, 0.)
            .scale(pop);
        let element = effect(element).transform(transform).opacity(opacity);
        (element.into_any_element(), x)
    }

    /// What it shows, and once revealed whether the player picked it.
    fn label(&self, content: Option<MinesTile>) -> SharedString {
        let labels = &self.round.labels;
        let state = match (content, self.game.order(self.tile)) {
            (None, _) => labels.tile_hidden.clone(),
            (Some(MinesTile::Gem), None) => labels.tile_gem_not_picked.clone(),
            (Some(MinesTile::Mine), None) => labels.tile_mine_not_picked.clone(),
            (Some(MinesTile::Mine), Some(_)) => labels.tile_mine_hit.clone(),
            (Some(MinesTile::Gem), Some(order)) => {
                let pick = (order + 1).to_string();
                fill(&labels.tile_gem_picked, &[("pick", &pick)])
            }
        };
        let row = (self.tile / self.game.size + 1).to_string();
        let column = (self.tile % self.game.size + 1).to_string();
        let values = [("row", &*row), ("column", &column), ("state", &state)];
        fill(&labels.tile, &values)
    }
}

/// The tile that a key moves to.
fn step(key: &str, tile: usize, size: usize) -> Option<usize> {
    let (row, column) = (tile / size, tile % size);
    Some(match key {
        "right" => row * size + (column + 1).min(size - 1),
        "left" => row * size + column.saturating_sub(1),
        "down" => (row + 1).min(size - 1) * size + column,
        "up" => row.saturating_sub(1) * size + column,
        "home" => row * size,
        "end" => row * size + size - 1,
        _ => return None,
    })
}

/// A ring that spreads from the mine over its neighbours, `t` of the way.
fn shockwave(tile: usize, size: usize, x: f32, t: f32) -> impl IntoElement {
    let paint = canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let side = (bounds.size.width - px(GAP * (size - 1) as f32)) / size as f32;
            let place = |nth: usize| (side + px(GAP)) * nth as f32 + side / 2.;
            let center = bounds.origin + point(place(tile % size) + px(x), place(tile / size));
            // Inside the tile's border.
            let scale = 1. + 0.7 * t;
            let half = (side / 2. - px(1.)) * scale;
            let ring =
                gpui::Bounds::new(center - point(half, half), gpui::size(half * 2., half * 2.));
            window.paint_quad(gpui::quad(
                ring,
                px(12. * scale),
                gpui::transparent_black(),
                px(2. * scale),
                alpha(palette::ROSE_500, 0.7 * (1. - t)),
                gpui::BorderStyle::Solid,
            ));
        },
    );
    div().cover().child(paint.size_full())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_stop_at_the_edges() {
        assert_eq!(step("right", 0, 5), Some(1));
        assert_eq!(step("right", 4, 5), Some(4));
        assert_eq!(step("up", 7, 5), Some(2));
        assert_eq!(step("up", 2, 5), Some(2));
        assert_eq!(step("down", 22, 5), Some(22));
        assert_eq!(step("home", 13, 5), Some(10));
        assert_eq!(step("end", 13, 5), Some(14));
        assert_eq!(step("a", 13, 5), None);
    }
}

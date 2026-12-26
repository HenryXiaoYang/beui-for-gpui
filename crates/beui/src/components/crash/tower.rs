//! A tower that a block stacks on at every 8% more.

use super::{
    game::{GROWTH, Game},
    scene::{MINI, Pen, REPLAY_DELAY, browser_frames, line, miniature, polyline, rect},
    shell::{Design, Outcome},
};
use crate::{
    Transform,
    motion::{elapsed, keyframes},
    palette,
    prelude::*,
    shared::casino::{EXIT, fill, format_short, primary_text, swap},
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::relative;

/// Block k lands at exactly `STEP` to the power of k: one every 0.64s.
const STEP: f64 = 1.08;
const BLOCK: f32 = 13.;
const PITCH: f32 = 16.;
/// The top of the slab, from the stage's bottom.
const BASE: f32 = 28.;
/// Where the tower stands, as a fraction of the stage's width. Its labels are on its right, so
/// nothing reaches back under the readout.
const COLUMN: f32 = 0.72;
/// Kept free over the top block.
const HEADROOM: f32 = 24.;
/// Sway grows with the height up to this many degrees.
const MAX_SWAY: f32 = 4.;
const SWAY_RATE: f32 = 2.2;
const ENTER: Transition = Transition::tween(0.15, Ease::OUT);
/// The broken top falls, the highest block first.
const FALL_SECONDS: f32 = 0.6;
const FALL_STEP: f32 = 0.025;

fn per_second() -> f64 {
    GROWTH / STEP.ln()
}

/// The block on top when the multiplier reaches `m`.
fn block_of(m: f64) -> u32 {
    (m.ln() / STEP.ln() + 1e-9).floor() as u32
}

/// The block on top `t` seconds into the flight.
fn block_at(t: f64) -> u32 {
    (t * per_second() + 1e-9).floor() as u32
}

/// Widths and offsets vary a little, so that it looks stacked by hand.
fn width(k: u32) -> f32 {
    60. + (k % 4 * 7 % 4 * 4) as f32
}

fn offset(k: u32) -> f32 {
    let by = 2. + (k % 3 * 5 % 3) as f32;
    if k % 2 == 1 { by } else { -by }
}

/// A jagged crack through a block of `width`.
fn crack(k: u32, width: f32) -> SvgPath {
    let x = 18. + (k % 60 * 29 % 60) as f32;
    let lean = if k % 2 == 1 { 6. } else { -6. };
    let points = if k.is_multiple_of(3) {
        vec![
            [x, 0.],
            [x + lean, 4.],
            [x - lean, 9.],
            [x + lean / 2., BLOCK],
        ]
    } else {
        vec![[x, 0.], [x + lean, 6.], [x - lean / 2., BLOCK]]
    };
    polyline(points.into_iter().map(|[x, y]| [x / 100. * width, y]))
}

/// How the tower stands at a moment.
#[derive(Clone, Copy)]
struct Stand {
    /// Blocks laid, with the part of the next one.
    blocks: f64,
    /// The camera keeps the top in view once the tower is `follow` blocks high.
    follow: f64,
    camera: f64,
    /// Degrees that it leans, and how far the top lags behind.
    angle: f32,
    bend: f32,
}

impl Stand {
    fn new(t: f64, height: f32, reduce: bool) -> Self {
        let blocks = t * per_second();
        let follow = ((height - BASE - HEADROOM - BLOCK) / PITCH).floor().max(4.);
        let swing = if reduce {
            0.
        } else {
            (blocks as f32 * 0.22).min(MAX_SWAY)
        };
        let phase = t as f32 * SWAY_RATE;
        Self {
            blocks,
            follow: follow.into(),
            camera: (blocks - f64::from(follow)).max(0.),
            angle: swing * (0.8 * phase.sin() + 0.2 * (phase * 1.7 + 1.).sin()),
            bend: swing * 1.5 * (phase - 0.9).sin(),
        }
    }

    fn top(self) -> u32 {
        (self.blocks + 1e-9).floor() as u32
    }

    /// How high the block for the multiplier `m` reaches over the baseline.
    fn rise(self, m: f64) -> f32 {
        (f64::from(block_of(m)) - self.camera) as f32 * PITCH + BLOCK
    }
}

/// A block as it is drawn, in pixels from the foot of the tower.
#[derive(Clone)]
struct Block {
    k: u32,
    at: [f32; 2],
    width: f32,
    turn: f32,
    opacity: f32,
    color: Hsla,
    /// How much its crack shows.
    load: f32,
    /// Where the player got out, and how far its pennant has opened.
    flag: Option<f32>,
    label: bool,
}

/// What stays on show for a moment after it has gone.
#[derive(Default)]
struct Kept {
    ghost: Option<Mark>,
    target: Option<Mark>,
}

/// A dashed line across the tower's column.
#[derive(Clone)]
struct Mark {
    /// Over the baseline. It stops at the top edge.
    rise: f32,
    label: String,
}

pub(super) struct Tower;

impl Design for Tower {
    fn stage(game: &Game, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = *cx.theme();
        let stage = bounds_tracker("tower", window, cx);
        // The smallest stage until it is measured, so that nothing pokes out of the top.
        let height = (stage.get(cx)).map_or(200., |bounds| bounds.size.height.into());
        let stand = Stand::new(game.t, height, game.reduce);
        let sunk = (stand.camera as f32) * PITCH;
        let ground = div()
            .absolute()
            .left_0()
            .right_0()
            .bottom(px(-sunk))
            .h(px(BASE))
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top_2()
                    .h(px(1.))
                    .bg(theme.border),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left(relative(COLUMN))
                    .ml(px(-56.))
                    .h_2()
                    .w(px(112.))
                    .rounded(px(3.))
                    .bg(alpha(theme.foreground, 0.2)),
            );
        let blocks = blocks(game, stand, window, cx);
        let marks = marks(game, stand, height, window, cx);
        div()
            .relative()
            .size_full()
            .overflow_hidden()
            .child(stage.probe())
            .child(ground)
            .children(marks)
            .child(tower(blocks, stand.angle, game.cashed.is_some(), theme))
            .into_any_element()
    }

    /// The tower rebuilt row by row, where a row stands for as many blocks as it takes. The top rows
    /// topple off at the crash.
    fn miniature(
        outcome: &Outcome,
        serial: usize,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        const ROWS: u32 = 10;
        const MIDDLE: f32 = 40.;
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let blocks = block_of(outcome.crash) + 1;
        let per = blocks.div_ceil(ROWS);
        let rows = blocks.div_ceil(per);
        let cash_row = (outcome.cashed_t).map(|t| (block_at(t) / per).min(rows - 1));
        let fallen = if rows > 1 { (rows - 1).min(3) } else { 0 };
        let base = MINI[1] - 4.;
        let row_y = move |row: u32| base - 4. * (row + 1) as f32;
        // Rows land over at most half a second however tall the tower got.
        let step = (0.5 / rows as f32).min(0.05);
        let after = |seconds: f32| if reduce { 0. } else { seconds };
        let built = after(REPLAY_DELAY + rows as f32 * step);
        let pennant = swap().delay(built);
        let pennant = animated_from(("pennant", serial), 0., 1., pennant, window, cx);
        let toppling = 0.75;
        let last = REPLAY_DELAY + rows as f32 * step + toppling;
        let seconds = elapsed(("rows", serial), (), Some(last), window, cx);
        let rows: Vec<_> = (0..rows)
            .map(|row| {
                let delay = REPLAY_DELAY + row as f32 * step;
                let pile = (row + fallen).checked_sub(rows);
                let color = match (cash_row == Some(row), pile, outcome.cashed) {
                    (true, ..) => theme.primary,
                    (_, None, _) => alpha(theme.foreground, 0.25),
                    (_, _, None) => palette::ROSE_500.into(),
                    _ => alpha(theme.muted_foreground, 0.6),
                };
                // Opacity, place and turn.
                let look = match pile {
                    Some(pile) if !reduce => {
                        let t = ((seconds - delay) / toppling).clamp(0., 1.);
                        let times = [0., 0.4, 0.5, 1.];
                        let heap = pile as f32;
                        let to = [
                            33. + heap * 2.,
                            base - 3. - heap * 3.5 - row_y(row),
                            if pile % 2 == 1 { -3. } else { 4. },
                        ];
                        let still = [0.; 3];
                        let frames = [[0., -4., 0.], still, still, to];
                        let [x, y, turn] = keyframes(&frames, &times, Ease::IN, t);
                        let opacity = browser_frames(&[0., 1., 1., 0.7], &times, Ease::IN, t);
                        [opacity, x, y, turn]
                    }
                    _ => {
                        let land = Transition::spring_for(0.3, 0.3).delay(after(delay));
                        let id = SharedString::from(format!("row-{serial}-{row}"));
                        let p = animated_from(ElementId::from(id), 0., 1., land, window, cx);
                        let y = if reduce { 0. } else { -4. * (1. - p) };
                        [p.clamp(0., 1.), 0., y, 0.]
                    }
                };
                (row, color, look)
            })
            .collect();
        let count = rows.len() as u32;
        let target = outcome.missed_target().map(|target| {
            // Above the top row even if it falls among that row's blocks, and never off the top.
            let y = row_y(block_of(target) / per).min(row_y(count - 1) - 3.);
            y.max(2.)
        });
        miniature(move |pen, window, _| {
            let slab = rect([MIDDLE - 16., base], 32., 2., 1.);
            pen.fill(&slab, alpha(theme.foreground, 0.3), window);
            if let Some(y) = target {
                let missed = line([6., y], [MINI[0] - 6., y]);
                let dashes = Stroke::new(1.).dash(2., 3., 0.);
                pen.stroke(&missed, dashes, alpha(theme.muted_foreground, 0.6), window);
            }
            for (row, color, [opacity, dx, dy, turn]) in rows {
                let w = width(row) / 72. * 28.;
                let [x, y] = [MIDDLE + offset(row) * 0.4 - w / 2., row_y(row)];
                let cashed = cash_row == Some(row);
                let size = if reduce { 1. } else { 0.25 + 0.75 * pennant };
                // The box that turns takes in the pennant.
                let left = if cashed { x - 4. - 3. * size } else { x };
                let pen = pen
                    .at(dx, dy)
                    .around([(left + x + w) / 2., y + 1.5], turn, 1.);
                pen.fill(&rect([x, y], w, 3., 1.), alpha(color, opacity), window);
                if cashed {
                    let flag = SvgPath::parse("M0,0l-6,-3v6z");
                    let color = alpha(theme.primary, opacity * pennant);
                    pen.at(x - 1., y + 1.5)
                        .around([-3., 0.], 0., size)
                        .fill(&flag, color, window);
                }
            }
        })
    }
}

/// The blocks in view: standing, landing, or falling after the crash.
fn blocks(game: &Game, stand: Stand, window: &mut Window, cx: &mut App) -> Vec<Block> {
    let theme = *cx.theme();
    let Game { reduce, .. } = *game;
    let top = stand.top();
    let lowest = (stand.camera.floor() as u32).saturating_sub(3);
    // Cracks need some height first, then spread up from the base.
    let strain = ((stand.blocks - 8.) / 12.).clamp(0., 1.) as f32;
    // By the time and not by the multiplier, which is floored and can fall just below its block.
    let cashed = game.cashed_t.map(block_at);
    // A mark's line sits on its block, so labels there would print over the mark's own.
    let marked: Vec<u32> = (game.ghost.iter().chain(&game.target))
        .map(|m| block_of(*m))
        .collect();
    // The crash breaks the top few blocks off, tipping the way the tower leans.
    let broken = top.saturating_sub(4 + (game.round % 3) as u32);
    let lean = if stand.angle < 0. { -1. } else { 1. };
    let fall = if game.crashed && !reduce {
        let last = FALL_SECONDS + (top - broken) as f32 * FALL_STEP;
        elapsed(("fall", game.round as usize), (), Some(last), window, cx)
    } else {
        0.
    };
    let appears = window.use_keyed_state("appears", cx, |_, _| (0u64, None::<u32>));
    // Blocks that a skip lays scroll off before they could land, so they are there at once.
    let fresh = appears.update(cx, |(round, seen), _| {
        if *round != game.round {
            (*round, *seen) = (game.round, None);
        }
        if game.skipping || game.round == 0 {
            *seen = Some(top);
        }
        *seen
    });
    (lowest..=top)
        .map(|k| {
            let rise = (f64::from(k) - stand.camera) as f32;
            let lift = rise / stand.follow as f32;
            let falling = game.crashed && k >= broken;
            let width = width(k);
            let mut block = Block {
                k,
                at: [
                    offset(k) + stand.bend * lift * lift - width / 2.,
                    -rise * PITCH - BLOCK,
                ],
                width,
                turn: 0.,
                opacity: 1.,
                color: theme.primary,
                load: ((top - k) as f32 - 4.).clamp(0., 10.) / 10. * strain,
                flag: None,
                label: k > 0
                    && k.is_multiple_of(5)
                    && !marked.iter().any(|m| k == *m || k == *m + 1),
            };
            let key = SharedString::from(format!("{}-{k}", game.round));
            let color = match (cashed == Some(k), falling) {
                (true, _) => theme.primary,
                (_, true) if game.lost => palette::ROSE_500.into(),
                (_, true) => alpha(theme.muted_foreground, 0.4),
                _ => alpha(theme.foreground, if k % 2 == 1 { 0.15 } else { 0.1 }),
            };
            window.with_id(ElementId::from(key), |window| {
                block.color = animated("color", color, Transition::CSS, window, cx);
                let landed = fresh.is_some_and(|seen| k <= seen);
                let from = if landed { 1. } else { 0. };
                if reduce {
                    let shown = if falling { 0.35 } else { 1. };
                    block.opacity = animated_from("shown", from, shown, ENTER, window, cx);
                } else {
                    // A block lands with a little give. One still in the air falls from there.
                    let give = Transition::spring_for(0.35, 0.25);
                    let caught = window.use_keyed_state("caught", cx, |_, _| None);
                    let land = match *caught.read(cx) {
                        Some(land) if falling => land,
                        _ => animated_from("land", from, 1., give, window, cx),
                    };
                    let above = 24. * (1. - land);
                    if falling {
                        let since = fall - (top - k) as f32 * FALL_STEP;
                        let t = (since / FALL_SECONDS).clamp(0., 1.);
                        let n = (k - broken) as f32;
                        let gone = Ease::IN.at(t);
                        caught.update(cx, |caught, _| *caught = Some(land));
                        block.at[0] += lean * (20. + n * 12.) * gone;
                        block.at[1] += (160. + n * 6. + above) * gone - above;
                        block.turn = lean * (50. + n * 18. + (k % 3) as f32 * 12.) * gone;
                        block.opacity =
                            browser_frames(&[1., 1., 0.], &[0., 0.7, 1.], Ease::CSS_OUT, t);
                    } else {
                        block.opacity = land.clamp(0., 1.);
                        block.at[1] -= above;
                    }
                }
                if cashed == Some(k) {
                    block.flag = Some(animated_from("flag", 0., 1., swap(), window, cx));
                }
            });
            block
        })
        .collect()
}

/// The tower on its foot, leaning by `angle` degrees.
fn tower(blocks: Vec<Block>, angle: f32, cashed: bool, theme: crate::Theme) -> impl IntoElement {
    let labels: Vec<_> = (blocks.iter())
        .filter(|block| block.label && block.opacity > 0.)
        .map(|block| {
            let gap = if cashed && block.flag.is_some() {
                24.
            } else {
                8.
            };
            let label = div()
                .absolute()
                .left(px(block.width + gap))
                .top(px((BLOCK - 11.) / 2.))
                .text_size(px(11.))
                .line_height(px(11.))
                .text_color(theme.muted_foreground)
                .child(
                    text(format_short(STEP.powi(block.k as i32)))
                        .tabular()
                        .nowrap(),
                );
            // The foot's own box is empty, so the browser turns the tower around the foot, and each
            // block around its middle.
            let [x, y] = block.at;
            let turn = Transform::new()
                .rotate(angle)
                .translate(x + block.width / 2., y + BLOCK / 2.)
                .rotate(block.turn)
                .translate(-block.width / 2., -BLOCK / 2.);
            div().absolute().top_0().left_0().child(
                effect(div().relative().size_0().child(label))
                    .transform(turn)
                    .opacity(block.opacity),
            )
        })
        .collect();
    let walls = drawing(move |bounds, window, _| {
        let foot = Placement::at(bounds.origin, 1.);
        let pen = Pen::from(foot).turned(angle);
        for block in &blocks {
            let [x, y] = block.at;
            let middle = [block.width / 2., BLOCK / 2.];
            let pen = pen.at(x, y).around(middle, block.turn, 1.);
            let color = alpha(block.color, block.opacity);
            pen.fill(&rect([0., 0.], block.width, BLOCK, 4.), color, window);
            if block.load > 0. {
                let mut stroke = Stroke::round(1.);
                stroke.cap = Stroke::new(1.).cap;
                let color = alpha(theme.foreground, 0.35 * block.load * block.opacity);
                pen.stroke(&crack(block.k, block.width), stroke, color, window);
            }
            if let Some(open) = block.flag {
                // A pennant off the block's right side, clear of the blocks above.
                let flag = SvgPath::parse("M0,-5L0,5L14,0Z");
                let color = alpha(theme.primary, open * block.opacity);
                pen.at(block.width + 2., BLOCK / 2.)
                    .sized(0.25 + 0.75 * open)
                    .fill(&flag, color, window);
            }
        }
    });
    div()
        .absolute()
        .left(relative(COLUMN))
        .bottom(px(BASE))
        .size_0()
        .child(walls.absolute().size_full())
        .children(labels)
}

/// Lines at the target and where the last round crashed. One above the view stays at the top edge,
/// so a far target can still be read.
fn marks(
    game: &Game,
    stand: Stand,
    height: f32,
    window: &mut Window,
    cx: &mut App,
) -> Vec<AnyElement> {
    let theme = *cx.theme();
    let ceiling = height - BASE - 10.;
    let mark = |m: f64, template: &SharedString| Mark {
        rise: stand.rise(m),
        label: fill(template, &[("multiplier", &format_short(m))]).to_string(),
    };
    let target = game.target.map(|m| mark(m, &game.labels.target_mark_tower));
    // Dropped when it would print over the target's label.
    let ghost = (game.ghost.map(|m| mark(m, &game.labels.last_mark))).filter(|ghost| {
        target
            .as_ref()
            .is_none_or(|target| (ghost.rise.min(ceiling) - target.rise.min(ceiling)).abs() >= 12.)
    });
    let kept = window.use_keyed_state("marks", cx, |_, _| Kept::default());
    let first = window.use_keyed_state("first", cx, |_, _| true);
    let first = first.update(cx, |first, _| std::mem::take(first));
    let ink = primary_text(cx);
    let mut shown = |id: &'static str, mark: Option<Mark>, line: Hsla, ink: Hsla| {
        let from = if first && mark.is_some() { 1. } else { 0. };
        let (to, change) = if mark.is_some() {
            (1., ENTER)
        } else {
            (0., EXIT)
        };
        let p = animated_from(id, from, to, change, window, cx);
        let mark = kept.update(cx, |kept, _| {
            let slot = if id == "ghost" {
                &mut kept.ghost
            } else {
                &mut kept.target
            };
            if mark.is_some() {
                *slot = mark;
            }
            slot.clone()
        });
        mark.filter(|_| p > 0.)
            .map(|mark| mark.element(ceiling, p, line, ink))
    };
    let muted = theme.muted_foreground;
    let ghost = shown("ghost", ghost, alpha(muted, 0.3), muted);
    let target = shown("target", target, alpha(theme.primary, 0.7), ink);
    ghost.into_iter().chain(target).collect()
}

impl Mark {
    fn element(self, ceiling: f32, opacity: f32, line: Hsla, ink: Hsla) -> AnyElement {
        let pinned = self.rise > ceiling;
        let label = format!("{}{}", if pinned { "↑ " } else { "" }, self.label);
        let y = -self.rise.min(ceiling);
        let dashes = drawing(move |bounds, window, _| {
            // Like CSS's `border-dashed` of 1px, whose gaps stretch so that a dash ends each side.
            let width = f32::from(bounds.size.width);
            let count = ((width + 2.) / 5.).round().max(2.);
            let gap = (width - count * 3.) / (count - 1.);
            let at = Placement::at(bounds.origin, 1.);
            super::scene::line([0., 0.5], [width, 0.5]).stroke(
                Stroke::new(1.).dash(3., gap, 0.),
                at,
                alpha(line, opacity),
                window,
            );
        });
        let label = div()
            .absolute()
            .right_0()
            .bottom(px(2.))
            .text_size(px(11.))
            .line_height(px(11.))
            .medium()
            .text_color(alpha(ink, opacity))
            .child(text(label).tabular().nowrap());
        div()
            .absolute()
            .right_3()
            .left(relative(COLUMN))
            .ml(px(-56.))
            .bottom(px(BASE - y))
            .h(px(1.))
            .child(dashes.size_full())
            .child(label)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_lands_at_every_8_percent() {
        assert_eq!(block_of(1.), 0);
        assert_eq!(block_of(1.0799), 0);
        assert_eq!(block_of(STEP.powi(9)), 9);
        for k in [0, 1, 7, 40] {
            assert_eq!(block_at(f64::from(k) / per_second()), k);
        }
    }

    #[test]
    fn the_camera_follows_the_top() {
        let low = Stand::new(1., 295., false);
        assert_eq!((low.camera, low.top()), (0., 1));
        let high = Stand::new(60., 295., false);
        assert!((high.blocks - high.camera - high.follow).abs() < 1e-9);
        assert!(high.angle.abs() <= MAX_SWAY);
        assert_eq!(Stand::new(60., 295., true).angle, 0.);
    }
}

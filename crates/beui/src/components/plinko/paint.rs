//! How the board is drawn.

use super::{
    PlinkoValue,
    game::{BALL, Board, FLASH_SECONDS, GAP, PEG, Peg, SLOT, Spot},
};
use crate::{
    motion::keyframes,
    prelude::*,
    text::paint_line,
    vector::{Placement, SvgPath, drawing},
};
use beui_enhance::without_font_smoothing;
use gpui::Bounds;
use std::{collections::HashMap, rc::Rc};

/// Pixels to a unit where there is room.
const SCALE: f32 = 1.4;

/// One frame of the board.
pub(super) struct Picture {
    pub board: Board,
    pub values: Rc<[PlinkoValue]>,
    pub balls: Vec<Spot>,
    /// Seconds since something hit each peg and slot.
    pub pegs: HashMap<Peg, f32>,
    pub slots: HashMap<usize, f32>,
    pub last_slot: Option<usize>,
}

impl Picture {
    pub(super) fn draw(self) -> impl IntoElement {
        let (width, height) = (self.board.width(), self.board.height());
        // An element with both a maximum width and an aspect ratio gets the height of its full width.
        div().w_full().max_w(px(width * SCALE)).child(
            div().w_full().aspect_ratio(width / height).child(
                drawing(move |bounds, window, cx| self.paint(bounds, window, cx)).size_full(),
            ),
        )
    }

    fn paint(self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let theme = *cx.theme();
        // Browsers put the corner of a picture on a device pixel.
        let zoom = window.scale_factor();
        let origin = bounds.origin.map(|at| (at * zoom).round() / zoom);
        let at = Placement::at(origin, bounds.size.width / px(self.board.width()));
        for peg in self.board.pegs() {
            let [x, y] = self.board.peg(peg);
            let t = self.pegs.get(&peg).copied().unwrap_or(FLASH_SECONDS) / FLASH_SECONDS;
            // The browser eases the opacity once from end to end, and `motion` each step of the scale.
            let times = [0., 0.3, 1.];
            let scale = keyframes(&[1., 1.8, 1.], &times, Ease::OUT, t);
            let opacity = keyframes(&[0.4, 1., 0.4], &times, Ease::LINEAR, Ease::OUT.at(t));
            circle(x, y, PEG * scale).fill(at, alpha(theme.foreground, opacity), window);
        }
        for (slot, value) in self.values.iter().enumerate() {
            let [middle, top] = self.board.peg((self.board.rows, slot as i32));
            let rect = rounded_rect(middle - GAP / 2. + 2., top, GAP - 4., SLOT - 4., 6.);
            let fill = if self.last_slot == Some(slot) {
                alpha(theme.primary, 0.2)
            } else {
                theme.muted
            };
            rect.fill(at, fill, window);
            // `motion` sets off in the frame after the landing.
            if let Some(seconds) = self.slots.get(&slot).filter(|seconds| **seconds > 0.) {
                let opacity = 0.9 * (1. - Ease::OUT.at(seconds / FLASH_SECONDS));
                rect.fill(at, alpha(theme.primary, opacity), window);
            }
            let label = value.to_string();
            // Long values shrink to fit their slot.
            let size = (GAP - 8.) / (label.encode_utf16().count() as f32 * 0.6);
            let middle = [middle, top + (SLOT - 4.) / 2.];
            write(label.into(), size.min(9.), middle, at, window, cx);
        }
        for ball in self.balls {
            let color = alpha(theme.primary, ball.opacity);
            circle(ball.at[0], ball.at[1], BALL * ball.scale).fill(at, color, window);
        }
    }
}

fn circle(x: f32, y: f32, radius: f32) -> SvgPath {
    SvgPath::builder()
        .move_to(x - radius, y)
        .arc_to(radius, radius, false, true, [x + radius, y])
        .arc_to(radius, radius, false, true, [x - radius, y])
        .close()
        .build()
}

fn rounded_rect(x: f32, y: f32, width: f32, height: f32, r: f32) -> SvgPath {
    let (right, bottom) = (x + width, y + height);
    SvgPath::builder()
        .move_to(x + r, y)
        .line_to(right - r, y)
        .arc_to(r, r, false, true, [right, y + r])
        .line_to(right, bottom - r)
        .arc_to(r, r, false, true, [right - r, bottom])
        .line_to(x + r, bottom)
        .arc_to(r, r, false, true, [x, bottom - r])
        .line_to(x, y + r)
        .arc_to(r, r, false, true, [x + r, y])
        .close()
        .build()
}

/// SVG text of `size`, with `middle` as its middle.
fn write(
    label: SharedString,
    size: f32,
    [x, y]: [f32; 2],
    at: Placement,
    window: &mut Window,
    cx: &App,
) {
    let mut style = window.text_style();
    style.color = cx.theme().foreground;
    style.font_weight = gpui::FontWeight::MEDIUM;
    style.font_size = px(size * at.scale).into();
    style.line_height = px(0.).into();
    let shaped = text(label.clone()).tabular().shape(&style, window);
    // Chromium rounds the font's height in device pixels here.
    let zoom = window.scale_factor();
    style.font_size = px(size * at.scale * zoom).into();
    let baseline = text(label).tabular().shape(&style, window).baseline / zoom;
    for line in shaped.wrap(None, None) {
        let origin = at.origin
            + point(
                px(x * at.scale - line.width / 2.),
                px(y * at.scale + baseline),
            );
        without_font_smoothing(|| paint_line(&shaped, &line, origin, &style, window));
    }
}

//! How the reel is drawn: a cover flow of cards under two fixed tabs.

use super::reel::{CARD_WIDTH, PITCH, Tile};
use crate::{
    Transform,
    motion::keyframes,
    palette,
    prelude::*,
    shadow::{Shadow, ring, shadow},
    shared::casino::{Heat, format_odds},
    text::paint_line,
    vector::{Placement, SvgPath, drawing},
};
use beui_enhance::without_font_smoothing;
use gpui::{linear_color_stop, linear_gradient, relative};

const CARD_HEIGHT: f32 = 108.;
/// By distance from the centre in cards: the middle card is larger and flat, and its neighbours
/// turn toward it and fade.
const CENTER_SCALE: f32 = 1.12;
const SCALE_STEP: f32 = 0.1;
const MIN_SCALE: f32 = 0.8;
const TURN_STEP: f32 = 30.;
const MAX_TURN: f32 = 50.;
const FADE_STEP: f32 = 0.16;
const MIN_FADE: f32 = 0.3;
const PERSPECTIVE: f32 = 900.;
const TAB_HEIGHT: f32 = 15.;
const TAB_CLEARANCE: f32 = 12.;
pub(super) const MIN_HEIGHT: f32 = CARD_HEIGHT * CENTER_SCALE + 2. * (TAB_HEIGHT + TAB_CLEARANCE);
/// The landed card swells once as it locks.
const LOCK_SECONDS: f32 = 0.4;
/// Cards this far from the centre are off a stage of the widest game.
const REACH: f32 = 7.;

pub(super) struct Stage {
    pub tiles: Vec<Tile>,
    /// How far the strip is from having its first card's left edge at the centre.
    pub x: f32,
    /// Cards that pay at least this carry a pip.
    pub goal: f64,
    /// The card that has landed, and for how many seconds.
    pub landed: Option<(usize, f32)>,
    pub tone: Hsla,
}

/// The color a value has on its card and in the history.
pub(super) fn tier(multiplier: f64) -> Heat {
    if multiplier >= 100. {
        Heat::Jackpot
    } else {
        Heat::of(multiplier)
    }
}

impl Stage {
    pub(super) fn element(self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let cards: Vec<_> = (self.tiles.iter().enumerate())
            .filter_map(|(index, tile)| {
                let distance = (self.x + index as f32 * PITCH + CARD_WIDTH / 2.) / PITCH;
                (distance.abs() < REACH).then(|| self.card(index, *tile, distance, window, cx))
            })
            .collect();
        let fade = |from: f32| {
            div().h_full().w(relative(0.15)).bg(linear_gradient(
                90.,
                linear_color_stop(gpui::white().opacity(from), 0.),
                linear_color_stop(gpui::white().opacity(1. - from), 1.),
            ))
        };
        // Cards fade out at the sides; the stage and its tabs don't.
        let mask = div()
            .size_full()
            .flex()
            .child(fade(0.))
            .child(div().h_full().flex_1().bg(gpui::white()))
            .child(fade(1.));
        let strip = effect(div().relative().size_full().children(cards)).mask(mask);
        let radius = px(12.);
        let inside = div()
            .relative()
            .size_full()
            .child(div().cover().child(strip))
            .child(tab(true, self.tone))
            .child(tab(false, self.tone));
        div()
            .relative()
            .flex_1()
            .min_h(px(MIN_HEIGHT))
            .rounded(radius)
            .bg(alpha(theme.muted, 0.4))
            .child(box_shadow(
                radius,
                [ring(1., alpha(theme.border, 0.5)).inset()],
            ))
            .child(div().cover().child(effect(inside).rounded(radius).clip()))
    }

    fn card(
        &self,
        index: usize,
        tile: Tile,
        distance: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let faces = match tier(tile.multiplier) {
            Heat::Cool => (palette::ZINC_700.into(), gpui::white()),
            Heat::Warm => (palette::EMERALD_600.into(), gpui::white()),
            Heat::Hot => (palette::AMBER_400.into(), palette::AMBER_950.into()),
            Heat::Jackpot => (palette::ROSE_600.into(), gpui::white()),
        };
        let (fill, ink): (Hsla, Hsla) = faces;
        let landed = self.landed.filter(|(landed, _)| *landed == index);
        let dim = if self.landed.is_some() && landed.is_none() {
            0.55
        } else {
            1.
        };
        let dim = animated(
            ("dim", tile.id),
            dim,
            Transition::css(0.2, Ease::OUT),
            window,
            cx,
        );
        let swell = landed
            .filter(|(_, seconds)| *seconds < LOCK_SECONDS && !motion::reduced_motion(cx))
            .map_or(1., |(_, seconds)| {
                window.request_animation_frame();
                keyframes(&[1., 1.08, 1.], &[], Ease::OUT, seconds / LOCK_SECONDS)
            });
        let scale = (CENTER_SCALE - SCALE_STEP * distance.abs()).max(MIN_SCALE);
        let turn = (distance * TURN_STEP).clamp(-MAX_TURN, MAX_TURN);
        let faded = (1. - FADE_STEP * distance.abs()).max(MIN_FADE);

        // A hairline, one lit top edge and a soft drop give a flat face depth.
        let white = |opacity| gpui::white().opacity(opacity);
        let light: [Shadow; 3] = [
            ring(1., white(0.12)).inset(),
            shadow(0., 1., 0., 0., white(0.3)).inset(),
            shadow(0., 12., 24., -10., gpui::black().opacity(0.6)),
        ];
        let pip = div()
            .absolute()
            .bottom_2p5()
            .left(px((CARD_WIDTH - 20.) / 2.))
            .h_1()
            .w_5()
            .rounded_full()
            .bg(alpha(ink, 0.6));
        let card = div()
            .relative()
            .w(px(CARD_WIDTH))
            .h(px(CARD_HEIGHT))
            .rounded_xl()
            .bg(fill)
            .child(box_shadow(px(12.), light))
            .child(figure(tile.multiplier, ink))
            .when(tile.multiplier >= self.goal, |this| this.child(pip));
        // All of them stand in the middle, where the viewer looks at, and are moved from there.
        let transform = Transform::new()
            .perspective(PERSPECTIVE)
            .translate(distance * PITCH, 0.)
            .scale(scale)
            .rotate_y(turn)
            .scale(swell);
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(relative(0.5))
            .flex()
            .items_center()
            .child(
                div()
                    .flex_none()
                    .ml(px(-CARD_WIDTH / 2.))
                    .child(effect(card).transform(transform).opacity(faded * dim)),
            )
    }
}

/// The multiplier in the middle of a card, with small decimals and sign on one baseline.
fn figure(multiplier: f64, ink: Hsla) -> impl IntoElement {
    drawing(move |bounds, window, _| {
        let label = format_odds(multiplier);
        let (whole, decimals) = match label.split_once('.') {
            Some((whole, decimals)) => (whole.to_owned(), format!(".{decimals}")),
            None => (label, String::new()),
        };
        // Four or more digits drop a size to stay inside the card.
        let size = if whole.len() >= 4 { 16. } else { 20. };
        let mut style = window.text_style();
        style.font_weight = gpui::FontWeight::SEMIBOLD;
        style.color = ink;
        let mut parts = Vec::with_capacity(3);
        let (mut width, mut baseline) = (0., 0.);
        for (part, scale, before, opacity) in [
            (whole, 1., 0., 1.),
            (decimals, 0.7, 0., 1.),
            ("×".to_owned(), 0.7, 2., 0.7),
        ] {
            if part.is_empty() {
                continue;
            }
            let mut style = style.clone();
            style.font_size = px(size * scale).into();
            style.line_height = px(size * scale).into();
            style.color = alpha(ink, opacity);
            let shaped = text(part)
                .tabular()
                .tracking_px(-0.025 * size)
                .shape(&style, window);
            if scale == 1. {
                baseline = shaped.baseline;
            }
            width += before;
            let lines = shaped.wrap(None, None);
            let advance: f32 = lines.iter().map(|line| line.width).sum();
            parts.push((shaped, lines, style, width));
            width += advance;
        }
        let origin = bounds.origin
            + point(
                (bounds.size.width - px(width)) / 2.,
                (bounds.size.height - px(size)) / 2. + px(baseline),
            );
        without_font_smoothing(|| {
            for (shaped, lines, style, x) in &parts {
                for line in lines {
                    paint_line(shaped, line, origin + point(px(*x), px(0.)), style, window);
                }
            }
        });
    })
    .cover()
}

/// A notch hanging from an edge of the stage, which points at the card in the middle.
fn tab(top: bool, tone: Hsla) -> impl IntoElement {
    const NOTCH: &str =
        "M0 0h36v2a2 2 0 0 1-2 2h-9.5l-5.2 9.4a1.5 1.5 0 0 1-2.6 0L11.5 4H2a2 2 0 0 1-2-2Z";
    let paint = drawing(move |bounds, window, _| {
        let mut at = Placement::fit(bounds, 36., TAB_HEIGHT);
        if !top {
            at = at.rotated(180.);
        }
        SvgPath::parse(NOTCH).fill(at, tone, window);
    });
    div()
        .absolute()
        .left(relative(0.5))
        .map(|this| if top { this.top_0() } else { this.bottom_0() })
        .child(paint.ml(px(-18.)).w_9().h(px(TAB_HEIGHT)))
}

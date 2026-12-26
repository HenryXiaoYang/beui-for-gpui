//! The small state label over a readout.

use super::{EXIT, primary_text, swap};
use crate::{Transform, motion::presence_list, palette, prelude::*};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum RoundState {
    #[default]
    Idle,
    /// Shows a dot.
    Live,
    /// Shows a check and tints the label.
    Won,
    /// Shows a cross and tints the label.
    Lost,
}

/// An uppercase label with a live dot while a round plays, and a check or cross once it ends.
#[derive(IntoElement)]
pub(crate) struct Eyebrow {
    label: SharedString,
    state: RoundState,
    centered: bool,
}

impl Eyebrow {
    pub(crate) fn new(label: SharedString, state: RoundState) -> Self {
        Self {
            label,
            state,
            centered: false,
        }
    }

    /// It stands in the middle of its parent, so an icon that leaves moves with the label's width.
    pub(crate) fn centered(mut self) -> Self {
        self.centered = true;
        self
    }
}

const ICON: f32 = 14.;
const GAP: f32 = 6.;

impl RenderOnce for Eyebrow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let rose = if theme.dark {
            palette::ROSE_400
        } else {
            palette::ROSE_700
        };
        let color = match self.state {
            RoundState::Lost => rose.into(),
            RoundState::Won => primary_text(cx),
            _ => theme.muted_foreground,
        };
        let label = text(self.label.to_uppercase()).tracking(0.08);
        let mut style = window.text_style();
        style.font_size = px(11.).into();
        style.font_weight = gpui::FontWeight::MEDIUM;
        let shaped = label.shape(&style, window);
        let width: f32 = shaped.wrap(None, None).iter().map(|line| line.width).sum();
        window.with_id("eyebrow", |window| {
            let color = animated("color", color, Transition::CSS, window, cx);
            let icon = (self.state != RoundState::Idle).then_some(self.state);
            let shown = presence_list("icon", icon.as_slice(), swap(), EXIT, window, cx);
            let width = width + if icon.is_some() { ICON + GAP } else { 0. };
            // The width with the icon that is there or was last, for placing one that leaves.
            let widths = window.use_keyed_state("widths", cx, |_, _| (icon, width, width));
            let before = widths.update(cx, |(last, current, before), _| {
                if *last != icon {
                    (*last, *before) = (icon, *current);
                }
                *current = width;
                *before
            });
            let mut row = div()
                .relative()
                .flex()
                .h_4()
                .min_w_0()
                .max_w_full()
                .items_center()
                .gap_1p5()
                .type_ratio(11.)
                .medium()
                .text_color(color);
            for present in shown {
                let drawn = match present.key {
                    RoundState::Won => lucide::CHECK.size_3p5().stroke_width(3.).into_any_element(),
                    RoundState::Lost => lucide::X.size_3p5().stroke_width(3.).into_any_element(),
                    _ => div()
                        .size_1p5()
                        .rounded_full()
                        .bg(theme.primary)
                        .into_any_element(),
                };
                let open = present.presence.open;
                let p = if present.initial && open {
                    1.
                } else {
                    present.presence.progress.clamp(0., 1.)
                };
                let (scale, blur) = if reduce || !open {
                    (1., 0.)
                } else {
                    (0.25 + 0.75 * p, 4. * (1. - p))
                };
                let drawn = div()
                    .flex()
                    .flex_none()
                    .size(px(ICON))
                    .items_center()
                    .justify_center()
                    .child(drawn);
                let drawn = effect(drawn)
                    .opacity(p)
                    .blur(blur)
                    .transform(Transform::new().scale(scale));
                let left = if self.centered {
                    (width - before) / 2.
                } else {
                    0.
                };
                row = row.child(if open {
                    div().flex_none().child(drawn)
                } else {
                    div().absolute().left(px(left)).top(px(1.)).child(drawn)
                });
            }
            row.child(div().min_w_0().child(label.truncate().id("state")))
        })
    }
}

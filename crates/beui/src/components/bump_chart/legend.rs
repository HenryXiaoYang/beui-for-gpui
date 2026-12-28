//! Every series with its last rank and how far it went.

use super::Model;
use crate::{
    interaction::focus_visible,
    prelude::*,
    shared::xy::{fill, on_focus_change, sm},
};
use gpui::{CursorStyle, HoverListenerMode, Role};
use std::rc::Rc;

/// The series of a bump chart, which can be pinned here. Goes inside a
/// [`BumpChart`](super::BumpChart).
#[derive(IntoElement)]
pub struct BumpChartLegend {
    style: StyleRefinement,
}

impl BumpChartLegend {
    /// Needs no data of its own: it lists the series of the [`BumpChart`](super::BumpChart) around
    /// it, and panics when it is drawn outside of one.
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for BumpChartLegend {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for BumpChartLegend {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let entries: Vec<_> = window.with_id("legend", |window| {
            let entry = |index| entry(&model, index, window, cx);
            (0..model.data.rows.len()).map(entry).collect()
        });
        let mut root = div()
            .id("legend")
            .grid()
            .grid_cols(if sm(window) { 3 } else { 2 })
            .gap_x_5()
            .gap_y_1()
            .children(entries);
        root.style().refine(&self.style);
        root
    }
}

fn entry(
    model: &Rc<Model>,
    index: usize,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let (row, labels) = (&model.data.rows[index], &model.labels);
    let id = row.id.clone();
    let first = row.ranks.first().copied().flatten();
    let last = row.ranks.last().copied().flatten();
    let gain = (first.zip(last)).map(|(first, last)| i64::from(first) - i64::from(last));
    let change = match gain {
        None => labels.change_unavailable.clone(),
        Some(0) => labels.unchanged.clone(),
        Some(gain) => model.change(gain),
    };
    let short = match gain {
        None | Some(0) => "–".to_owned(),
        Some(gain) if gain > 0 => format!("↑{gain}"),
        Some(gain) => format!("↓{}", gain.unsigned_abs()),
    };
    let pinned = model.is_pinned(&id);
    window.with_id(id.clone(), |window| {
        let focus = window
            .use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
            .read(cx)
            .clone();
        {
            let (model, id) = (model.clone(), id.clone());
            on_focus_change(&focus, window, cx, move |focused, cx| {
                model.focus(focused.then_some((id, None)), cx);
            });
        }
        let ringed = focus_visible("ring", &focus, window, cx);
        let opacity = if model.is_dimmed(&id) { 0.35 } else { 1. };
        let opacity = animated("opacity", opacity, Transition::CSS, window, cx);
        let (keys, hover, toggle) = (model.clone(), model.clone(), model.clone());
        let name = fill(&labels.highlight, &[("name", &row.name)]);
        let toggled = id.clone();
        let button = div()
            .id(("series", index))
            .role(Role::Button)
            .aria_label(format!("{name}, {change}"))
            .aria_toggled(pinned.into())
            .track_focus(&focus)
            .cursor(CursorStyle::PointingHand)
            .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
            .on_hover(move |over, _, cx| hover.hover(over.then(|| id.clone()), cx))
            .on_key_down(move |event, window, cx| keys.on_key(event, window, cx))
            .on_click(move |_, window, cx| toggle.toggle(&toggled, window, cx))
            .relative()
            .flex()
            .min_w_0()
            .items_center()
            .gap_2()
            .rounded_full()
            .px_3()
            .py_2p5()
            .type_xs()
            .text_color(theme.foreground)
            .when(pinned, |this| this.bg(alpha(theme.muted, 0.6)))
            .when(ringed, |this| {
                let ring = div().absolute().inset(px(-4.)).rounded_full();
                this.child(ring.border_2().border_color(theme.ring))
            })
            .child(div().flex_none().size_2().rounded_full().bg(row.color))
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .child(text(row.name.clone()).truncate()),
            )
            .child(
                div()
                    .flex_none()
                    .mono()
                    .child(text(last.map_or("–".into(), |rank| format!("#{rank}"))).tabular()),
            )
            .child(
                div()
                    .flex_none()
                    .min_w_5()
                    .flex()
                    .justify_end()
                    .mono()
                    .type_px(11., 11. * 4. / 3.)
                    .text_color(theme.muted_foreground)
                    .child(text(short).tabular()),
            );
        effect(button).opacity(opacity)
    })
}

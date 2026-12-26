//! The figures below the plot.

use super::{Model, percent};
use crate::{
    prelude::*,
    shared::xy::{fill, sm},
};
use gpui::Role;

/// The total volume, the point of control and the value area of a volume profile. Goes inside a
/// [`VolumeProfile`](super::VolumeProfile).
#[derive(IntoElement)]
pub struct VolumeProfileSummary {
    style: StyleRefinement,
}

impl VolumeProfileSummary {
    /// Shows nothing while there is no data. Drawing it panics outside a
    /// [`VolumeProfile`](super::VolumeProfile).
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

impl Styled for VolumeProfileSummary {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for VolumeProfileSummary {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let model = Model::of_part();
        let (profile, labels) = (&model.profile, &model.labels);
        if profile.rows.is_empty() {
            return div();
        }
        let figure = |id: &'static str,
                      dot: Option<Hsla>,
                      name: SharedString,
                      value: SharedString| {
            let name_row = div()
                .flex()
                .items_center()
                .gap_1p5()
                .text_color(theme.muted_foreground)
                .children(dot.map(|color| div().flex_none().size_1p5().rounded_full().bg(color)))
                .child(text(name.clone()));
            div()
                .id(id)
                .role(Role::Definition)
                .aria_label(format!("{name}: {value}"))
                .flex()
                .flex_col()
                .gap_1p5()
                .child(name_row)
                .child(div().mono().medium().child(text(value).tabular()))
        };
        let wide = sm(window);
        let poc = profile.poc.map_or("–".into(), |index| {
            (model.format_price)(profile.rows[index].price)
        });
        let area = profile.value_area.map(|area| {
            let target = (area.target * 100.).round().to_string();
            let name = fill(&labels.value_area, &[("target", &target)]);
            let low = (model.format_price)(area.price_low);
            let high = (model.format_price)(area.price_high);
            let share = fill(&labels.share_of_volume, &[("share", &percent(area.share))]);
            figure(
                "value-area",
                Some(model.color),
                name,
                format!("{low} – {high}").into(),
            )
            .when(!wide, |this| this.col_span(2))
            .child(div().text_color(theme.muted_foreground).child(text(share)))
        });
        let mut root = div()
            .grid()
            .grid_cols(if wide { 3 } else { 2 })
            .gap_4()
            .border_t_1()
            .border_color(theme.border)
            .pt_4()
            .type_xs()
            .child(figure(
                "total",
                None,
                labels.total_volume.clone(),
                model.amount(profile.total),
            ))
            .child(figure(
                "poc",
                Some(model.poc_color),
                labels.poc.clone(),
                poc,
            ))
            .children(area);
        root.style().refine(&self.style);
        root
    }
}

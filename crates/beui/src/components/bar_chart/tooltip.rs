//! What the inspected category holds.

use super::{BarChartLayout, BarChartOrientation, BarChartTooltipRow, Model};
use crate::{overlay::Side, prelude::*, shared::xy::TooltipContent, tooltip::Tooltip};

/// The inspected category, as [`BarChartTooltip::content`] gets it.
#[derive(Clone, Debug, PartialEq)]
pub struct BarChartTooltipData {
    /// The name of the category.
    pub category: SharedString,
    /// Its place among the categories as they were given, from 0, however they are sorted. Repeated
    /// names don't count.
    pub index: usize,
    /// A row for each visible series, with its value in the category.
    pub rows: Vec<BarChartTooltipRow>,
    /// The sum of the visible series, in which a missing value counts as 0.
    pub total: f64,
}

type Content = Box<dyn FnOnce(BarChartTooltipData, &mut Window, &mut App) -> AnyElement>;

/// The values of the inspected category. It follows the pointer, and stays at the end of the
/// category's longest bar for the keyboard. Goes inside a [`BarChart`](super::BarChart).
#[derive(IntoElement)]
pub struct BarChartTooltip {
    side: Side,
    content: Option<Content>,
    style: StyleRefinement,
}

impl BarChartTooltip {
    /// Panics when it is drawn outside a [`BarChart`](super::BarChart). One with children only has
    /// a tooltip if this is one.
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {
            side: Side::Top,
            content: None,
            style: StyleRefinement::default(),
        }
    }

    /// The side of the pointer it prefers, [`Side::Top`] by default.
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// What it shows in place of the category and its values.
    pub fn content<E: IntoElement>(
        mut self,
        content: impl FnOnce(BarChartTooltipData, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Some(Box::new(move |data, window, cx| {
            content(data, window, cx).into_any_element()
        }));
        self
    }
}

/// Styles the tooltip's surface.
impl Styled for BarChartTooltip {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for BarChartTooltip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let categories = &model.series.table.categories;
        let active = model.inspection.active_index;
        // It stays to fade out, saying what it said.
        let shown = window.use_keyed_state("tooltip-category", cx, |_, _| None);
        let index = shown.update(cx, |shown, _| {
            *shown = active.or(*shown).filter(|index| *index < categories.len());
            *shown
        });
        let opening = model.inspection.clone();
        let mut tip = Tooltip::new("tooltip")
            .follow_cursor(true)
            .side(self.side)
            .open(model.inspection.open && active.is_some())
            .on_open_change(move |open, _, cx| opening.set_open(open, cx))
            .max_w(px(256.));
        tip.style().refine(&self.style);
        if let Some(bounds) = model.area.get() {
            tip = tip.anchor(bounds);
        }
        let Some(index) = index else {
            return tip;
        };
        let rows: Vec<_> = (model.series.visible())
            .map(|row| BarChartTooltipRow {
                id: row.id.clone(),
                name: row.name.clone(),
                color: row.color,
                value: row.values[index],
            })
            .collect();
        let total = model.totals[index];
        let stacked = model.layout == BarChartLayout::Stacked;
        let longest = if stacked {
            total
        } else {
            rows.iter().filter_map(|row| row.value).fold(0., f64::max)
        };
        let along = model.reach(longest).min(1.);
        let across = (model.rank().unwrap_or(0) as f32 + 0.5) / categories.len() as f32;
        let (x, y) = match model.orientation {
            BarChartOrientation::Vertical => (across, 1. - along),
            BarChartOrientation::Horizontal => (along, across),
        };
        let data = BarChartTooltipData {
            category: categories[index].clone(),
            index,
            rows,
            total,
        };
        let content = match self.content {
            Some(content) => content(data, window, cx),
            None => TooltipContent {
                title: data.category,
                total: (stacked && data.rows.len() > 1).then_some(total),
                rows: data.rows,
                format: model.format_value.clone(),
                compact: true,
                labels: model.labels.chart.clone(),
            }
            .into_any_element(),
        };
        tip.anchor_point(x, y).content(content)
    }
}

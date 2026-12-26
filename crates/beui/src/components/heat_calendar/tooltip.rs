//! What the tooltip says.

use super::{GAP, HeatCalendarCell, HeatCalendarDateStyle, MONTH_ROW, Model};
use crate::{
    number::NumberTicker,
    prelude::*,
    shared::xy::{cell_tooltip, fill},
};
use gpui::Bounds;
use jiff::civil::Date;
use std::time::Duration;

/// The day or range that a heat calendar's tooltip is about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeatCalendarTooltipData {
    /// The day that the tooltip hangs from.
    pub date: Date,
    /// That day's count.
    pub count: f64,
    /// The count of the whole range, 0 without one.
    pub total: f64,
    /// First day of the range, the same as `date` without one.
    pub start_date: Date,
    /// Last day of the range, the same as `date` without one. An open range reaches to the day
    /// under the pointer.
    pub end_date: Date,
    /// How many days the range has, 1 without one.
    pub days: usize,
}

type Content = Box<dyn FnOnce(HeatCalendarTooltipData, &mut Window, &mut App) -> AnyElement>;

/// Tells the count of a heat calendar's day, or the total of the selected range. Goes inside a
/// [`HeatCalendar`](super::HeatCalendar).
#[derive(IntoElement)]
pub struct HeatCalendarTooltip {
    content: Option<Content>,
    style: StyleRefinement,
}

impl HeatCalendarTooltip {
    /// Shows the count and the date. Goes inside a [`HeatCalendarGrid`](super::HeatCalendarGrid),
    /// and panics when it is drawn outside a [`HeatCalendar`](super::HeatCalendar).
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {
            content: None,
            style: StyleRefinement::default(),
        }
    }

    /// What it shows in place of the count and the date.
    pub fn content<E: IntoElement>(
        mut self,
        content: impl FnOnce(HeatCalendarTooltipData, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Some(Box::new(move |data, window, cx| {
            content(data, window, cx).into_any_element()
        }));
        self
    }
}

/// Styles the tooltip's surface.
impl Styled for HeatCalendarTooltip {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Model {
    fn tooltip_data(&self, cell: HeatCalendarCell) -> HeatCalendarTooltipData {
        let days = &self.days;
        let index = cell.index();
        let (first, last) = self.span().unwrap_or((index, index));
        HeatCalendarTooltipData {
            date: days.date(index),
            count: days.count(cell),
            total: self
                .span()
                .map_or(0., |(first, last)| days.total(first, last)),
            start_date: days.date(first),
            end_date: days.date(last),
            days: last - first + 1,
        }
    }
}

impl RenderOnce for HeatCalendarTooltip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let tooltip = model.tip(cx).and_then(|tip| {
            let cell = tip.0;
            let bounds = model.grid.get(cx)?;
            let data = model.tooltip_data(cell);
            // Every cell has a tooltip of its own, which fades in anew.
            let id = ElementId::from(("tooltip", cell.index()));
            let content = window.with_id(id.clone(), |window| match self.content {
                Some(content) => content(data, window, cx),
                None => default_content(&model, data, cx),
            });
            let pitch = (f32::from(bounds.size.width) + GAP) / model.days.weeks as f32;
            let corner = point(
                px(cell.week as f32 * pitch - GAP / 2.),
                px(MONTH_ROW + GAP / 2. + cell.day as f32 * pitch),
            );
            let anchor = Bounds::new(bounds.origin + corner, size(px(pitch), px(pitch)));
            let mut tooltip = cell_tooltip(id, &model.state, tip, anchor, content, cx);
            tooltip.style().refine(&self.style);
            Some(tooltip)
        });
        div().absolute().children(tooltip)
    }
}

fn default_content(model: &Model, data: HeatCalendarTooltipData, cx: &App) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    let range = data.days > 1;
    let (value, when) = if range {
        (data.total, model.range(data.start_date, data.end_date))
    } else {
        (
            data.count,
            (model.format_date)(data.date, HeatCalendarDateStyle::Long),
        )
    };
    let days = data.days.to_string();
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_1p5()
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .mono()
                .child(
                    NumberTicker::new("value", value)
                        .duration(Duration::from_millis(350))
                        .start_on_view(false),
                )
                .child(text(model.unit.clone()).tabular()),
        )
        .child(div().text_color(muted).child(text(when)))
        .when(range, |this| {
            let days = fill(&model.labels.days, &[("days", &days)]);
            this.child(div().text_color(muted).child(text(days)))
        })
        .into_any_element()
}

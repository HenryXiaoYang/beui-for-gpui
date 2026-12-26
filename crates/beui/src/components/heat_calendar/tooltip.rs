//! What the tooltip says.

use super::{GAP, HeatCalendarCell, MONTH_ROW, Model, long_date};
use crate::{number::NumberTicker, prelude::*, shared::xy::fill, tooltip::Tooltip};
use gpui::Bounds;
use jiff::civil::Date;

/// The day or range that a heat calendar's tooltip is about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeatCalendarTooltipData {
    /// The day that the tooltip hangs from.
    pub date: Date,
    /// That day's count.
    pub count: f64,
    /// The count of the whole range, 0 without one.
    pub total: f64,
    pub start_date: Date,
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
        let tooltip = model.tip(cx).and_then(|(cell, tip, open)| {
            let bounds = model.grid.get(cx)?;
            let data = model.tooltip_data(cell);
            // Every cell has a tooltip of its own, which fades in anew.
            let id = ElementId::from(("tooltip", cell.index()));
            let content = window.with_id(id.clone(), |window| match self.content {
                Some(content) => content(data, window, cx),
                None => default_content(&model, data, cx),
            });
            let (dismissing, state) = (model.clone(), model.state.clone());
            let pitch = (f32::from(bounds.size.width) + GAP) / model.days.weeks as f32;
            let corner = point(
                px(cell.week as f32 * pitch - GAP / 2.),
                px(MONTH_ROW + GAP / 2. + cell.day as f32 * pitch),
            );
            let tap = match model.state.read(cx).tap {
                Some((pressed, tap)) if pressed == cell => tap,
                _ => 1.,
            };
            let anchor = Bounds::new(bounds.origin + corner, size(px(pitch), px(pitch)))
                .dilate(px(pitch * (tap - 1.) / 2.));
            let content = div().relative().child(content).child(
                div()
                    .id("surface-hover")
                    .absolute()
                    // The surface's padding and border.
                    .left(px(-13.))
                    .right(px(-13.))
                    .top(px(-5.))
                    .bottom(px(-5.))
                    .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
                    .on_hover(move |hovered, window, cx| {
                        super::grid::over(&state, 1, *hovered, window, cx);
                    }),
            );
            let mut tooltip = Tooltip::new(id)
                .anchor(anchor)
                .open(open)
                .on_open_change(move |open, window, cx| {
                    if open {
                        return;
                    }
                    let focused = dismissing.state.update(cx, |state, cx| {
                        state.dismissed = Some(tip);
                        cx.notify();
                        state.focused.is_some()
                    });
                    // Escape reaches only the tooltip, but it clears the range as well.
                    if focused && window.last_input_was_keyboard() && window.is_window_active() {
                        dismissing.select(None, window, cx);
                    }
                })
                .content(content);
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
        (data.count, long_date(data.date).into())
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
                        .duration(0.35)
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

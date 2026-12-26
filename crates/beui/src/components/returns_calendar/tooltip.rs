//! What the tooltip says.

use super::{Model, ReturnsCalendarCell, Span, grid::Layout, ink};
use crate::{
    format::{round, to_fixed},
    number::NumberTicker,
    prelude::*,
    shared::xy::fill,
    tooltip::Tooltip,
};

/// The cell or range that a returns calendar's tooltip is about.
#[derive(Clone, Debug, PartialEq)]
pub struct ReturnsCalendarTooltipData {
    /// The month, the year or the range by name.
    pub label: SharedString,
    /// The return in percent, compounded over a range.
    pub value: f64,
    /// How long a range is, or that a value is a whole year's.
    pub note: Option<SharedString>,
}

type Content = Box<dyn FnOnce(ReturnsCalendarTooltipData, &mut Window, &mut App) -> AnyElement>;

/// Tells a month's or a year's return, or that of the selected range. Goes inside a
/// [`ReturnsCalendar`](super::ReturnsCalendar).
#[derive(IntoElement)]
pub struct ReturnsCalendarTooltip {
    content: Option<Content>,
    style: StyleRefinement,
}

impl ReturnsCalendarTooltip {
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

    /// What it shows in place of the label, the value and the note.
    pub fn content<E: IntoElement>(
        mut self,
        content: impl FnOnce(ReturnsCalendarTooltipData, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Some(Box::new(move |data, window, cx| {
            content(data, window, cx).into_any_element()
        }));
        self
    }
}

/// Styles the tooltip's surface.
impl Styled for ReturnsCalendarTooltip {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Model {
    fn tooltip_data(&self, cell: ReturnsCalendarCell) -> ReturnsCalendarTooltipData {
        let (labels, years) = (&self.labels, &self.returns.years);
        let count = |template: &str, span: Span| {
            Some(fill(template, &[("count", &span.len().to_string())]))
        };
        let name = |cell: ReturnsCalendarCell| {
            let year = years[cell.year];
            match labels.month_names.get(cell.month) {
                Some(month) => format!("{month} {year}"),
                None => year.to_string(),
            }
        };
        match self.span.filter(|span| span.len() > 1) {
            Some(span) => {
                let [first, last] = span.ends().map(name);
                let template = match span {
                    Span::Months(..) => &labels.months,
                    Span::Years(..) => &labels.years,
                };
                ReturnsCalendarTooltipData {
                    label: format!("{first} – {last}").into(),
                    value: self.returns.over(span),
                    note: count(template, span),
                }
            }
            None => ReturnsCalendarTooltipData {
                label: name(cell).into(),
                value: self.returns.value(cell),
                note: cell.is_total().then(|| labels.for_year.clone()),
            },
        }
    }
}

impl RenderOnce for ReturnsCalendarTooltip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let tooltip = model.tip(cx).and_then(|(cell, tip, open)| {
            let bounds = model.grid.get(cx)?;
            let data = model.tooltip_data(cell);
            // Every cell has a tooltip of its own, which fades in anew.
            let id = ElementId::from(("tooltip", cell.index()));
            let content = window.with_id(id.clone(), |window| match self.content {
                Some(content) => content(data, window, cx),
                None => default_content(data, cx),
            });
            let tap = match model.state.read(cx).tap {
                Some((pressed, tap)) if pressed == cell => tap,
                _ => 1.,
            };
            let mut anchor = Layout::new(bounds.size.width).button(cell);
            anchor.origin += bounds.origin;
            let shrunk = anchor.size.map(|length| length * tap);
            anchor.origin += point(
                (anchor.size.width - shrunk.width) / 2.,
                (anchor.size.height - shrunk.height) / 2.,
            );
            anchor.size = shrunk;
            let (dismissing, state) = (model.clone(), model.state.clone());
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

fn default_content(data: ReturnsCalendarTooltipData, cx: &App) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    div()
        .flex()
        .items_center()
        .gap_1p5()
        .child(div().text_color(muted).child(text(data.label)))
        .child(
            div()
                .flex()
                .items_center()
                .mono()
                .text_color(ink(data.value, cx))
                .child(
                    NumberTicker::new("value", round(data.value.abs() * 10.))
                        .format(|tenths| to_fixed(tenths / 10., 1))
                        .prefix(if data.value >= 0. { "+" } else { "−" })
                        .suffix("%")
                        .duration(0.35)
                        .start_on_view(false),
                ),
        )
        .children(
            data.note
                .map(|note| div().text_color(muted).child(text(note))),
        )
        .into_any_element()
}

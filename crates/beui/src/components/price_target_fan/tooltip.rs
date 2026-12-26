//! What the tooltip says.

use super::{
    Hot, Model, dollars, ink,
    model::{HEIGHT, WIDTH},
};
use crate::{format::to_fixed, prelude::*, shared::xy::fill, tooltip::Tooltip};

/// A line of the tooltip.
#[derive(Clone, Debug, PartialEq)]
pub struct PriceTargetFanMetric {
    /// What the value is, such as "Price", from the chart's
    /// [`PriceTargetFanLabels`](super::PriceTargetFanLabels).
    pub label: SharedString,
    /// The value as it is written, such as "$205.00", "34" or "+14.8%".
    pub value: SharedString,
}

/// The day or target that a price target fan's tooltip is about.
#[derive(Clone, Debug, PartialEq)]
pub struct PriceTargetFanTooltipData {
    /// The day, or the target and when it is to be reached.
    pub title: SharedString,
    /// The price, and for a target also how many analysts expect it.
    pub metrics: Vec<PriceTargetFanMetric>,
    /// How far a target is from the current price, and its color.
    pub accent: Option<(PriceTargetFanMetric, Hsla)>,
}

type Content = Box<dyn FnOnce(&PriceTargetFanTooltipData, &mut Window, &mut App) -> AnyElement>;

/// Tells the price of a day or what a target is about. Goes inside a
/// [`PriceTargetFanPlot`](super::PriceTargetFanPlot).
#[derive(IntoElement)]
pub struct PriceTargetFanTooltip {
    content: Option<Content>,
    style: StyleRefinement,
}

impl PriceTargetFanTooltip {
    /// Shows the day or target that is pointed at. Panics when it is drawn outside a
    /// [`PriceTargetFan`](super::PriceTargetFan).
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

    /// What it shows in place of the title and the metrics.
    pub fn content<E: IntoElement>(
        mut self,
        content: impl FnOnce(&PriceTargetFanTooltipData, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Some(Box::new(move |data, window, cx| {
            content(data, window, cx).into_any_element()
        }));
        self
    }
}

/// Styles the tooltip's surface.
impl Styled for PriceTargetFanTooltip {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Model {
    fn tooltip_data(&self, hot: Hot) -> PriceTargetFanTooltipData {
        let labels = &self.labels;
        let metric = |label: &SharedString, value: String| PriceTargetFanMetric {
            label: label.clone(),
            value: value.into(),
        };
        match hot {
            Hot::Target(index) => {
                let target = &self.targets[index];
                let title = fill(&labels.target, &[("key", &target.key)]);
                let change = self.change(target.price);
                let sign = if change >= 0. { "+" } else { "−" };
                let change = format!("{sign}{}%", to_fixed(change.abs(), 1));
                PriceTargetFanTooltipData {
                    title: match &self.horizon {
                        Some(horizon) => format!("{title} · {horizon}").into(),
                        None => title,
                    },
                    metrics: vec![
                        metric(&labels.price, dollars(target.price)),
                        metric(&labels.analysts, target.analysts.to_string()),
                    ],
                    accent: Some((metric(&labels.vs_now, change), self.colors[index])),
                }
            }
            Hot::Day(index) => {
                let (date, price) = self.history[index];
                PriceTargetFanTooltipData {
                    title: date.strftime("%a, %b %-d").to_string().into(),
                    metrics: vec![metric(&labels.price, dollars(price))],
                    accent: None,
                }
            }
        }
    }
}

impl RenderOnce for PriceTargetFanTooltip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let geometry = &model.geometry;
        // It stays to fade out, saying what it said where it was.
        let shown = window.use_keyed_state("tooltip-data", cx, |_, _| None);
        let shown = shown.update(cx, |shown, _| {
            if let Some(hot) = model.hot {
                let at = match hot {
                    Hot::Target(index) => [geometry.end, geometry.targets[index]],
                    Hot::Day(index) => [geometry.days[index], geometry.prices[index]],
                };
                *shown = Some((model.tooltip_data(hot), at));
            }
            shown.clone()
        });
        let dismissed = model.state.read(cx).dismissed.is_some();
        let closing = model.clone();
        let mut tooltip = Tooltip::new("tooltip")
            .open(model.hot.is_some() && !dismissed)
            .on_open_change(move |open, window, cx| {
                if open {
                    return;
                }
                let focused = closing.state.update(cx, |state, cx| {
                    state.dismissed = closing.active.clone();
                    cx.notify();
                    state.focused.is_some()
                });
                // Escape reaches only the tooltip, but it lets go of the day or target as well.
                if focused && window.last_input_was_keyboard() && window.is_window_active() {
                    closing.inspect(None, window, cx);
                }
            })
            .w(px(148.));
        if let Some(bounds) = model.plot.get(cx) {
            tooltip = tooltip.anchor(bounds);
        }
        if let Some((data, [x, y])) = shown {
            let content = match self.content {
                Some(content) => content(&data, window, cx),
                None => default_content(data, cx),
            };
            tooltip = tooltip.anchor_point(x / WIDTH, y / HEIGHT).content(content);
        }
        tooltip.style().refine(&self.style);
        tooltip
    }
}

fn default_content(data: PriceTargetFanTooltipData, cx: &App) -> AnyElement {
    let theme = *cx.theme();
    let row = |metric: PriceTargetFanMetric, color: Hsla| {
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .child(text(metric.label))
            .child(
                div()
                    .mono()
                    .text_color(color)
                    .child(text(metric.value).tabular()),
            )
    };
    let metrics = data.metrics.into_iter();
    div()
        .child(
            div()
                .type_px(11., 11. * 4. / 3.)
                .text_color(theme.muted_foreground)
                .child(text(data.title)),
        )
        .child(
            div()
                .mt_1p5()
                .flex()
                .flex_col()
                .gap_1()
                .children(metrics.map(|metric| row(metric, theme.foreground))),
        )
        .children(data.accent.map(|(metric, color)| {
            row(metric, ink(color, cx))
                .mt_1p5()
                .border_t_1()
                .border_color(theme.border)
                .pt_1p5()
        }))
        .into_any_element()
}

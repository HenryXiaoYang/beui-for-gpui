//! The price above the chart.

use super::{Model, decimals, ink};
use crate::{
    format::{round, to_fixed},
    number::NumberTicker,
    prelude::*,
    shared::xy::fill,
};
use std::time::Duration;

/// The price of the inspected target, or else of the mean one, and how far it is from now. Its
/// children replace that. Goes inside a [`PriceTargetFan`](super::PriceTargetFan).
#[derive(IntoElement)]
pub struct PriceTargetFanHeader {
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl PriceTargetFanHeader {
    /// Shows the price of the inspected target or of the mean one, until it gets children.
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }
}

impl ParentElement for PriceTargetFanHeader {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for PriceTargetFanHeader {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for PriceTargetFanHeader {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut header = div()
            .id("header")
            .mb_1()
            .flex()
            .items_end()
            .justify_between()
            .px_1();
        header.style().refine(&self.style);
        if !self.children.is_empty() {
            return header.children(self.children);
        }
        let model = Model::of_part();
        let theme = *cx.theme();
        let hot = model.hot_target();
        let target = &model.targets[hot.unwrap_or(1)];
        let change = model.change(target.price);
        let color = match hot {
            Some(hot) => model.colors[hot],
            None if change >= 0. => theme.success,
            None => theme.warning,
        };
        // The ticker counts in the smallest unit that shows.
        let decimals = decimals(target.price);
        let unit = 10f64.powi(decimals as i32);
        let name = fill(&model.labels.target, &[("key", &target.key)]);
        header.child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    NumberTicker::new("price", round(target.price * unit))
                        .format(move |price| to_fixed(price / unit, decimals))
                        .prefix("$")
                        .duration(Duration::from_millis(500))
                        .tracking(-0.025)
                        .mono()
                        .type_2xl()
                        .medium()
                        .text_color(theme.foreground),
                )
                .child(
                    NumberTicker::new("change", round(change.abs() * 10.))
                        .format(|tenths| to_fixed(tenths / 10., 1))
                        .prefix(if change >= 0. { "+" } else { "−" })
                        .suffix("%")
                        .duration(Duration::from_millis(500))
                        .mono()
                        .type_xs()
                        .medium()
                        .text_color(ink(color, cx)),
                )
                .child(
                    div()
                        .type_xs()
                        .text_color(theme.muted_foreground)
                        .child(text(name)),
                ),
        )
    }
}

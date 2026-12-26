//! The readout.

use super::{Candle, Model};
use crate::{format::to_fixed, palette, prelude::*};
use gpui::Role;

type Content = Box<dyn FnOnce(&Candle, f64, &mut Window, &mut App) -> AnyElement>;

/// The prices and the volume of the candle with the crosshair, or of the latest one. Goes inside a
/// [`CandlestickChart`](super::CandlestickChart).
#[derive(IntoElement)]
pub struct CandlestickChartLegend {
    content: Option<Content>,
    style: StyleRefinement,
}

impl CandlestickChartLegend {
    /// Needs no data of its own: it reads out the [`CandlestickChart`](super::CandlestickChart)
    /// around it, and panics when it is drawn outside of one. Without candles it is empty.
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

    /// Draws the readout yourself, from the candle and its change from open to close in percent.
    /// The styles of the legend and its text for screen readers don't apply then.
    pub fn content<E: IntoElement>(
        mut self,
        content: impl FnOnce(&Candle, f64, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Some(Box::new(move |candle, change, window, cx| {
            content(candle, change, window, cx).into_any_element()
        }));
        self
    }
}

impl Styled for CandlestickChartLegend {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CandlestickChartLegend {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let model = Model::of_part();
        let mut root = div();
        let Some(candle) = model.focus() else {
            return root.into_any_element();
        };
        let change = if candle.open == 0. {
            0.
        } else {
            (candle.close - candle.open) / candle.open * 100.
        };
        if let Some(content) = self.content {
            return content(candle, change, window, cx);
        }
        let tone: Hsla = match (change >= 0., theme.dark) {
            (true, false) => palette::EMERALD_600.into(),
            (true, true) => palette::EMERALD_400.into(),
            (false, false) => palette::ROSE_600.into(),
            (false, true) => palette::ROSE_400.into(),
        };
        let (labels, price) = (&model.labels, &model.format_price);
        let items = [
            (&labels.open, price(candle.open), tone),
            (&labels.high, price(candle.high), tone),
            (&labels.low, price(candle.low), tone),
            (&labels.close, price(candle.close), tone),
            (
                &labels.volume,
                (model.format_volume)(candle.volume),
                theme.foreground,
            ),
        ];
        let sign = if change >= 0. { "+" } else { "−" };
        let change = format!("{sign}{}%", to_fixed(change.abs(), 2));
        let read = items
            .iter()
            .map(|(name, value, _)| format!("{name} {value}"));
        let spoken = [format!("{} {}", labels.candle, candle.label)]
            .into_iter()
            .chain(read)
            .chain([change.clone()])
            .collect::<Vec<_>>()
            .join(", ");
        root = root.mono().type_xs();
        root.style().refine(&self.style);
        // Boxes are whole device pixels wide, which would add up along this many figures. Each makes
        // up for what the ones before it lost.
        let mut style = window.text_style();
        style.refine(&root.style().text);
        let scale = window.scale_factor();
        let mut end = 0.;
        let mut plain = |content: SharedString, color: Hsla| {
            let content = text(content).tabular().nowrap();
            let line = content.shape(&style, window).wrap(None, None);
            let start = f32::round(end * scale);
            end += line.first().map_or(0., |line| line.width);
            let width = (f32::round(end * scale) - start) / scale;
            div()
                .flex_none()
                .w(px(width))
                .text_color(color)
                .child(content)
        };
        root = root
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x_3()
            .gap_y_1()
            .child(plain(candle.label.clone(), theme.muted_foreground))
            .children(items.into_iter().map(|(name, value, color)| {
                div()
                    .flex()
                    .gap_1()
                    .child(plain(name.clone(), theme.muted_foreground))
                    .child(plain(value, color))
            }))
            .child(plain(change.into(), tone));
        root.id("legend")
            .role(Role::DescriptionList)
            .aria_label(spoken)
            .into_any_element()
    }
}

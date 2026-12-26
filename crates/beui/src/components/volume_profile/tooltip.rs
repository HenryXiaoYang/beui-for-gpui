//! What the inspected range of prices holds.

use super::{Model, VolumeProfileRow, percent};
use crate::{number::NumberTicker, overlay::Side, prelude::*, tooltip::Tooltip};
use std::time::Duration;

type Content = Box<dyn FnOnce(&VolumeProfileRow, &mut Window, &mut App) -> AnyElement>;

/// The prices, the volume and the share of the inspected bar. It follows the pointer, and stays at
/// the bar for the keyboard. Goes inside a [`VolumeProfile`](super::VolumeProfile).
#[derive(IntoElement)]
pub struct VolumeProfileTooltip {
    side: Side,
    content: Option<Content>,
    style: StyleRefinement,
}

impl VolumeProfileTooltip {
    /// Says the prices, the volume, the share and the level. Drawing it panics outside a
    /// [`VolumeProfile`](super::VolumeProfile).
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

    /// What it shows in place of the figures.
    pub fn content<E: IntoElement>(
        mut self,
        content: impl FnOnce(&VolumeProfileRow, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Some(Box::new(move |row, window, cx| {
            content(row, window, cx).into_any_element()
        }));
        self
    }
}

/// Styles the tooltip's surface.
impl Styled for VolumeProfileTooltip {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for VolumeProfileTooltip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let rows = &model.profile.rows;
        let active = model.inspection.active_index;
        // It stays to fade out, saying what it said.
        let shown = window.use_keyed_state("tooltip-row", cx, |_, _| None);
        let row = shown.update(cx, |shown, _| {
            *shown = active.or(*shown).filter(|index| *index < rows.len());
            shown.and_then(|index| rows.get(index))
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
        let Some(row) = row else {
            return tip;
        };
        let content = match self.content {
            Some(content) => content(row, window, cx),
            None => figures(&model, row, cx).into_any_element(),
        };
        tip.anchor_point((row.proportion / 2.).max(0.1), row.center)
            .content(content)
    }
}

fn figures(model: &Model, row: &VolumeProfileRow, cx: &App) -> impl IntoElement + use<> {
    let muted = cx.theme().muted_foreground;
    let ticker = |id: &'static str, value: f64, written: SharedString| {
        let ticker = NumberTicker::new(id, value)
            // As the owner writes it, with its fractions and units.
            .format(move |_| written)
            .start_on_view(false)
            .duration(Duration::from_millis(200))
            .stagger(Duration::ZERO);
        div().flex_none().mono().child(ticker)
    };
    let price = |id, price: f64| ticker(id, price, (model.format_price)(price));
    let line = || div().flex().items_center().gap_1();
    let level = if row.is_poc {
        Some(model.labels.poc.clone())
    } else if row.in_value_area {
        Some(model.labels.inside.clone())
    } else {
        None
    };
    let volume = (model.format_volume)(row.bin.volume);
    div()
        .flex()
        .flex_col()
        .gap_1p5()
        .type_xs()
        .child(
            line()
                .medium()
                .child(price("low", row.bin.price_low))
                .child(text("–"))
                .child(price("high", row.bin.price_high)),
        )
        .child(
            line()
                .flex_wrap()
                .child(ticker("volume", row.bin.volume, volume))
                .child(text(model.unit.clone()))
                .child(line().text_color(muted).child(text("·")).child(ticker(
                    "share",
                    row.share * 100.,
                    percent(row.share).into(),
                ))),
        )
        .children(level.map(|level| div().text_color(muted).child(text(level))))
}

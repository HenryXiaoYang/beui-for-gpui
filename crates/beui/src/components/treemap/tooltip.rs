//! What the tooltip says.

use super::{Model, TreemapItem};
use crate::{number::NumberTicker, overlay::Side, prelude::*, tooltip::Tooltip};
use std::time::Duration;

type Content = Box<dyn FnOnce(&TreemapItem, &mut Window, &mut App) -> AnyElement>;

/// Tells what a tile stands for. Goes inside a [`Treemap`](super::Treemap).
#[derive(IntoElement)]
pub struct TreemapTooltip {
    side: Side,
    content: Option<Content>,
    style: StyleRefinement,
}

impl TreemapTooltip {
    /// Says a tile's groups, name, value, share and description. Drawing it panics outside a
    /// [`Treemap`](super::Treemap).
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

    /// The side it prefers, [`Side::Top`] by default.
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// What it shows in place of the names, the value and the share.
    pub fn content<E: IntoElement>(
        mut self,
        content: impl FnOnce(&TreemapItem, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Some(Box::new(move |item, window, cx| {
            content(item, window, cx).into_any_element()
        }));
        self
    }
}

/// Styles the tooltip's surface.
impl Styled for TreemapTooltip {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for TreemapTooltip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        // It stays to fade out, saying what it said.
        let shown = window.use_keyed_state("tooltip-item", cx, |_, _| None::<TreemapItem>);
        let active = model.inspection.active_index;
        let item = active.and_then(|active| model.tree.shown().nth(active));
        let item = shown.update(cx, |shown, _| {
            if let Some(item) = item.filter(|_| model.inspection.open) {
                *shown = Some(item.clone());
            }
            shown.clone()
        });
        let bounds = model.plot.get(cx);
        let middle = bounds.zip(active).and_then(|(bounds, active)| {
            let [width, height] =
                [bounds.size.width, bounds.size.height].map(|length| f64::from(f32::from(length)));
            let [x, y, w, h] = *model.tree.tiles(width, height).get(active)?;
            Some(((x + w / 2.) as f32, (y + h / 2.) as f32))
        });
        let (x, y) = middle.unwrap_or((0.5, 0.5));
        let inspection = model.inspection.clone();
        let mut tooltip = Tooltip::new("tooltip")
            .side(self.side)
            .follow_cursor(true)
            .anchor_point(x, y)
            .open(model.inspection.open && active.is_some())
            .on_open_change(move |open, _, cx| inspection.set_open(open, cx))
            .max_w(px(256.));
        if let Some(bounds) = bounds {
            tooltip = tooltip.anchor(bounds);
        }
        if let Some(item) = item {
            tooltip = tooltip.content(match self.content {
                Some(content) => content(&item, window, cx),
                None => default_content(&model, &item, cx),
            });
        }
        tooltip.style().refine(&self.style);
        tooltip
    }
}

fn default_content(model: &Model, item: &TreemapItem, cx: &App) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    let groups = &item.path[..item.path.len() - 1];
    let ticker = |id: &'static str, value: f64, written: SharedString| {
        NumberTicker::new(id, value)
            .format(move |_| written)
            .start_on_view(false)
            .duration(Duration::from_millis(200))
            .stagger(Duration::ZERO)
    };
    let share = format!("{}%", item.percent());
    div()
        .flex()
        .flex_col()
        .gap_1p5()
        .when(!groups.is_empty(), |this| {
            let groups = groups.join(" / ");
            this.child(div().text_color(muted).child(text(groups)))
        })
        .child(text(item.label.clone()))
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .mono()
                .child(ticker(
                    "value",
                    item.value,
                    (model.format_value)(item.value),
                ))
                .child(div().text_color(muted).child(text("·")))
                .child(ticker("share", item.share * 100., share.into()).text_color(muted)),
        )
        .children(
            item.description
                .clone()
                .map(|line| div().text_color(muted).child(text(line))),
        )
        .into_any_element()
}

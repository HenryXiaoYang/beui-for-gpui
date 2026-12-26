//! What the tooltip says.

use super::{Active, Model, SankeyPlacedLink, SankeyPlacedNode, percent};
use crate::{number::NumberTicker, overlay::Side, prelude::*, shared::xy::fill, tooltip::Tooltip};
use std::time::Duration;

/// What of a sankey chart is lit up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SankeyActive<'a> {
    /// A node, and with it all flows that enter or leave it.
    Node(&'a SankeyPlacedNode),
    /// A flow, with the nodes at its ends.
    Link {
        /// The flow, with its value and share.
        link: &'a SankeyPlacedLink,
        /// The node it leaves.
        source: &'a SankeyPlacedNode,
        /// The node it enters.
        target: &'a SankeyPlacedNode,
    },
}

type Content = Box<dyn FnOnce(SankeyActive, &mut Window, &mut App) -> AnyElement>;

/// How many flows a node's tooltip lists for each direction.
const MOST_FLOWS: usize = 4;

/// Tells what flows through a node or along a link. Goes inside a
/// [`SankeyChart`](super::SankeyChart).
#[derive(IntoElement)]
pub struct SankeyChartTooltip {
    side: Side,
    content: Option<Content>,
    style: StyleRefinement,
}

impl SankeyChartTooltip {
    /// Shows the node or flow that is lit up. Panics when it is drawn outside a
    /// [`SankeyChart`](super::SankeyChart).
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

    /// What it shows in place of the names and values.
    pub fn content<E: IntoElement>(
        mut self,
        content: impl FnOnce(SankeyActive, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Some(Box::new(move |active, window, cx| {
            content(active, window, cx).into_any_element()
        }));
        self
    }
}

/// Styles the tooltip's surface.
impl Styled for SankeyChartTooltip {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for SankeyChartTooltip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let active = model.active();
        // It stays to fade out, saying what it said.
        let shown = window.use_keyed_state("tooltip-active", cx, |_, _| None);
        let said = shown.update(cx, |shown, _| {
            if let Some(active) = active {
                let id = match active {
                    Active::Node(index) => &model.graph.nodes[index].id,
                    Active::Link(index) => &model.graph.links[index].id,
                };
                *shown = Some((matches!(active, Active::Node(_)), id.clone()));
            }
            let (node, id) = shown.as_ref()?;
            Some(if *node {
                Active::Node(model.graph.nodes.iter().position(|node| node.id == *id)?)
            } else {
                Active::Link(model.graph.links.iter().position(|link| link.id == *id)?)
            })
        });
        let bounds = model.plot.get(cx);
        let point = bounds.and_then(|bounds| {
            let layout = model.lay_out(bounds.size);
            // A node's tooltip leaves its name free, and a link's is at its middle.
            let [x, y] = match active? {
                Active::Node(index) => {
                    let bar = layout.bars.get(index)?;
                    [bar.x + f64::from(model.node_width) / 2., bar.top]
                }
                Active::Link(index) => {
                    let band = layout.bands.get(index)?;
                    [0, 1].map(|axis| (band.from[axis] + band.to[axis]) / 2.)
                }
            };
            let size = bounds.size.map(|length| f64::from(f32::from(length)));
            Some(((x / size.width) as f32, (y / size.height) as f32))
        });
        let (x, y) = point.unwrap_or((0.5, 0.5));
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
        if let Some(said) = said {
            let graph = &model.graph;
            let active = match said {
                Active::Node(index) => SankeyActive::Node(&graph.nodes[index]),
                Active::Link(index) => {
                    let link = &graph.links[index];
                    SankeyActive::Link {
                        link,
                        source: &graph.nodes[link.source],
                        target: &graph.nodes[link.target],
                    }
                }
            };
            tooltip = tooltip.content(match (self.content, said, active) {
                (Some(content), ..) => content(active, window, cx),
                (None, Active::Node(index), _) => node_content(&model, index, cx),
                (None, Active::Link(index), _) => link_content(&model, &graph.links[index], cx),
            });
        }
        tooltip.style().refine(&self.style);
        tooltip
    }
}

fn ticker(id: &'static str, value: f64, written: SharedString) -> NumberTicker {
    NumberTicker::new(id, value)
        .format(move |_| written)
        .start_on_view(false)
        .duration(Duration::from_millis(200))
        .stagger(Duration::ZERO)
}

fn node_content(model: &Model, index: usize, cx: &App) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    let node = &model.graph.nodes[index];
    let value = |value: f64| (model.format_value)(value);
    let through = (node.in_value > 0. && node.out_value > 0.).then(|| {
        let (into, out) = (value(node.in_value), value(node.out_value));
        let line = fill(&model.labels.tooltip_flows, &[("in", &into), ("out", &out)]);
        div().mono().text_color(muted).child(text(line).tabular())
    });
    let flows = [(true, &model.labels.from), (false, &model.labels.to)];
    let flows = flows.into_iter().filter_map(|(incoming, title)| {
        let links = model.graph.links.iter();
        let mut own: Vec<_> = links
            .filter(|link| index == if incoming { link.target } else { link.source })
            .collect();
        own.sort_by(|a, b| b.value.total_cmp(&a.value));
        let more = own.len().saturating_sub(MOST_FLOWS);
        let rows = own.iter().take(MOST_FLOWS).map(|link| {
            let other = if incoming { link.source } else { link.target };
            let name = model.graph.nodes[other].label.clone();
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .child(div().min_w_0().child(text(name).truncate()))
                .child(
                    div()
                        .flex_none()
                        .mono()
                        .text_color(muted)
                        .child(text(value(link.value)).tabular()),
                )
        });
        let more = (more > 0).then(|| fill(&model.labels.more, &[("count", &more.to_string())]));
        (!own.is_empty()).then(|| {
            div()
                .flex()
                .flex_col()
                .gap_0p5()
                .child(div().text_color(muted).child(text(title.clone())))
                .children(rows)
                .children(more.map(|more| div().text_color(muted).child(text(more))))
        })
    });
    div()
        .flex()
        .flex_col()
        .gap_1p5()
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().flex_none().size_2().rounded_full().bg(node.color))
                .child(text(node.label.clone())),
        )
        .child(
            div()
                .flex()
                .mono()
                .child(ticker("value", node.value, value(node.value))),
        )
        .children(through)
        .children(flows)
        .children(
            node.description
                .clone()
                .map(|line| div().text_color(muted).child(text(line))),
        )
        .into_any_element()
}

fn link_content(model: &Model, link: &SankeyPlacedLink, cx: &App) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    let [source, target] = [link.source, link.target].map(|index| &model.graph.nodes[index].label);
    // The share rolls wherever the translation puts it.
    let share = fill(&model.labels.link_share, &[("source", source)]);
    let (before, after) = share.split_once("{share}").unwrap_or((&share, ""));
    let part = |part: &str| (!part.is_empty()).then(|| text(part.to_string()).nowrap());
    div()
        .flex()
        .flex_col()
        .gap_1p5()
        .child(text(format!("{source} → {target}")))
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .mono()
                .child(ticker(
                    "value",
                    link.value,
                    (model.format_value)(link.value),
                ))
                .child(div().text_color(muted).child(text("·")))
                .child(
                    div()
                        .flex()
                        .text_color(muted)
                        .children(part(before))
                        .child(ticker("share", link.share, percent(link.share)))
                        .children(part(after)),
                ),
        )
        .into_any_element()
}

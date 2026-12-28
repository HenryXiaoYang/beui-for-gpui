//! Sankey Chart.

mod model;
mod plot;
mod tooltip;

pub use model::{SankeyLink, SankeyNode, SankeyPlacedLink, SankeyPlacedNode};
pub use plot::SankeyChartPlot;
pub use tooltip::{SankeyActive, SankeyChartTooltip};

use crate::{
    format::{NumberFormat, to_fixed},
    interaction::BoundsTracker,
    prelude::*,
    shared::xy::{
        Format, Inspection, OnActiveChange, context, data_table, fill, provide, use_inspection,
    },
};
use gpui::Role;
use model::Graph;
use std::rc::Rc;

/// The chart's texts, for translation. Names in braces are filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct SankeyChartLabels {
    /// Names the chart unless it has an [`aria_label`](SankeyChart::aria_label). "Sankey chart" by
    /// default.
    pub label: SharedString,
    /// Name of the table that screen readers get beside the drawing, "{label} data" by default.
    pub table_caption: SharedString,
    /// Heads the first column of the table for screen readers, which names each flow. "Flow" by
    /// default.
    pub flow: SharedString,
    /// Heads the second column of the table for screen readers, how much flows. "Value" by default.
    pub value: SharedString,
    /// Heads the third column of the table for screen readers, each flow's part of its source.
    /// "Share of source" by default.
    pub share_of_source: SharedString,
    /// Names a flow in the table for screen readers, "{source} to {target}" by default.
    pub flow_row: SharedString,
    /// Name of the drawing for screen readers, "{label} nodes" by default.
    pub nodes: SharedString,
    /// Spoken for a node that flows both enter and leave, "in {in}, out {out}" by default.
    pub node_flows: SharedString,
    /// In the tooltip of a node that flows both enter and leave, "In {in} · Out {out}" by default.
    pub tooltip_flows: SharedString,
    /// Heads the flows into a node in its tooltip, "From" by default.
    pub from: SharedString,
    /// Heads the flows out of a node in its tooltip, "To" by default.
    pub to: SharedString,
    /// Stands for the flows after the four largest in a node's tooltip, "{count} more" by default.
    pub more: SharedString,
    /// A flow's part of its source in its tooltip, "{share} of {source}" by default.
    pub link_share: SharedString,
    /// Shown in place of the drawing when there are nodes but no links between them, "No flows to
    /// show" by default.
    pub no_flows: SharedString,
    /// Shown in place of the drawing when there are no nodes, "No sankey data" by default.
    pub empty: SharedString,
}

impl Default for SankeyChartLabels {
    fn default() -> Self {
        Self {
            label: "Sankey chart".into(),
            table_caption: "{label} data".into(),
            flow: "Flow".into(),
            value: "Value".into(),
            share_of_source: "Share of source".into(),
            flow_row: "{source} to {target}".into(),
            nodes: "{label} nodes".into(),
            node_flows: "in {in}, out {out}".into(),
            tooltip_flows: "In {in} · Out {out}".into(),
            from: "From".into(),
            to: "To".into(),
            more: "{count} more".into(),
            link_share: "{share} of {source}".into(),
            no_flows: "No flows to show".into(),
            empty: "No sankey data".into(),
        }
    }
}

/// Weighted flows between nodes, in columns from sources to outcomes.
///
/// The links decide which column a node is in. A column keeps the order the nodes were given in,
/// so order them to avoid crossings. Links that would close a loop are left out.
///
/// Without children it is a [`SankeyChartPlot`] and a [`SankeyChartTooltip`]. Give it these parts
/// as children to arrange them otherwise, among anything else. Pointing at a node or a flow lights
/// up what belongs to it. Tab reaches the nodes, and the arrow keys move between them.
///
/// ```
/// # use beui::{prelude::*, sankey_chart::{SankeyChart, SankeyLink, SankeyNode}};
/// SankeyChart::new(
///     "visits",
///     [
///         SankeyNode::new("search", "Search"),
///         SankeyNode::new("ads", "Ads"),
///         SankeyNode::new("landing", "Landing page").color(rgb(0x64748b)),
///         SankeyNode::new("signup", "Signed up"),
///         SankeyNode::new("left", "Left"),
///     ],
///     [
///         SankeyLink::new("search", "landing", 640.),
///         SankeyLink::new("ads", "landing", 210.),
///         SankeyLink::new("landing", "signup", 190.),
///         SankeyLink::new("landing", "left", 660.),
///     ],
/// )
/// .aria_label("Where visits come from and end");
/// ```
#[derive(IntoElement)]
pub struct SankeyChart {
    id: ElementId,
    nodes: Vec<SankeyNode>,
    links: Vec<SankeyLink>,
    label: Option<SharedString>,
    format_value: Format,
    colors: Vec<Hsla>,
    node_width: f32,
    node_padding: f32,
    active: Option<Option<SharedString>>,
    default_active: Option<SharedString>,
    on_active_change: Option<OnActiveChange>,
    labels: SankeyChartLabels,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl SankeyChart {
    /// `id` is unique among its siblings. Links to an unknown node or without a positive value are
    /// left out, and so are nodes without a link.
    pub fn new(
        id: impl Into<ElementId>,
        nodes: impl IntoIterator<Item = SankeyNode>,
        links: impl IntoIterator<Item = SankeyLink>,
    ) -> Self {
        Self {
            id: id.into(),
            nodes: nodes.into_iter().collect(),
            links: links.into_iter().collect(),
            label: None,
            format_value: Rc::new(|value| NumberFormat::new().max_decimals(2).format(value).into()),
            colors: model::default_colors(),
            node_width: 12.,
            node_padding: 16.,
            active: None,
            default_active: None,
            on_active_change: None,
            labels: SankeyChartLabels::default(),
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Names the chart for assistive technology.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Writes values beside the nodes and in the tooltip. Up to two decimals by default.
    pub fn format_value<S: Into<SharedString>>(
        mut self,
        format: impl Fn(f64) -> S + 'static,
    ) -> Self {
        self.format_value = Rc::new(move |value| format(value).into());
        self
    }

    /// Replaces the colors of nodes that have none, which take them in turn.
    pub fn colors<C: Into<Hsla>>(mut self, colors: impl IntoIterator<Item = C>) -> Self {
        let colors: Vec<_> = colors.into_iter().map(Into::into).collect();
        if !colors.is_empty() {
            self.colors = colors;
        }
        self
    }

    /// How wide the bars of the nodes are, 12px by default.
    pub fn node_width(mut self, width: impl Into<Pixels>) -> Self {
        self.node_width = f32::from(width.into()).max(0.);
        self
    }

    /// The space between the nodes of a column, 16px by default. Crowded columns get less.
    pub fn node_padding(mut self, padding: impl Into<Pixels>) -> Self {
        self.node_padding = f32::from(padding.into()).max(0.);
        self
    }

    /// The id of the node or link that is lit up, for controlled use, or `None`. A link's id is
    /// `source:target` unless it has its own.
    pub fn active(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.active = Some(id.map(Into::into));
        self
    }

    /// The id of the node or link that is lit up at first. None by default.
    pub fn default_active(mut self, id: impl Into<SharedString>) -> Self {
        self.default_active = Some(id.into());
        self
    }

    /// Called with the id of the node or link that is now lit up, or `None` when the pointer or the
    /// focus leaves.
    pub fn on_active_change(
        mut self,
        handler: impl Fn(Option<&SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_active_change = Some(Rc::new(handler));
        self
    }

    /// The chart's texts in another language. English by default.
    pub fn labels(mut self, labels: SankeyChartLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl ParentElement for SankeyChart {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Styles the whole chart.
impl Styled for SankeyChart {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// A node or a link by its index.
#[derive(Clone, Copy, PartialEq)]
enum Active {
    Node(usize),
    Link(usize),
}

/// What the parts read.
struct Model {
    graph: Graph,
    /// What the plot says when there is nothing to draw.
    empty: Option<SharedString>,
    node_width: f32,
    node_padding: f32,
    label: SharedString,
    format_value: Format,
    labels: SankeyChartLabels,
    inspection: Inspection,
    /// Where the plot is, for the tooltip.
    plot: BoundsTracker,
}

impl Model {
    fn of_part() -> Rc<Self> {
        context().expect("the parts of a sankey chart go inside a SankeyChart")
    }

    fn active(&self) -> Option<Active> {
        let index = self.inspection.active_index?;
        let nodes = self.graph.nodes.len();
        Some(match index.checked_sub(nodes) {
            Some(link) => Active::Link(link),
            None => Active::Node(index),
        })
    }

    fn lay_out(&self, size: gpui::Size<Pixels>) -> model::Layout {
        let size = [size.width, size.height].map(|length| f32::from(length).into());
        self.graph
            .lay_out(size, self.node_width.into(), self.node_padding.into())
    }

    fn inspect(&self, id: &SharedString, window: &mut Window, cx: &mut App) {
        self.inspection.set_active(Some(id.clone()), window, cx);
        self.inspection.set_open(true, cx);
    }

    fn leave(&self, window: &mut Window, cx: &mut App) {
        self.inspection.set_open(false, cx);
        self.inspection.set_active(None, window, cx);
    }
}

fn percent(share: f64) -> SharedString {
    format!("{}%", to_fixed(share * 100., 1)).into()
}

impl RenderOnce for SankeyChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let given = !self.nodes.is_empty();
        let graph = Graph::new(self.nodes, self.links, &self.colors);
        // Nodes come first, so that one wins over a link with the same id.
        let nodes = graph.nodes.iter().map(|node| node.id.clone());
        let links = graph.links.iter().map(|link| link.id.clone());
        let ids: Vec<_> = nodes.chain(links).collect();
        let id = self.id.clone();
        let (inspection, plot) = window.with_id(id.clone(), |window| {
            let inspection = use_inspection(
                &ids,
                self.active,
                self.default_active,
                self.on_active_change,
                window,
                cx,
            );
            (inspection, bounds_tracker("plot-bounds", window, cx))
        });
        let label = self.label.unwrap_or_else(|| self.labels.label.clone());
        let empty = graph.links.is_empty().then(|| match given {
            true => self.labels.no_flows.clone(),
            false => self.labels.empty.clone(),
        });
        let model = Rc::new(Model {
            graph,
            empty,
            node_width: self.node_width,
            node_padding: self.node_padding,
            label: label.clone(),
            format_value: self.format_value,
            labels: self.labels,
            inspection,
            plot,
        });
        let children = if self.children.is_empty() {
            vec![
                SankeyChartPlot::new().into_any_element(),
                SankeyChartTooltip::new().into_any_element(),
            ]
        } else {
            self.children
        };
        let labels = &model.labels;
        let table = data_table(
            "data",
            fill(&labels.table_caption, &[("label", &label)]),
            vec![
                labels.flow.clone(),
                labels.value.clone(),
                labels.share_of_source.clone(),
            ],
            {
                let model = model.clone();
                move || {
                    let graph = &model.graph;
                    let row = |link: &SankeyPlacedLink| {
                        let [source, target] = [link.source, link.target]
                            .map(|index| graph.nodes[index].label.as_ref());
                        let ends = [("source", source), ("target", target)];
                        vec![
                            fill(&model.labels.flow_row, &ends),
                            (model.format_value)(link.value),
                            percent(link.share),
                        ]
                    };
                    graph.links.iter().map(row).collect()
                }
            },
        );
        let mut root = div()
            .id(id)
            .relative()
            .role(Role::Region)
            .aria_label(label)
            .w_full()
            .min_w_0()
            .children(children)
            .child(table);
        root.style().refine(&self.style);
        provide(model, root)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Render, TestAppContext};
    use std::cell::RefCell;

    struct Stage(usize, Rc<RefCell<Vec<Option<SharedString>>>>);

    impl Render for Stage {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let node = |id: &'static str| SankeyNode::new(id, id);
            let nodes = ["a", "b", "c"].map(node);
            let links = match self.0 {
                0 => vec![],
                1 => vec![SankeyLink::new("a", "b", 2.), SankeyLink::new("b", "a", 1.)],
                _ => vec![SankeyLink::new("b", "c", 1e-9)],
            };
            let reported = self.1.clone();
            let chart =
                SankeyChart::new("chart", nodes, links).on_active_change(move |id, _, _| {
                    reported.borrow_mut().push(id.cloned());
                });
            crate::interaction::browser_focus(div().size_full().child(chart), window, cx)
        }
    }

    #[gpui::test]
    fn focus_goes_on_when_its_node_leaves(cx: &mut TestAppContext) {
        let reported = Rc::new(RefCell::new(Vec::new()));
        let log = reported.clone();
        cx.update(crate::init);
        let (stage, cx) = cx.add_window_view(|_, _| Stage(0, log));
        let mut show = |data: usize, keys: &str| {
            stage.update(cx, |stage, cx| {
                stage.0 = data;
                cx.notify();
            });
            cx.run_until_parked();
            cx.simulate_keystrokes(keys);
            cx.run_until_parked();
        };
        show(0, "tab right");
        assert!(reported.borrow().is_empty());
        show(1, "tab");
        show(2, "right");
        let ids = reported
            .borrow()
            .iter()
            .flatten()
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(ids, ["a", "b", "c"]);
        show(0, "tab");
    }

    #[gpui::test]
    fn it_rests_until_it_is_scrolled_to(cx: &mut TestAppContext) {
        use crate::testing::frames;
        let page = |_: &mut Window, _: &mut App| {
            let nodes = ["a", "b"].map(|id| SankeyNode::new(id, id));
            let chart = SankeyChart::new("chart", nodes, [SankeyLink::new("a", "b", 1.)]);
            div().size_full().child(div().mt(px(3000.)).child(chart))
        };
        let cx = crate::testing::window(Some([500., 400.]), page, cx);
        frames(cx, 100);
        assert_eq!(frames(cx, 10), 0);
        cx.simulate_resize(size(px(500.), px(3900.)));
        assert!(frames(cx, 10) == 10 && frames(cx, 200) < 200);
        assert_eq!(frames(cx, 10), 0);
    }
}

//! What flows where, and the columns and bands that show it.

use crate::shared::xy::drawable;
use gpui::{Hsla, SharedString, rgb};
use std::collections::{HashMap, HashSet, VecDeque};

/// Something that flows come from or go to.
#[derive(Clone, Debug, PartialEq)]
pub struct SankeyNode {
    /// What links refer to. Of nodes with the same id the first one shows.
    pub id: SharedString,
    /// Its name beside the bar and in tooltips.
    pub label: SharedString,
    /// Color of its bar and its end of the flows. `None` takes one of the chart's colors in turn.
    pub color: Option<Hsla>,
    /// Another line in the tooltip, which screen readers say as well. None by default.
    pub description: Option<SharedString>,
}

impl SankeyNode {
    /// `id` is what links refer to, and `label` is the name on the chart.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            color: None,
            description: None,
        }
    }

    /// Colors its bar and its end of the flows. By default it takes one of the chart's
    /// [`colors`](super::SankeyChart::colors) in turn.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Another line in the tooltip, which screen readers say as well.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// A flow between two nodes.
#[derive(Clone, Debug, PartialEq)]
pub struct SankeyLink {
    /// Names the link to the chart, `source:target` for `None`. Of links with the same id the first
    /// one shows, but those without one add up.
    pub id: Option<SharedString>,
    /// The id of the node it leaves.
    pub source: SharedString,
    /// The id of the node it enters.
    pub target: SharedString,
    /// How much flows. Without a positive value it is left out.
    pub value: f64,
}

impl SankeyLink {
    /// `source` and `target` are the ids of nodes, and `value` is how much flows. Links between the
    /// same two nodes add up.
    pub fn new(
        source: impl Into<SharedString>,
        target: impl Into<SharedString>,
        value: f64,
    ) -> Self {
        Self {
            id: None,
            source: source.into(),
            target: target.into(),
            value,
        }
    }

    /// Names the link for [`SankeyChart::active`](super::SankeyChart::active), "source:target" by
    /// default. Links with their own ids aren't added up.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }
}

/// A node with its totals.
#[derive(Clone, Debug, PartialEq)]
pub struct SankeyPlacedNode {
    /// The [`SankeyNode::id`].
    pub id: SharedString,
    /// The [`SankeyNode::label`].
    pub label: SharedString,
    /// Its own color, or the one it took from the chart's.
    pub color: Hsla,
    /// The [`SankeyNode::description`], if it has one.
    pub description: Option<SharedString>,
    /// The larger one of what comes in and what goes out.
    pub value: f64,
    /// The sum of the flows into it, 0 for a source.
    pub in_value: f64,
    /// The sum of the flows out of it, 0 for an outcome.
    pub out_value: f64,
    /// Its column, 0 for the first.
    pub depth: usize,
}

/// A flow with its share.
#[derive(Clone, Debug, PartialEq)]
pub struct SankeyPlacedLink {
    /// The [`SankeyLink::id`], or "source:target" for a link without one.
    pub id: SharedString,
    /// How much flows, added up for links between the same nodes.
    pub value: f64,
    /// How much of its source's value it is, from 0 to 1.
    pub share: f64,
    pub(super) source: usize,
    pub(super) target: usize,
}

/// The flows that can be drawn. Nodes are in the order of the columns, from top to bottom.
#[derive(Clone, Default)]
pub(super) struct Graph {
    pub nodes: Vec<SankeyPlacedNode>,
    pub links: Vec<SankeyPlacedLink>,
    pub columns: usize,
}

/// A node's bar.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Bar {
    pub x: f64,
    pub top: f64,
    pub bottom: f64,
}

impl Bar {
    pub fn middle(self) -> f64 {
        (self.top + self.bottom) / 2.
    }

    fn shift(&mut self, by: f64) {
        self.top += by;
        self.bottom += by;
    }
}

/// A link's band, by where the middle of its line starts and ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Band {
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub width: f64,
}

#[derive(Default)]
pub(super) struct Layout {
    pub bars: Vec<Bar>,
    pub bands: Vec<Band>,
    /// From one column to the next.
    pub step: f64,
}

pub(super) fn default_colors() -> Vec<Hsla> {
    [0x1d4ed8, 0x4d7c0f, 0x0f766e, 0xb45309, 0xbe123c, 0x475569]
        .map(|color| rgb(color).into())
        .to_vec()
}

/// A link between nodes by index.
struct Edge {
    id: SharedString,
    source: usize,
    target: usize,
    value: f64,
}

/// The links that can be drawn, with those between the same nodes added up.
fn edges(links: Vec<SankeyLink>, nodes: &HashMap<SharedString, usize>) -> Vec<Edge> {
    let mut known: HashMap<SharedString, usize> = HashMap::new();
    let mut edges: Vec<Edge> = Vec::new();
    for link in links {
        let ends = nodes.get(&link.source).zip(nodes.get(&link.target));
        let Some((&source, &target)) = ends.filter(|(source, target)| source != target) else {
            continue;
        };
        if !(drawable(&link.value) && link.value > 0.) {
            continue;
        }
        let named = link.id.is_some();
        let id = link
            .id
            .unwrap_or_else(|| format!("{}:{}", link.source, link.target).into());
        match known.get(&id) {
            None => {
                known.insert(id.clone(), edges.len());
                edges.push(Edge {
                    id,
                    source,
                    target,
                    value: link.value,
                });
            }
            Some(&at) if !named => {
                let edge = &mut edges[at];
                if (edge.source, edge.target) == (source, target) {
                    edge.value += link.value;
                }
            }
            Some(_) => {}
        }
    }
    edges
}

/// Drops the links that close a loop: those back to a node on the path that a depth-first search
/// took, so that the direction listed first survives.
fn without_loops(edges: Vec<Edge>, count: usize) -> Vec<Edge> {
    #[derive(Clone, Copy, PartialEq)]
    enum Seen {
        Not,
        OnPath,
        Done,
    }
    let mut outgoing = vec![Vec::new(); count];
    for (index, edge) in edges.iter().enumerate() {
        outgoing[edge.source].push(index);
    }
    let mut seen = vec![Seen::Not; count];
    let mut back = HashSet::new();
    for root in 0..count {
        if seen[root] != Seen::Not {
            continue;
        }
        seen[root] = Seen::OnPath;
        let mut path = vec![(root, 0)];
        while let Some((node, next)) = path.last_mut() {
            let Some(&index) = outgoing[*node].get(*next) else {
                seen[*node] = Seen::Done;
                path.pop();
                continue;
            };
            *next += 1;
            let target = edges[index].target;
            match seen[target] {
                Seen::OnPath => {
                    back.insert(index);
                }
                Seen::Not => {
                    seen[target] = Seen::OnPath;
                    path.push((target, 0));
                }
                Seen::Done => {}
            }
        }
    }
    let edges = edges.into_iter().enumerate();
    edges
        .filter(|(index, _)| !back.contains(index))
        .map(|(_, edge)| edge)
        .collect()
}

/// How many steps the longest way to each node has.
fn depths(edges: &[Edge], count: usize) -> Vec<usize> {
    let mut outgoing = vec![Vec::new(); count];
    let mut waiting = vec![0; count];
    for edge in edges {
        outgoing[edge.source].push(edge.target);
        waiting[edge.target] += 1;
    }
    let mut depths = vec![0; count];
    let mut queue: VecDeque<_> = (0..count).filter(|node| waiting[*node] == 0).collect();
    while let Some(node) = queue.pop_front() {
        for &target in &outgoing[node] {
            depths[target] = depths[target].max(depths[node] + 1);
            waiting[target] -= 1;
            if waiting[target] == 0 {
                queue.push_back(target);
            }
        }
    }
    depths
}

impl Graph {
    /// Leaves out links that can't be drawn, and nodes without any.
    pub fn new(nodes: Vec<SankeyNode>, links: Vec<SankeyLink>, colors: &[Hsla]) -> Self {
        let mut known = HashMap::new();
        let mut unique = Vec::new();
        for node in nodes {
            known.entry(node.id.clone()).or_insert_with(|| {
                unique.push(node);
                unique.len() - 1
            });
        }
        let edges = without_loops(edges(links, &known), unique.len());
        let depths = depths(&edges, unique.len());
        let (mut incoming, mut outgoing) = (vec![0.; unique.len()], vec![0.; unique.len()]);
        for edge in &edges {
            outgoing[edge.source] += edge.value;
            incoming[edge.target] += edge.value;
        }
        let last = depths.iter().copied().max().unwrap_or(0);
        let mut order: Vec<_> = (0..unique.len())
            .filter(|node| incoming[*node] > 0. || outgoing[*node] > 0.)
            .collect();
        // What nothing leaves goes to the last column, so that all outcomes line up there.
        let depth = |node: usize| {
            if outgoing[node] > 0. {
                depths[node]
            } else {
                last
            }
        };
        order.sort_by_key(|node| depth(*node));
        let mut places = vec![0; unique.len()];
        let nodes: Vec<_> = order
            .iter()
            .enumerate()
            .map(|(place, &index)| {
                places[index] = place;
                let node = &unique[index];
                SankeyPlacedNode {
                    id: node.id.clone(),
                    label: node.label.clone(),
                    color: node.color.unwrap_or(colors[index % colors.len()]),
                    description: node.description.clone(),
                    value: incoming[index].max(outgoing[index]),
                    in_value: incoming[index],
                    out_value: outgoing[index],
                    depth: depth(index),
                }
            })
            .collect();
        let links = edges
            .into_iter()
            .map(|edge| {
                let (source, target) = (places[edge.source], places[edge.target]);
                SankeyPlacedLink {
                    id: edge.id,
                    value: edge.value,
                    share: edge.value / nodes[source].value,
                    source,
                    target,
                }
            })
            .collect();
        Self {
            columns: if nodes.is_empty() { 0 } else { last + 1 },
            nodes,
            links,
        }
    }

    pub fn column(&self, depth: usize) -> std::ops::Range<usize> {
        let start = self.nodes.partition_point(|node| node.depth < depth);
        start..self.nodes.partition_point(|node| node.depth <= depth)
    }

    /// Sizes the nodes by value and moves them towards their neighbours, which shortens the links.
    /// Each column keeps the order the nodes were given in, so that new values move nothing past
    /// anything else.
    pub fn lay_out(&self, [width, height]: [f64; 2], node_width: f64, padding: f64) -> Layout {
        if self.nodes.is_empty() || width <= 0. || height <= 0. {
            return Layout::default();
        }
        let columns: Vec<_> = (0..self.columns).map(|depth| self.column(depth)).collect();
        let step = if self.columns > 1 {
            (width - node_width) / (self.columns - 1) as f64
        } else {
            0.
        };
        // One scale for all: the fullest column fills the height.
        let padding = columns
            .iter()
            .filter(|column| column.len() > 1)
            .map(|column| height * 0.5 / (column.len() - 1) as f64)
            .fold(padding, f64::min);
        let scale = columns
            .iter()
            .filter(|column| !column.is_empty())
            .map(|column| {
                let total: f64 = self.nodes[column.clone()]
                    .iter()
                    .map(|node| node.value)
                    .sum();
                (height - (column.len() - 1) as f64 * padding) / total
            })
            .fold(f64::MAX, f64::min);

        let mut bars = vec![Bar::default(); self.nodes.len()];
        for column in &columns {
            let mut y = 0.;
            for index in column.clone() {
                let node = &self.nodes[index];
                bars[index] = Bar {
                    x: node.depth as f64 * step,
                    top: y,
                    bottom: y + node.value * scale,
                };
                y = bars[index].bottom + padding;
            }
            let offset = (height - (y - padding)) / 2.;
            for bar in &mut bars[column.clone()] {
                bar.shift(offset);
            }
        }

        let (mut incoming, mut outgoing) = (
            vec![Vec::new(); self.nodes.len()],
            vec![Vec::new(); self.nodes.len()],
        );
        for (index, link) in self.links.iter().enumerate() {
            incoming[link.target].push((index, link.source));
            outgoing[link.source].push((index, link.target));
        }
        let relax = |bars: &mut [Bar], depth: usize, alpha: f64, links: &[Vec<(usize, usize)>]| {
            let column = columns[depth].clone();
            for index in column.clone() {
                let (mut weighted, mut total) = (0., 0.);
                for &(link, other) in &links[index] {
                    let value = self.links[link].value;
                    weighted += bars[other].middle() * value;
                    total += value;
                }
                if total > 0. {
                    let by = (weighted / total - bars[index].middle()) * alpha;
                    bars[index].shift(by);
                }
            }
            keep_apart(&mut bars[column], padding, height);
        };
        const PASSES: i32 = 6;
        for pass in 0..PASSES {
            let alpha = 0.99f64.powi(pass);
            for depth in 1..self.columns {
                relax(&mut bars, depth, alpha, &incoming);
            }
            for depth in (0..self.columns - 1).rev() {
                relax(&mut bars, depth, alpha, &outgoing);
            }
        }

        // The links of a node lie in the order of the nodes at their other ends, so that they
        // don't cross there.
        let stack = |links: &mut Vec<Vec<(usize, usize)>>| {
            let mut tops = vec![0.; self.links.len()];
            for (index, links) in links.iter_mut().enumerate() {
                links.sort_by(|a, b| bars[a.1].top.total_cmp(&bars[b.1].top));
                let mut y = bars[index].top;
                for (link, _) in links {
                    tops[*link] = y;
                    y += self.links[*link].value * scale;
                }
            }
            tops
        };
        let (leaving, arriving) = (stack(&mut outgoing), stack(&mut incoming));
        let bands = self.links.iter().enumerate().map(|(index, link)| {
            let width = link.value * scale;
            Band {
                from: [
                    bars[link.source].x + node_width,
                    leaving[index] + width / 2.,
                ],
                to: [bars[link.target].x, arriving[index] + width / 2.],
                width,
            }
        });
        Layout {
            bands: bands.collect(),
            bars,
            step,
        }
    }

    /// The node that a key moves to from `current`, or that itself. `None` for other keys.
    pub fn next_node(&self, key: &str, bars: &[Bar], current: usize) -> Option<usize> {
        let depth = self.nodes.get(current)?.depth;
        // The nearest one by height in the next column that way.
        let across = |mut depths: Box<dyn Iterator<Item = usize>>| {
            let column = depths.find_map(|depth| {
                let column = self.column(depth);
                (!column.is_empty()).then_some(column)
            })?;
            let away = |index: usize| (bars[index].middle() - bars[current].middle()).abs();
            column.reduce(|best, index| {
                if away(index) < away(best) {
                    index
                } else {
                    best
                }
            })
        };
        let next = match key {
            "home" => Some(0),
            "end" => Some(self.nodes.len() - 1),
            "up" => current
                .checked_sub(1)
                .filter(|_| self.column(depth).start < current),
            "down" => Some(current + 1).filter(|next| self.column(depth).contains(next)),
            "left" => across(Box::new((0..depth).rev())),
            "right" => across(Box::new(depth + 1..self.columns)),
            _ => return None,
        };
        Some(next.unwrap_or(current))
    }
}

/// Pushes the bars of a column down and then up again until none overlap or stick out.
fn keep_apart(bars: &mut [Bar], padding: f64, height: f64) {
    let mut y = 0.;
    for bar in bars.iter_mut() {
        bar.shift((y - bar.top).max(0.));
        y = bar.bottom + padding;
    }
    let mut y = height;
    for bar in bars.iter_mut().rev() {
        bar.shift(-(bar.bottom - y).max(0.));
        y = bar.top - padding;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn graph(nodes: &[&'static str], links: &[(&'static str, &'static str, f64)]) -> Graph {
        let nodes = nodes.iter().map(|id| SankeyNode::new(*id, *id)).collect();
        let links = links
            .iter()
            .map(|(source, target, value)| SankeyLink::new(*source, *target, *value))
            .collect();
        Graph::new(nodes, links, &default_colors())
    }

    fn ids(graph: &Graph) -> Vec<&str> {
        graph.nodes.iter().map(|node| node.id.as_ref()).collect()
    }

    #[test]
    fn drops_what_cant_be_drawn() {
        let graph = graph(
            &["a", "b", "b", "c", "alone"],
            &[
                ("a", "b", 2.),
                ("a", "b", 3.),
                ("b", "c", 1.),
                ("c", "a", 9.),
                ("a", "a", 1.),
                ("a", "nowhere", 1.),
                ("b", "c", f64::NAN),
                ("a", "c", 0.),
                ("a", "c", f64::MAX),
            ],
        );
        assert_eq!(ids(&graph), ["a", "b", "c"]);
        let links: Vec<_> = graph
            .links
            .iter()
            .map(|link| (link.id.as_ref(), link.value))
            .collect();
        assert_eq!(links, [("a:b", 5.), ("b:c", 1.)]);
        assert_eq!(
            (graph.nodes[1].in_value, graph.nodes[1].out_value),
            (5., 1.)
        );
        assert_eq!((graph.columns, graph.links[1].share), (3, 0.2));
    }

    #[test]
    fn outcomes_line_up_in_the_last_column() {
        let graph = graph(
            &["early", "source", "middle", "late"],
            &[
                ("source", "early", 1.),
                ("source", "middle", 3.),
                ("middle", "late", 3.),
            ],
        );
        assert_eq!(ids(&graph), ["source", "middle", "early", "late"]);
        assert_eq!(graph.column(2), 2..4);
    }

    #[test]
    fn bars_fill_the_height_without_overlapping() {
        let graph = graph(
            &["a", "b", "c", "d"],
            &[("a", "c", 30.), ("a", "d", 10.), ("b", "d", 20.)],
        );
        let layout = graph.lay_out([212., 116.], 12., 16.);
        let [a, b, c, d] = layout.bars[..] else {
            panic!("four bars")
        };
        assert_eq!((a.x, c.x, layout.step), (0., 200., 200.));
        let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
        assert!(near(a.top, 0.) && near(b.bottom, 116.) && near(b.top - a.bottom, 16.));
        assert!(near(d.bottom - d.top, 50.) && d.top >= c.bottom + 16. - 1e-6);
        // Both bands into the last node touch and fill it.
        let [_, upper, lower] = layout.bands[..] else {
            panic!("three bands")
        };
        assert!(near(upper.to[1] - upper.width / 2., d.top));
        assert!(near(
            upper.to[1] + upper.width / 2.,
            lower.to[1] - lower.width / 2.
        ));
        assert!(graph.lay_out([0., 100.], 12., 16.).bars.is_empty());
        let least = self::graph(&["a", "b"], &[("a", "b", 5e-324)]);
        let least = least.lay_out([212., 116.], 12., 16.);
        assert!(least.bars.iter().all(|bar| bar.middle().is_finite()));
        assert!(Graph::default().lay_out([9., 9.], 12., 16.).bars.is_empty());
    }

    #[test]
    fn keys_walk_columns() {
        let graph = graph(
            &["a", "b", "c", "d"],
            &[("a", "c", 30.), ("a", "d", 10.), ("b", "d", 20.)],
        );
        let bars = graph.lay_out([212., 116.], 12., 16.).bars;
        let go = |key, from| graph.next_node(key, &bars, from);
        assert_eq!(
            (go("down", 0), go("down", 1), go("up", 2)),
            (Some(1), Some(1), Some(2))
        );
        assert_eq!(
            (go("right", 1), go("left", 2), go("right", 3)),
            (Some(3), Some(0), Some(3))
        );
        assert_eq!(
            (go("home", 3), go("end", 0), go("x", 0)),
            (Some(0), Some(3), None)
        );
    }
}

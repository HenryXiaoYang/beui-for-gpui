//! Shares of the whole and the rectangles that show them.

use crate::shared::xy::drawable;
use gpui::{Hsla, SharedString, rgb};
use std::collections::HashSet;

/// A part of the whole: one tile, or a group of them.
#[derive(Clone, Debug, PartialEq)]
pub struct TreemapNode {
    /// Tells the node from all others in the chart, also those in other groups. Keep it when the
    /// value changes. Of nodes with the same id the first one shows.
    pub id: SharedString,
    /// The name on the tile, or of a group in the tooltip and, if it is an outermost one, the
    /// legend.
    pub label: SharedString,
    /// The color of the tile, or of a group's tiles that have none. By default that of the group
    /// around it, or one of the chart's.
    pub color: Option<Hsla>,
    /// The color of the text on the tile, or on a group's tiles that have none. By default that of
    /// the group around it, or the chart's.
    pub text_color: Option<Hsla>,
    /// Another line in the tooltip, which is also read out with the tile. A group's shows nowhere.
    pub description: Option<SharedString>,
    kind: Kind,
}

#[derive(Clone, Debug, PartialEq)]
enum Kind {
    Leaf(f64),
    Group(Vec<TreemapNode>),
}

impl TreemapNode {
    fn of(id: SharedString, label: SharedString, kind: Kind) -> Self {
        Self {
            id,
            label,
            color: None,
            text_color: None,
            description: None,
            kind,
        }
    }

    /// A tile whose area stands for `value`. Without a positive value it has none.
    pub fn leaf(id: impl Into<SharedString>, label: impl Into<SharedString>, value: f64) -> Self {
        Self::of(id.into(), label.into(), Kind::Leaf(value))
    }

    /// A rectangle of tiles that weighs as much as they do together.
    pub fn group(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        children: impl IntoIterator<Item = TreemapNode>,
    ) -> Self {
        let children = children.into_iter().collect();
        Self::of(id.into(), label.into(), Kind::Group(children))
    }

    /// Sets the color of the tile, or of a group's tiles that have none.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Sets the color of the text on the tile, or on a group's tiles that have none.
    pub fn text_color(mut self, color: impl Into<Hsla>) -> Self {
        self.text_color = Some(color.into());
        self
    }

    /// Adds a line to the tile's tooltip, which is also read out. On a group it does nothing.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// A leaf of a treemap with all that it inherits.
#[derive(Clone, Debug, PartialEq)]
pub struct TreemapItem {
    /// The id of the [`TreemapNode`].
    pub id: SharedString,
    /// The name of the [`TreemapNode`], without its groups.
    pub label: SharedString,
    /// The value the tile stands for, always above zero in a tile or a tooltip.
    pub value: f64,
    /// How much of the whole it is, from 0 to 1.
    pub share: f64,
    /// The color of the tile, its own or an inherited one.
    pub color: Hsla,
    /// The color of the text on the tile, its own or an inherited one.
    pub text_color: Hsla,
    /// The node's own line for the tooltip.
    pub description: Option<SharedString>,
    /// The names of its groups, outermost first, and its own.
    pub path: Vec<SharedString>,
}

/// An entry of the legend.
pub(super) struct Root {
    pub label: SharedString,
    pub color: Hsla,
    pub value: f64,
}

/// A node and its weight.
enum Resolved {
    Leaf(f64),
    Group(Vec<Resolved>, f64),
}

impl Resolved {
    fn value(&self) -> f64 {
        match self {
            Self::Leaf(value) | Self::Group(_, value) => *value,
        }
    }
}

/// `x`, `y`, `width` and `height`, as parts of the plot's width and height.
pub(super) type Area = [f64; 4];

pub(super) struct Tree {
    pub items: Vec<TreemapItem>,
    pub roots: Vec<Root>,
    nodes: Vec<Resolved>,
}

/// The colors of the outermost nodes that have none, in turn.
pub(super) fn default_colors() -> Vec<Hsla> {
    [0x1d4ed8, 0x4d7c0f, 0x0f766e, 0xb45309, 0xbe123c, 0x475569]
        .map(|color| rgb(color).into())
        .to_vec()
}

#[derive(Default)]
struct Builder {
    seen: HashSet<SharedString>,
    items: Vec<TreemapItem>,
}

impl Builder {
    fn resolve(
        &mut self,
        node: TreemapNode,
        path: &[SharedString],
        [color, text_color]: [Hsla; 2],
    ) -> Option<Resolved> {
        if !self.seen.insert(node.id.clone()) {
            return None;
        }
        let color = node.color.unwrap_or(color);
        let text_color = node.text_color.unwrap_or(text_color);
        let path = [path, std::slice::from_ref(&node.label)].concat();
        Some(match node.kind {
            Kind::Group(children) => {
                let children: Vec<_> = children
                    .into_iter()
                    .filter_map(|child| self.resolve(child, &path, [color, text_color]))
                    .collect();
                let value = children.iter().map(Resolved::value).sum();
                Resolved::Group(children, value)
            }
            Kind::Leaf(value) => {
                let value = if drawable(&value) { value.max(0.) } else { 0. };
                self.items.push(TreemapItem {
                    id: node.id,
                    label: node.label,
                    value,
                    share: 0.,
                    color,
                    text_color,
                    description: node.description,
                    path,
                });
                Resolved::Leaf(value)
            }
        })
    }
}

impl Tree {
    pub fn new(data: Vec<TreemapNode>, colors: &[Hsla], text_color: Hsla) -> Self {
        let mut builder = Builder::default();
        let (mut roots, mut nodes) = (Vec::new(), Vec::new());
        for (index, node) in data.into_iter().enumerate() {
            let color = colors[index % colors.len()];
            let mut root = Root {
                label: node.label.clone(),
                color: node.color.unwrap_or(color),
                value: 0.,
            };
            if let Some(node) = builder.resolve(node, &[], [color, text_color]) {
                root.value = node.value();
                roots.push(root);
                nodes.push(node);
            }
        }
        let mut items = builder.items;
        let total: f64 = nodes.iter().map(Resolved::value).sum();
        for item in &mut items {
            item.share = if total > 0. { item.value / total } else { 0. };
        }
        Self {
            items,
            roots,
            nodes,
        }
    }

    /// The items with a tile, in the order of the tiles.
    pub fn shown(&self) -> impl Iterator<Item = &TreemapItem> {
        self.items.iter().filter(|item| item.value > 0.)
    }

    /// The area of every shown item in a plot of `width` by `height`. Rectangles are halved along
    /// their longer side, so that both parts weigh about the same and the order stays:
    /// <https://d3js.org/d3-hierarchy/treemap#treemapBinary>.
    pub fn tiles(&self, width: f64, height: f64) -> Vec<Area> {
        let mut tiles = Vec::new();
        if width > 0. && height > 0. {
            let nodes: Vec<_> = self.nodes.iter().collect();
            partition(&nodes, [0., 0., 1., 1.], width / height, &mut tiles);
        }
        tiles
    }
}

/// Shares `area` among `siblings`. `ratio` is how wide the plot is for its height.
fn partition(siblings: &[&Resolved], area: Area, ratio: f64, tiles: &mut Vec<Area>) {
    let positive: Vec<_> = siblings
        .iter()
        .copied()
        .filter(|node| node.value() > 0.)
        .collect();
    let [first, rest @ ..] = positive.as_slice() else {
        return;
    };
    if rest.is_empty() {
        return match first {
            Resolved::Leaf(..) => tiles.push(area),
            Resolved::Group(children, _) => {
                let children: Vec<_> = children.iter().collect();
                partition(&children, area, ratio, tiles);
            }
        };
    }
    let total: f64 = positive.iter().map(|node| node.value()).sum();
    let (mut cut, mut part) = (1, first.value());
    for node in &rest[..rest.len() - 1] {
        let next = part + node.value();
        if (next - total / 2.).abs() > (part - total / 2.).abs() {
            break;
        }
        (cut, part) = (cut + 1, next);
    }
    let fraction = part / total;
    let [x, y, w, h] = area;
    let halves = if w * ratio >= h {
        let split = w * fraction;
        [[x, y, split, h], [x + split, y, w - split, h]]
    } else {
        let split = h * fraction;
        [[x, y, w, split], [x, y + split, w, h - split]]
    };
    let (before, after) = positive.split_at(cut);
    partition(before, halves[0], ratio, tiles);
    partition(after, halves[1], ratio, tiles);
}

/// The tile that a key moves to from `current`: the nearest one in an arrow's direction, where
/// being off to the side counts double. `None` for other keys. `tiles` are in pixels.
pub(super) fn next_tile(key: &str, tiles: &[Area], current: usize) -> Option<usize> {
    let middle = |[x, y, w, h]: Area| [x + w / 2., y + h / 2.];
    let (axis, direction) = match key {
        "home" => return Some(0),
        "end" => return Some(tiles.len().saturating_sub(1)),
        "left" => (0, -1.),
        "right" => (0, 1.),
        "up" => (1, -1.),
        "down" => (1, 1.),
        _ => return None,
    };
    let from = middle(*tiles.get(current)?);
    let (mut next, mut best) = (current, f64::INFINITY);
    for (index, tile) in tiles.iter().enumerate() {
        let to = middle(*tile);
        let forward = (to[axis] - from[axis]) * direction;
        let score = forward + (to[1 - axis] - from[1 - axis]).abs() * 2.;
        if forward > 0.01 && score < best {
            (next, best) = (index, score);
        }
    }
    Some(next)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(data: Vec<TreemapNode>) -> Tree {
        Tree::new(data, &default_colors(), gpui::white())
    }

    #[test]
    fn areas_are_shares_and_fill_the_plot() {
        let tree = tree(vec![
            TreemapNode::group(
                "g",
                "Group",
                [
                    TreemapNode::leaf("a", "A", 6.),
                    TreemapNode::leaf("b", "B", 2.),
                ],
            ),
            TreemapNode::leaf("zero", "Zero", 0.),
            TreemapNode::leaf("c", "C", 4.),
        ]);
        let shares: Vec<_> = tree.shown().map(|item| item.share).collect();
        let tiles = tree.tiles(200., 100.);
        assert_eq!(tiles.len(), 3);
        for ([_, _, w, h], share) in tiles.iter().zip(shares) {
            assert!((w * h - share).abs() < 1e-9);
        }
        // The group takes the left two thirds, which are wider than high.
        assert!((tiles[0][2] - 0.5).abs() < 1e-9 && tiles[0][3] == 1.);
        assert_eq!(tree.items[1].path, ["Group", "B"].map(SharedString::from));
        assert_eq!(tree.items[1].color, default_colors()[0]);
    }

    #[test]
    fn odd_data_draws_what_it_can() {
        assert!(tree(Vec::new()).tiles(10., 10.).is_empty());
        let odd = tree(vec![
            TreemapNode::leaf("a", "A", f64::NAN),
            TreemapNode::leaf("b", "B", -3.),
            TreemapNode::leaf("max", "Max", f64::MAX),
            TreemapNode::group("empty", "Empty", []),
            TreemapNode::leaf("c", "C", 2.),
            TreemapNode::leaf("c", "Again", 9.),
        ]);
        assert_eq!(odd.tiles(10., 10.), [[0., 0., 1., 1.]]);
        assert_eq!((odd.items.len(), odd.roots.len()), (4, 5));
        assert!(odd.tiles(0., 10.).is_empty());
    }

    #[test]
    fn arrows_go_to_the_nearest_tile() {
        // One on the left, two above each other on the right.
        let tiles = [
            [0., 0., 50., 100.],
            [50., 0., 50., 40.],
            [50., 40., 50., 60.],
        ];
        let go = |key, from| next_tile(key, &tiles, from);
        assert_eq!(go("right", 0), Some(2));
        assert_eq!(go("up", 2), Some(1));
        assert_eq!((go("up", 1), go("left", 1)), (Some(1), Some(0)));
        assert_eq!(go("left", 0), Some(0));
        assert_eq!(
            (go("end", 0), go("home", 2), go("a", 0)),
            (Some(2), Some(0), None)
        );
    }
}

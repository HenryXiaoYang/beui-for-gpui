//! File tree.

use crate::{interaction::focus_visible, prelude::*, shared_layout_bg::SharedLayoutBg};
use gpui::{CursorStyle, Entity, FocusHandle, KeyDownEvent, Role};
use std::rc::Rc;

/// Files and folders as a tree whose branches spring open, with a highlight that glides to the row
/// under the pointer or the keyboard focus.
///
/// The arrow keys, Home and End move between rows, right and left also open and close folders, and
/// Enter and Space select. The tree is one stop for Tab.
///
/// It keeps its selection and open folders itself, starting from `default_*`. Pass
/// [`value`](Self::value) or [`expanded`](Self::expanded) to keep them yourself.
///
/// ```
/// # use beui::{file_tree::{FileTree, FileTreeFile, FileTreeFolder}, prelude::*};
/// FileTree::new("project")
///     .default_expanded(["src"])
///     .child(
///         FileTreeFolder::new("src", "src")
///             .child(FileTreeFile::new("src/main.rs", "main.rs").icon(lucide::BRACES)),
///     )
///     .child(FileTreeFile::new("readme", "README.md"))
///     .on_change(|value, _, _| println!("selected {value}"));
/// ```
#[derive(IntoElement)]
pub struct FileTree {
    id: ElementId,
    nodes: Vec<FileTreeNode>,
    value: Option<Option<SharedString>>,
    default_value: Option<SharedString>,
    on_change: Option<OnChange>,
    expanded: Option<Vec<SharedString>>,
    default_expanded: Vec<SharedString>,
    on_expanded_change: Option<OnExpanded>,
    aria_label: SharedString,
    indent: f32,
    style: StyleRefinement,
}

type OnChange = Box<dyn Fn(&SharedString, &mut Window, &mut App)>;
type OnExpanded = Box<dyn Fn(&[SharedString], &mut Window, &mut App)>;

/// A row of a [`FileTree`] and what is in it. Made from a [`FileTreeFolder`] or a
/// [`FileTreeFile`].
pub struct FileTreeNode {
    value: SharedString,
    name: SharedString,
    icon: Option<AnyElement>,
    disabled: bool,
    /// `None` for a file.
    children: Option<Vec<FileTreeNode>>,
}

impl FileTreeNode {
    fn new(value: SharedString, name: SharedString, children: Option<Vec<Self>>) -> Self {
        Self {
            value,
            name,
            icon: None,
            disabled: false,
            children,
        }
    }
}

/// A folder in a [`FileTree`].
pub struct FileTreeFolder(FileTreeNode);

/// A file in a [`FileTree`].
pub struct FileTreeFile(FileTreeNode);

macro_rules! node {
    ($name:ident, $children:expr) => {
        impl $name {
            /// `value` identifies the row in the whole tree, and `name` is the text on it.
            pub fn new(value: impl Into<SharedString>, name: impl Into<SharedString>) -> Self {
                Self(FileTreeNode::new(value.into(), name.into(), $children))
            }

            /// Replaces the default icon, which is 16px in the color of the row.
            pub fn icon(mut self, icon: impl IntoElement) -> Self {
                self.0.icon = Some(icon.into_any_element());
                self
            }

            /// Dims the row and blocks selecting and opening it. The keyboard still reaches it.
            pub fn disabled(mut self, disabled: bool) -> Self {
                self.0.disabled = disabled;
                self
            }
        }

        impl From<$name> for FileTreeNode {
            fn from(node: $name) -> Self {
                node.0
            }
        }
    };
}
node!(FileTreeFolder, Some(Vec::new()));
node!(FileTreeFile, None);

impl FileTreeFolder {
    /// Adds a file or folder to this one.
    pub fn child(mut self, node: impl Into<FileTreeNode>) -> Self {
        self.0.children.get_or_insert_default().push(node.into());
        self
    }

    pub fn children<N: Into<FileTreeNode>>(self, nodes: impl IntoIterator<Item = N>) -> Self {
        nodes.into_iter().fold(self, |this, node| this.child(node))
    }
}

impl FileTree {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            nodes: Vec::new(),
            value: None,
            default_value: None,
            on_change: None,
            expanded: None,
            default_expanded: Vec::new(),
            on_expanded_change: None,
            aria_label: "Files".into(),
            indent: 18.,
            style: StyleRefinement::default(),
        }
    }

    /// Adds a file or folder at the top level.
    pub fn child(mut self, node: impl Into<FileTreeNode>) -> Self {
        self.nodes.push(node.into());
        self
    }

    pub fn children<N: Into<FileTreeNode>>(mut self, nodes: impl IntoIterator<Item = N>) -> Self {
        self.nodes.extend(nodes.into_iter().map(Into::into));
        self
    }

    /// The selected row, or `None` for none, for controlled use.
    pub fn value(mut self, value: Option<impl Into<SharedString>>) -> Self {
        self.value = Some(value.map(Into::into));
        self
    }

    /// The row that is selected at first.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// Called with the value of a file or folder when the user selects it.
    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }

    /// The values of the open folders, for controlled use.
    pub fn expanded<S: Into<SharedString>>(mut self, folders: impl IntoIterator<Item = S>) -> Self {
        self.expanded = Some(folders.into_iter().map(Into::into).collect());
        self
    }

    /// The values of the folders that are open at first.
    pub fn default_expanded<S: Into<SharedString>>(
        mut self,
        folders: impl IntoIterator<Item = S>,
    ) -> Self {
        self.default_expanded = folders.into_iter().map(Into::into).collect();
        self
    }

    /// Called with the values of all open folders when the user opens or closes one.
    pub fn on_expanded_change(
        mut self,
        handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_expanded_change = Some(Box::new(handler));
        self
    }

    /// Names the tree for assistive technology. "Files" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = label.into();
        self
    }

    /// How much further each level starts to the right, in pixels. 18 by default.
    pub fn indent(mut self, indent: f32) -> Self {
        self.indent = indent;
        self
    }
}

impl Styled for FileTree {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

const ROW: f32 = 36.;
const ROW_ENTER: Transition = Transition::tween(0.22, Ease::OUT);
const BRANCH_DRAW: Transition = Transition::tween(0.3, Ease::OUT);

/// A row in view.
struct Row {
    node: FileTreeNode,
    depth: usize,
    /// Its folder's place among the rows.
    parent: Option<usize>,
    /// Its place in its folder, from 1.
    position: usize,
    siblings: usize,
    open: bool,
}

fn flatten(
    nodes: Vec<FileTreeNode>,
    expanded: &[SharedString],
    depth: usize,
    parent: Option<usize>,
    rows: &mut Vec<Row>,
) {
    let siblings = nodes.len();
    for (index, mut node) in nodes.into_iter().enumerate() {
        let open = node.children.is_some() && expanded.contains(&node.value);
        let children = node.children.as_mut().map(std::mem::take);
        let at = rows.len();
        rows.push(Row {
            node,
            depth,
            parent,
            position: index + 1,
            siblings,
            open,
        });
        if let Some(children) = children.filter(|_| open) {
            flatten(children, expanded, depth + 1, Some(at), rows);
        }
    }
}

/// `expanded` with `folder` opened, or closed if it was open.
fn toggled(expanded: &[SharedString], folder: &SharedString) -> Vec<SharedString> {
    let mut next = expanded.to_vec();
    match next.iter().position(|open| open == folder) {
        Some(at) => {
            next.remove(at);
        }
        None => next.push(folder.clone()),
    }
    next
}

/// What an arrow key does on a row.
#[derive(Debug, PartialEq, Eq)]
enum Step {
    Focus(usize),
    Toggle,
}

fn step(rows: &[Row], at: usize, key: &str) -> Option<Step> {
    let row = &rows[at];
    let folder = row.node.children.is_some();
    match key {
        "down" => (at + 1 < rows.len()).then(|| Step::Focus(at + 1)),
        "up" => at.checked_sub(1).map(Step::Focus),
        "home" => Some(Step::Focus(0)),
        "end" => Some(Step::Focus(rows.len() - 1)),
        "right" if folder && !row.open && !row.node.disabled => Some(Step::Toggle),
        "right" if folder => {
            let child = rows.get(at + 1)?;
            (child.parent == Some(at)).then_some(Step::Focus(at + 1))
        }
        "left" if row.open && !row.node.disabled => Some(Step::Toggle),
        "left" => row.parent.map(Step::Focus),
        _ => None,
    }
}

/// What all rows share: the state and who to tell.
struct Tree {
    value: Entity<Option<SharedString>>,
    expanded: Entity<Vec<SharedString>>,
    current: Vec<SharedString>,
    controlled: (bool, bool),
    on_change: Option<OnChange>,
    on_expanded_change: Option<OnExpanded>,
}

impl Tree {
    fn select(&self, value: &SharedString, window: &mut Window, cx: &mut App) {
        if !self.controlled.0 {
            self.value.write(cx, Some(value.clone()));
        }
        if let Some(handler) = &self.on_change {
            handler(value, window, cx);
        }
    }

    fn toggle(&self, folder: &SharedString, window: &mut Window, cx: &mut App) {
        let next = toggled(&self.current, folder);
        if !self.controlled.1 {
            self.expanded.write(cx, next.clone());
        }
        if let Some(handler) = &self.on_expanded_change {
            handler(&next, window, cx);
        }
    }
}

impl RenderOnce for FileTree {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let default_value = self.default_value;
            let value = window.use_keyed_state("value", cx, |_, _| default_value);
            let default_expanded = self.default_expanded;
            let expanded = window.use_keyed_state("expanded", cx, |_, _| default_expanded);
            let selected = self.value.clone().unwrap_or_else(|| value.read(cx).clone());
            let controlled = (self.value.is_some(), self.expanded.is_some());
            let current = self.expanded.unwrap_or_else(|| expanded.read(cx).clone());

            let mut rows = Vec::new();
            flatten(self.nodes, &current, 0, None, &mut rows);
            let handles: Rc<[FocusHandle]> = rows
                .iter()
                .map(|row| {
                    window.with_id(row.node.value.clone(), |window| {
                        let handle = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
                        handle.read(cx).clone()
                    })
                })
                .collect();
            // The row that Tab goes to: the last one that had the focus.
            let stop = window.use_keyed_state("stop", cx, |_, _| selected.clone());
            let focused = handles.iter().position(|handle| handle.is_focused(window));
            let stop = stop.update(cx, |stop, _| {
                let known = rows
                    .iter()
                    .position(|row| Some(&row.node.value) == stop.as_ref());
                let at = focused.or(known).unwrap_or(0);
                *stop = rows.get(at).map(|row| row.node.value.clone());
                at
            });

            let tree = Rc::new(Tree {
                value,
                expanded,
                current,
                controlled,
                on_change: self.on_change,
                on_expanded_change: self.on_expanded_change,
            });
            let steps: Vec<_> = (0..rows.len())
                .map(|at| {
                    ["down", "up", "home", "end", "right", "left"]
                        .map(|key| (key, step(&rows, at, key)))
                })
                .collect();
            let rows: Vec<_> = rows
                .into_iter()
                .zip(steps)
                .enumerate()
                .map(|(index, (row, steps))| {
                    let selected = selected.as_ref() == Some(&row.node.value);
                    let focus = handles[index].clone().tab_stop(index == stop);
                    let (keys, value) = (tree.clone(), row.node.value.clone());
                    let handles = handles.clone();
                    let on_key = move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                        let pressed = event.keystroke.key.as_str();
                        let Some((_, step)) = steps.iter().find(|(key, _)| *key == pressed) else {
                            return;
                        };
                        cx.stop_propagation();
                        match step {
                            Some(Step::Focus(at)) => window.focus(&handles[*at], cx),
                            Some(Step::Toggle) => keys.toggle(&value, window, cx),
                            None => {}
                        }
                    };
                    window.with_id(row.node.value.clone(), |window| {
                        let motion = settle(index, &row, window, cx);
                        let button =
                            button(row, selected, focus, self.indent, tree.clone(), window, cx)
                                .on_key_down(on_key);
                        effect(button)
                            .opacity(motion.0)
                            .transform(crate::Transform::new().translate(0., motion.1))
                    })
                })
                .collect();

            let mut list = SharedLayoutBg::new(id)
                .role(Role::Tree)
                .aria_label(self.aria_label)
                .inset(0.)
                .pill_height(ROW)
                .pill_style(|pill| pill.rounded_full().bg(cx.theme().muted))
                .min_w_0()
                .children(rows);
            list.style().refine(&self.style);
            list
        })
    }
}

/// The opacity of a row, and how far it is below its place: it drops in when it appears and
/// springs along when rows open or close above it.
fn settle(index: usize, row: &Row, window: &mut Window, cx: &mut App) -> (f32, f32) {
    let shown = if row.node.disabled { 0.42 } else { 1. };
    if motion::reduced_motion(cx) {
        return (shown, 0.);
    }
    let enter = ROW_ENTER.delay((row.position as f32 * 0.025).min(0.1));
    let opacity = animated_from("opacity", 0., shown, enter, window, cx);
    let drop = animated_from("drop", -6., 0., enter, window, cx);
    let place = index as f32 * ROW;
    let spring = motion::SPRING_LAYOUT_FROM_REST;
    let at = animated("place", place, spring, window, cx);
    (opacity, drop + at - place)
}

fn button(
    row: Row,
    selected: bool,
    focus: FocusHandle,
    indent: f32,
    tree: Rc<Tree>,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Stateful<gpui::Div> {
    let theme = *cx.theme();
    let reduced = motion::reduced_motion(cx);
    let Row { node, open, .. } = row;
    let folder = node.children.is_some();
    let pointer = pointer("pointer", window, cx);
    let ringed = focus_visible("ringed", &focus, window, cx);
    let ink = |strong: bool| {
        if strong {
            theme.foreground
        } else {
            theme.muted_foreground
        }
    };
    let color = ink(selected || pointer.hovered);
    let color = animated("color", color, Transition::CSS, window, cx);
    let icon_color = ink(open || pointer.hovered);
    let icon_color = animated("icon-color", icon_color, Transition::CSS, window, cx);
    let ground = if selected {
        theme.muted
    } else {
        gpui::transparent_black()
    };
    let ground = animated("ground", ground, Transition::CSS, window, cx);

    let branch = (row.depth > 0).then(|| {
        let draw = if reduced {
            Transition::NONE
        } else {
            BRANCH_DRAW
        };
        let drawn = animated_from("branch", 0., 1., draw, window, cx);
        div()
            .absolute()
            .top_0()
            .left(px(20. + (row.depth - 1) as f32 * indent))
            .w(px(1.))
            .h(px(ROW * drawn))
            .bg(alpha(theme.border, 0.7 * drawn))
    });
    let turn = if reduced {
        Transition::NONE
    } else {
        motion::SPRING_SWAP
    };
    let angle = if open { 90. } else { 0. };
    let first = if reduced { angle } else { 0. };
    let angle = animated_from("chevron", first, angle, turn, window, cx);
    let icon = match node.icon {
        Some(icon) => icon,
        None if folder => folder_icon(open, window, cx),
        None => lucide::FILE.size_4().into_any_element(),
    };
    let square = || {
        div()
            .relative()
            .flex()
            .flex_none()
            .size_4()
            .items_center()
            .justify_center()
    };
    let (name, value) = (node.name.clone(), node.value);
    pointer
        .track(div().id("row"))
        .relative()
        .flex()
        .h(px(ROW))
        .w_full()
        .items_center()
        .gap_2()
        .pl(px(12. + row.depth as f32 * indent))
        .pr_3()
        .rounded_full()
        .bg(ground)
        .type_sm()
        .text_color(color)
        .when(selected, |this| this.medium())
        .role(Role::TreeItem)
        .aria_label(name.clone())
        .aria_level(row.depth + 1)
        .aria_position_in_set(row.position)
        .aria_size_of_set(row.siblings)
        .aria_selected(selected)
        .when(folder, |this| this.aria_expanded(open))
        .cursor(if node.disabled {
            CursorStyle::OperationNotAllowed
        } else {
            CursorStyle::PointingHand
        })
        .track_focus(&focus)
        .when(!node.disabled, |this| {
            this.on_click(move |_, window, cx| {
                tree.select(&value, window, cx);
                if folder {
                    tree.toggle(&value, window, cx);
                }
            })
        })
        .children(branch)
        .child(square().when(folder, |this| {
            this.child(lucide::CHEVRON_RIGHT.size_3p5().rotate(angle))
        }))
        .child(square().text_color(icon_color).child(icon))
        .child(div().flex_1().min_w_0().child(text(name).truncate()))
        .when(ringed, |this| {
            this.child(box_shadow(px(ROW / 2.), [ring(2., theme.ring).inset()]))
        })
}

/// An open and a closed folder that trade places with a small turn.
fn folder_icon(open: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    if motion::reduced_motion(cx) {
        let icon = if open {
            lucide::FOLDER_OPEN
        } else {
            lucide::FOLDER
        };
        return icon.size_4().into_any_element();
    }
    let mut side = |id: &'static str, icon: Icon, shown: bool, lean: f32| {
        window.with_id(id, |window| {
            let target = f32::from(u8::from(shown));
            let progress = animated("shown", target, motion::SPRING_SWAP, window, cx);
            let mounted = shown || progress != 0.;
            // It comes in leaning one way and leaves leaning the other.
            let (angle, turn) = match (shown, mounted) {
                (true, _) => (0., motion::SPRING_SWAP),
                (_, true) => (-lean, motion::SPRING_SWAP),
                _ => (lean, Transition::NONE),
            };
            let angle = animated("angle", angle, turn, window, cx);
            mounted.then(|| {
                effect(div().cover().child(icon.size_4()))
                    .opacity(progress.clamp(0., 1.))
                    .transform(
                        crate::Transform::new()
                            .scale(0.75 + 0.25 * progress)
                            .rotate(angle),
                    )
            })
        })
    };
    let closed = side("closed", lucide::FOLDER, !open, 8.);
    let opened = side("open", lucide::FOLDER_OPEN, open, -8.);
    div()
        .cover()
        .children(closed)
        .children(opened)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(expanded: &[&'static str]) -> Vec<Row> {
        let expanded: Vec<SharedString> = expanded.iter().map(|id| (*id).into()).collect();
        let tree = FileTree::new("tree")
            .child(
                FileTreeFolder::new("app", "app")
                    .child(FileTreeFolder::new("lib", "lib").child(FileTreeFile::new("a", "a.rs")))
                    .child(FileTreeFile::new("b", "b.rs")),
            )
            .child(FileTreeFolder::new("locked", "locked").disabled(true))
            .child(FileTreeFolder::new("empty", "empty"));
        let mut rows = Vec::new();
        flatten(tree.nodes, &expanded, 0, None, &mut rows);
        rows
    }

    fn outline(rows: &[Row]) -> String {
        let row = |row: &Row| {
            let (at, of) = (row.position, row.siblings);
            format!("{}{} {at}/{of}", "-".repeat(row.depth), row.node.value)
        };
        rows.iter().map(row).collect::<Vec<_>>().join(", ")
    }

    #[test]
    fn only_open_folders_show_what_is_in_them() {
        assert_eq!(
            outline(&rows(&["lib", "b"])),
            "app 1/3, locked 2/3, empty 3/3"
        );
        assert_eq!(
            outline(&rows(&["app", "lib"])),
            "app 1/3, -lib 1/2, --a 1/1, -b 2/2, locked 2/3, empty 3/3"
        );
    }

    #[test]
    fn arrow_keys() {
        let rows = rows(&["app", "lib", "empty"]);
        // app, lib, a, b, locked, empty
        for (at, key, expected) in [
            (0, "up", None),
            (0, "down", Some(Step::Focus(1))),
            (5, "down", None),
            (3, "home", Some(Step::Focus(0))),
            (3, "end", Some(Step::Focus(5))),
            (0, "right", Some(Step::Focus(1))),
            (2, "right", None),
            (2, "left", Some(Step::Focus(1))),
            (1, "left", Some(Step::Toggle)),
            (4, "right", None),
            (4, "left", None),
            (5, "right", None),
            (5, "left", Some(Step::Toggle)),
        ] {
            assert_eq!(step(&rows, at, key), expected, "{key} at {at}");
        }
    }

    #[test]
    fn toggling() {
        let open = ["a".into(), "b".into()];
        assert_eq!(toggled(&open, &"a".into()), ["b"]);
        assert_eq!(toggled(&open, &"c".into()), ["a", "b", "c"]);
    }
}

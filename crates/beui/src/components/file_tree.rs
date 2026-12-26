//! File tree.

use crate::{glide::glide, interaction::focus_visible, prelude::*};
use gpui::{
    Bounds, CursorStyle, Entity, FocusHandle, HoverListenerMode, KeyDownEvent, Role, ScrollHandle,
    canvas,
};
use std::{
    collections::{HashMap, HashSet},
    ops::Range,
    rc::Rc,
};

/// Files and folders as a tree whose branches spring open, with a highlight that glides to the row
/// under the pointer or the keyboard focus.
///
/// The arrow keys, Home and End move between rows, right and left also open and close folders, and
/// Enter and Space select. The tree is one stop for Tab.
///
/// It keeps its selection and open folders itself, starting from `default_*`. Pass
/// [`value`](Self::value) or [`expanded`](Self::expanded) to keep them yourself.
///
/// Give it a height, such as `.h_full()`, and it scrolls when its rows need more. Of a long tree it
/// draws only the rows in view.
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
    /// Builds more children.
    build: Option<Build>,
}

type Build = Box<dyn FnOnce() -> Vec<FileTreeNode>>;

impl FileTreeNode {
    fn new(value: SharedString, name: SharedString, children: Option<Vec<Self>>) -> Self {
        Self {
            value,
            name,
            icon: None,
            disabled: false,
            children,
            build: None,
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

    /// Adds files or folders to this one. They have to be of one type, so mix files and folders
    /// with [`child`](Self::child).
    pub fn children<N: Into<FileTreeNode>>(self, nodes: impl IntoIterator<Item = N>) -> Self {
        nodes.into_iter().fold(self, |this, node| this.child(node))
    }

    /// The children of a large folder, which are only built while it is open.
    ///
    /// ```
    /// # use beui::{file_tree::{FileTreeFile, FileTreeFolder}, prelude::*};
    /// # let files: std::rc::Rc<[SharedString]> = std::rc::Rc::new([]);
    /// FileTreeFolder::new("logs", "logs")
    ///     .children_with(move || files.iter().map(|name| FileTreeFile::new(name, name)).collect());
    /// ```
    pub fn children_with<N: Into<FileTreeNode>>(
        mut self,
        nodes: impl FnOnce() -> Vec<N> + 'static,
    ) -> Self {
        self.0.build = Some(Box::new(|| nodes().into_iter().map(Into::into).collect()));
        self
    }
}

impl FileTree {
    /// `id` is unique among its siblings: the selection, the open folders and the scroll position
    /// are kept under it.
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

    /// Adds files or folders at the top level. They have to be of one type, so mix files and
    /// folders with [`child`](Self::child).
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
    pub fn indent(mut self, indent: impl Into<Pixels>) -> Self {
        self.indent = f32::from(indent.into());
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
/// The highlight's.
const FADE: Transition = Transition::tween(0.3, Ease(0.25, 0.1, 0.35, 1.));

/// Shorter trees are drawn whole.
const LONG: usize = 100;
/// How many rows a long tree draws past each edge of what is in view.
const OVERSCAN: usize = 8;

/// A row that no closed folder hides.
struct Row {
    value: SharedString,
    name: SharedString,
    disabled: bool,
    folder: bool,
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
    expanded: &HashSet<SharedString>,
    depth: usize,
    parent: Option<usize>,
    rows: &mut Vec<Row>,
    icons: &mut Vec<Option<AnyElement>>,
) {
    let siblings = nodes.len();
    for (index, node) in nodes.into_iter().enumerate() {
        let open = node.children.is_some() && expanded.contains(&node.value);
        let at = rows.len();
        icons.push(node.icon);
        rows.push(Row {
            value: node.value,
            name: node.name,
            disabled: node.disabled,
            folder: node.children.is_some(),
            depth,
            parent,
            position: index + 1,
            siblings,
            open,
        });
        if let Some(mut children) = node.children.filter(|_| open) {
            children.extend(node.build.into_iter().flat_map(|build| build()));
            flatten(children, expanded, depth + 1, Some(at), rows, icons);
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
    let folder = row.folder;
    match key {
        "down" => (at + 1 < rows.len()).then(|| Step::Focus(at + 1)),
        "up" => at.checked_sub(1).map(Step::Focus),
        "home" => Some(Step::Focus(0)),
        "end" => Some(Step::Focus(rows.len() - 1)),
        "right" if folder && !row.open && !row.disabled => Some(Step::Toggle),
        "right" if folder => {
            let child = rows.get(at + 1)?;
            (child.parent == Some(at)).then_some(Step::Focus(at + 1))
        }
        "left" if row.open && !row.disabled => Some(Step::Toggle),
        "left" => row.parent.map(Step::Focus),
        _ => None,
    }
}

/// Which row has the highlight.
#[derive(Debug, Default, PartialEq)]
struct Highlight {
    on: bool,
    /// The last row that had it, where it fades out.
    row: Option<SharedString>,
    hovering: bool,
    focused: Option<SharedString>,
}

impl Highlight {
    fn activate(&mut self, row: SharedString) {
        self.on = true;
        self.row = Some(row);
    }

    fn enter(&mut self, row: SharedString) {
        self.hovering = true;
        self.activate(row);
    }

    /// The pointer left the tree. The highlight goes back to the focused row.
    fn leave(&mut self) {
        self.hovering = false;
        match self.focused.clone() {
            Some(row) => self.activate(row),
            None => self.on = false,
        }
    }

    fn focus(&mut self, row: Option<SharedString>) {
        if self.focused == row {
            return;
        }
        self.focused.clone_from(&row);
        match row {
            Some(row) => self.activate(row),
            None => self.on = self.hovering,
        }
    }
}

/// What a tree keeps between frames.
struct State {
    value: Option<SharedString>,
    expanded: Vec<SharedString>,
    /// The row that Tab goes to: the last one that had the focus.
    stop: Option<SharedString>,
    /// The focused row that was last scrolled into view.
    revealed: Option<SharedString>,
    highlight: Highlight,
    scroll: ScrollHandle,
    /// The rows of the last frame.
    order: Vec<SharedString>,
    /// Those that were drawn.
    drawn: HashSet<SharedString>,
    /// Some of them are on their way out of view.
    leaving: bool,
    handles: HashMap<SharedString, FocusHandle>,
}

impl State {
    fn handle(&mut self, row: &SharedString, cx: &mut App) -> FocusHandle {
        let handle = self.handles.entry(row.clone());
        handle.or_insert_with(|| cx.focus_handle()).clone()
    }

    /// Takes in the rows of this frame. If they are others than in the last one, returns where those
    /// were.
    fn update(&mut self, rows: &[Row]) -> Option<HashMap<SharedString, usize>> {
        if rows.iter().map(|row| &row.value).eq(&self.order) {
            return None;
        }
        let order = rows.iter().map(|row| row.value.clone()).collect();
        let before = std::mem::replace(&mut self.order, order);
        Some(before.into_iter().zip(0..).collect())
    }
}

/// A tree while its rows are built.
struct Tree {
    state: Entity<State>,
    rows: Vec<Row>,
    /// Where the rows were, if that has just changed.
    before: Option<HashMap<SharedString, usize>>,
    selected: Option<SharedString>,
    expanded: Vec<SharedString>,
    /// The places of the row with the focus and of the one that Tab goes to.
    focused: Option<usize>,
    stop: usize,
    indent: f32,
    controlled: (bool, bool),
    on_change: Option<OnChange>,
    on_expanded_change: Option<OnExpanded>,
}

impl Tree {
    fn select(&self, value: &SharedString, window: &mut Window, cx: &mut App) {
        if !self.controlled.0 {
            self.state.update(cx, |state, cx| {
                state.value = Some(value.clone());
                cx.notify();
            });
        }
        if let Some(handler) = &self.on_change {
            handler(value, window, cx);
        }
    }

    fn toggle(&self, folder: &SharedString, window: &mut Window, cx: &mut App) {
        let next = toggled(&self.expanded, folder);
        if !self.controlled.1 {
            self.state.update(cx, |state, cx| {
                state.expanded.clone_from(&next);
                cx.notify();
            });
        }
        if let Some(handler) = &self.on_expanded_change {
            handler(&next, window, cx);
        }
    }

    fn press(&self, at: usize, event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
        let key = event.keystroke.key.as_str();
        if !["down", "up", "home", "end", "right", "left"].contains(&key) {
            return;
        }
        cx.stop_propagation();
        match step(&self.rows, at, key) {
            // It may not have been drawn yet.
            Some(Step::Focus(to)) => {
                let value = &self.rows[to].value;
                let handle = self.state.update(cx, |state, cx| state.handle(value, cx));
                window.focus(&handle, cx);
            }
            Some(Step::Toggle) => self.toggle(&self.rows[at].value, window, cx),
            None => {}
        }
    }

    /// The rows to draw when those in `view` can be seen, and whether each belongs there. The others
    /// may be on their way out of it.
    fn drawn(&self, view: Range<usize>, last: &HashSet<SharedString>) -> Vec<(usize, bool)> {
        let count = self.rows.len();
        let view = if count <= LONG {
            0..count
        } else {
            view.start.saturating_sub(OVERSCAN)..(view.end + OVERSCAN).min(count)
        };
        let belongs = |at: usize| view.contains(&at) || at == self.stop || self.focused == Some(at);
        let rows = self.rows.iter().enumerate();
        rows.map(|(at, row)| (at, belongs(at), row))
            .filter(|(_, belongs, row)| *belongs || last.contains(&row.value))
            .map(|(at, belongs, _)| (at, belongs))
            .collect()
    }

    /// Builds the rows of a tree that stands at `bounds`.
    fn build(
        self,
        mut icons: Vec<Option<AnyElement>>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let reduced = motion::reduced_motion(cx);
        let seen = bounds.intersect(&window.content_mask().bounds);
        let place = |y: Pixels| (f32::from(y - bounds.top()) / ROW).max(0.);
        let view = place(seen.top()) as usize..place(seen.bottom()).ceil() as usize;

        let (last, on, highlighted) = self.state.update(cx, |state, _| {
            let mut last = std::mem::take(&mut state.drawn);
            if self.before.is_none() && !state.leaving {
                last.clear();
            }
            (last, state.highlight.on, state.highlight.row.clone())
        });
        let presence = presence("presence", on, FADE, FADE, window, cx);
        let spring = if reduced {
            Transition::NONE
        } else {
            motion::SPRING_LAYOUT
        };
        let glide = glide("pill", spring, window, cx);
        let this = Rc::new(self);
        let mut drawn = HashSet::new();
        let (mut lit, mut leaving) = (1., false);
        let mut rows = Vec::new();
        for (at, belongs) in this.drawn(view.clone(), &last) {
            let row = &this.rows[at];
            let element = window.with_id(row.value.clone(), |window| {
                let (opacity, offset) = settle(at, row, this.before.as_ref(), window, cx);
                let now = at as f32 + offset / ROW;
                let passing = offset != 0. && now + 1. > view.start as f32 && now < view.end as f32;
                if !belongs && !passing {
                    return None;
                }
                leaving |= !belongs;
                let highlight = presence.is_some() && highlighted.as_ref() == Some(&row.value);
                let target = highlight.then(|| {
                    lit = opacity;
                    let target = glide.target(row.value.clone());
                    target.top(px(offset)).bottom_auto().h(px(ROW))
                });
                let button = button(&this, at, icons[at].take(), window, cx);
                let (state, value) = (this.state.clone(), row.value.clone());
                let row = div()
                    .id(value.clone())
                    .absolute()
                    .top(px(at as f32 * ROW))
                    .left_0()
                    .w_full()
                    .h(px(ROW))
                    .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
                    .on_hover(move |hovered, _, cx| {
                        if *hovered {
                            state.update(cx, |state, cx| {
                                state.highlight.enter(value.clone());
                                cx.notify();
                            });
                        }
                    })
                    .children(target)
                    .child(
                        effect(button)
                            .opacity(opacity)
                            .transform(crate::Transform::new().translate(0., offset)),
                    );
                Some(row.into_any_element())
            });
            if let Some(element) = element {
                drawn.insert(row.value.clone());
                rows.push(element);
            }
        }
        this.state.update(cx, |state, _| {
            state.handles.retain(|row, _| drawn.contains(row));
            (state.drawn, state.leaving) = (drawn, leaving);
        });
        let progress = presence.map_or(0., |presence| presence.progress);
        let blur = if reduced { 0. } else { 6. * (1. - progress) };
        let pill = div().size_full().rounded_full().bg(theme.muted);
        // It is part of the row, which is dim when it is disabled.
        let pill = effect(pill).opacity(progress * lit).blur(blur);
        glide
            .fill(div().relative().size_full(), pill, rows)
            .into_any_element()
    }
}

impl RenderOnce for FileTree {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let (default_value, default_expanded) = (self.default_value, self.default_expanded);
            let controlled = (self.value.is_some(), self.expanded.is_some());
            let given = self.value.clone().flatten();
            let state = window.use_keyed_state("state", cx, |_, _| State {
                stop: given.or_else(|| default_value.clone()),
                value: default_value,
                expanded: default_expanded,
                revealed: None,
                highlight: Highlight::default(),
                scroll: ScrollHandle::new(),
                order: Vec::new(),
                drawn: HashSet::new(),
                leaving: false,
                handles: HashMap::new(),
            });
            let now = state.read(cx);
            let selected = self.value.unwrap_or_else(|| now.value.clone());
            let expanded = self.expanded.unwrap_or_else(|| now.expanded.clone());
            let scroll = now.scroll.clone();

            let (mut rows, mut icons) = (Vec::new(), Vec::new());
            let open = expanded.iter().cloned().collect();
            flatten(self.nodes, &open, 0, None, &mut rows, &mut icons);
            let height = rows.len() as f32 * ROW;
            let by_keyboard = window.last_input_was_keyboard();
            let (before, focused, stop) = state.update(cx, |state, _| {
                let mut handles = state.handles.iter();
                let focus = handles.find(|(_, handle)| handle.is_focused(window));
                let focus = focus.map(|(row, _)| row.clone());
                let place = |of: &Option<SharedString>| {
                    let of = of.as_ref()?;
                    rows.iter().position(|row| row.value == *of)
                };
                let focused = place(&focus);
                let stop = focused.or_else(|| place(&state.stop)).unwrap_or(0);
                state.stop = rows.get(stop).map(|row| row.value.clone());
                state.highlight.focus(focus.clone());
                if state.revealed != focus {
                    state.revealed = focus;
                    if let Some(at) = focused.filter(|_| by_keyboard) {
                        reveal(&state.scroll, at as f32 * ROW);
                    }
                }
                (state.update(&rows), focused, stop)
            });

            let tree = Tree {
                state: state.clone(),
                rows,
                before,
                selected,
                expanded,
                focused,
                stop,
                indent: self.indent,
                controlled,
                on_change: self.on_change,
                on_expanded_change: self.on_expanded_change,
            };
            // Which rows are in view is only known once the tree has its place.
            let content = canvas(
                move |bounds, window, cx| {
                    let mut content = tree.build(icons, bounds, window, cx);
                    let size = bounds.size.map(Into::into);
                    content.prepaint_as_root(bounds.origin, size, window, cx);
                    content
                },
                |_, mut content, window, cx| content.paint(window, cx),
            )
            .flex_none()
            .w_full()
            .h(px(height));
            let mut root = div()
                .id(id)
                .relative()
                .flex()
                .flex_col()
                .w_full()
                .min_w_0()
                .role(Role::Tree)
                .aria_label(self.aria_label)
                .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
                .on_hover(move |hovered, _, cx| {
                    if !*hovered {
                        state.update(cx, |state, cx| {
                            state.highlight.leave();
                            cx.notify();
                        });
                    }
                });
            root.style().refine(&self.style);
            let style = root.style();
            let bounded = style.size.height.is_some()
                || style.max_size.height.is_some()
                || style.flex_grow.is_some();
            root.when(bounded, |this| {
                this.overflow_y_scroll().track_scroll(&scroll)
            })
            .child(content)
        })
    }
}

/// Scrolls just far enough to show the whole row at `top`, as a browser does for what gets focus.
fn reveal(scroll: &ScrollHandle, top: f32) {
    let (at, height) = (-scroll.offset().y, scroll.bounds().size.height);
    if height > px(0.) {
        let to = at.min(px(top)).max(px(top + ROW) - height);
        scroll.set_offset(point(px(0.), -to));
    }
}

/// The opacity of a row, and how far it is below its place: it drops in when it is new to the tree
/// and springs along when rows open or close above it. One that only scrolls into view is at rest.
fn settle(
    at: usize,
    row: &Row,
    before: Option<&HashMap<SharedString, usize>>,
    window: &mut Window,
    cx: &mut App,
) -> (f32, f32) {
    let shown = if row.disabled { 0.42 } else { 1. };
    if motion::reduced_motion(cx) {
        return (shown, 0.);
    }
    let was = before.map_or(Some(at), |before| before.get(&row.value).copied());
    let (opacity, drop) = if was.is_some() {
        (shown, 0.)
    } else {
        (0., -6.)
    };
    let enter = ROW_ENTER.delay((row.position as f32 * 0.025).min(0.1));
    let opacity = animated_from("opacity", opacity, shown, enter, window, cx);
    let drop = animated_from("drop", drop, 0., enter, window, cx);
    let (from, place) = (was.unwrap_or(at) as f32 * ROW, at as f32 * ROW);
    let spring = motion::SPRING_LAYOUT_FROM_REST;
    let now = animated_from("place", from, place, spring, window, cx);
    (opacity, drop + now - place)
}

fn button(
    tree: &Rc<Tree>,
    at: usize,
    icon: Option<AnyElement>,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Stateful<gpui::Div> {
    let theme = *cx.theme();
    let reduced = motion::reduced_motion(cx);
    let row = &tree.rows[at];
    let (folder, open, disabled) = (row.folder, row.open, row.disabled);
    let selected = tree.selected.as_ref() == Some(&row.value);
    let fresh = tree
        .before
        .as_ref()
        .is_some_and(|before| !before.contains_key(&row.value));
    let focus = tree
        .state
        .update(cx, |state, cx| state.handle(&row.value, cx));
    let focus = focus.tab_stop(at == tree.stop);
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
        let from = if fresh && !reduced { 0. } else { 1. };
        let drawn = animated_from("branch", from, 1., BRANCH_DRAW, window, cx);
        div()
            .absolute()
            .top_0()
            .left(px(20. + (row.depth - 1) as f32 * tree.indent))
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
    let first = if fresh && !reduced { 0. } else { angle };
    let angle = animated_from("chevron", first, angle, turn, window, cx);
    let icon = match icon {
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
    let (keys, clicks) = (tree.clone(), tree.clone());
    pointer
        .track(div().id("row"))
        .relative()
        .flex()
        .h(px(ROW))
        .w_full()
        .items_center()
        .gap_2()
        .pl(px(12. + row.depth as f32 * tree.indent))
        .pr_3()
        .rounded_full()
        .bg(ground)
        .type_sm()
        .text_color(color)
        .when(selected, |this| this.medium())
        .role(Role::TreeItem)
        .aria_label(row.name.clone())
        .aria_level(row.depth + 1)
        .aria_position_in_set(row.position)
        .aria_size_of_set(row.siblings)
        .aria_selected(selected)
        .when(folder, |this| this.aria_expanded(open))
        .when(disabled, |this| this.aria(|node| node.set_disabled()))
        .cursor(if disabled {
            CursorStyle::OperationNotAllowed
        } else {
            CursorStyle::PointingHand
        })
        .track_focus(&focus)
        .on_key_down(move |event, window, cx| keys.press(at, event, window, cx))
        .when(!disabled, |this| {
            this.on_click(move |_, window, cx| {
                let row = &clicks.rows[at];
                clicks.select(&row.value, window, cx);
                if row.folder {
                    clicks.toggle(&row.value, window, cx);
                }
            })
        })
        .children(branch)
        .child(square().when(folder, |this| {
            this.child(lucide::CHEVRON_RIGHT.size_3p5().rotate(angle))
        }))
        .child(square().text_color(icon_color).child(icon))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(text(row.name.clone()).truncate()),
        )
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
            let fade = motion::SPRING_SWAP.from_rest();
            let opacity = animated("opacity", target, fade, window, cx);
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
                    .opacity(opacity.clamp(0., 1.))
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
mod tests;

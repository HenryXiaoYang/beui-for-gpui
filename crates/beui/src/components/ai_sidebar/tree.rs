//! The resources and what moves and new names make of them.

use gpui::SharedString;
use std::{collections::HashSet, rc::Rc};

/// The resources at the top, with all that is in them.
pub(super) type Items = Rc<[SidebarResource]>;

/// What a resource is, which decides its icon. Folders and projects can hold others.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SidebarResourceKind {
    /// Opens and closes, and shows a folder.
    Folder,
    /// Works and looks like a folder. [`AiSidebar::icon`](super::AiSidebar::icon) can tell them
    /// apart.
    Project,
    /// Can be selected, and shows a page of text.
    File,
    /// Can be selected, and shows a bookmark.
    Bookmark,
}

/// An entry of an [`AiSidebar`](super::AiSidebar), with those inside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SidebarResource {
    /// Tells it from all others, wherever they are.
    pub id: SharedString,
    /// Its name in the row, which the user can change.
    pub label: SharedString,
    /// What it is: its icon, and whether it opens or is selected when pressed.
    pub kind: SidebarResourceKind,
    /// What is inside it, in order. They only show in a folder or project that is open.
    pub children: Vec<SidebarResource>,
    /// Dims it. It then can't be opened, selected, renamed, moved or dropped into.
    pub disabled: bool,
}

impl SidebarResource {
    /// `id` must be unique in the whole tree, at every depth.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        kind: SidebarResourceKind,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind,
            children: Vec::new(),
            disabled: false,
        }
    }

    /// A folder, which opens and closes and can hold others. `id` must be unique in the whole tree.
    pub fn folder(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self::new(id, label, SidebarResourceKind::Folder)
    }

    /// A project, which works and looks like a folder. `id` must be unique in the whole tree.
    pub fn project(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self::new(id, label, SidebarResourceKind::Project)
    }

    /// A file, which is selected when pressed. `id` must be unique in the whole tree.
    pub fn file(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self::new(id, label, SidebarResourceKind::File)
    }

    /// A bookmark, which is selected when pressed. `id` must be unique in the whole tree.
    pub fn bookmark(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self::new(id, label, SidebarResourceKind::Bookmark)
    }

    /// Puts one more inside it, as [`children`](Self::children) does for several.
    pub fn child(self, child: SidebarResource) -> Self {
        self.children([child])
    }

    /// Puts these inside it.
    pub fn children(mut self, children: impl IntoIterator<Item = SidebarResource>) -> Self {
        self.children.extend(children);
        self
    }

    /// Dims it, and stops it from being opened, selected, renamed, moved or dropped into.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub(super) fn can_contain(&self) -> bool {
        use SidebarResourceKind::{Folder, Project};
        matches!(self.kind, Folder | Project)
    }

    pub(super) fn contains(&self, id: &str) -> bool {
        self.id == id || self.children.iter().any(|child| child.contains(id))
    }
}

/// Where a resource goes, from the one it is dropped on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SidebarDropPosition {
    /// Just above it, in the same list.
    Before,
    /// Into it, after everything in there. Only for folders and projects that aren't disabled.
    Inside,
    /// Just below it, in the same list.
    After,
}

/// A resource that goes to another place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SidebarResourceMove {
    /// The resource that moves.
    pub item_id: SharedString,
    /// The one it goes next to or into. `None` for the end of the list.
    pub target_id: Option<SharedString>,
    /// Where it goes from the target. Always [`SidebarDropPosition::After`] when there is none.
    pub position: SidebarDropPosition,
}

/// A resource that shows, and how deep it is.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Flat {
    /// Without its children.
    pub item: SidebarResource,
    pub depth: usize,
    pub parent: Option<SharedString>,
}

/// The rows of the tree: everything but what is in a folder that isn't `expanded`.
pub(super) fn flatten(items: &[SidebarResource], expanded: &HashSet<SharedString>) -> Vec<Flat> {
    fn add(
        items: &[SidebarResource],
        expanded: &HashSet<SharedString>,
        depth: usize,
        parent: Option<&SharedString>,
        rows: &mut Vec<Flat>,
    ) {
        for item in items {
            rows.push(Flat {
                item: SidebarResource {
                    id: item.id.clone(),
                    label: item.label.clone(),
                    kind: item.kind,
                    children: Vec::new(),
                    disabled: item.disabled,
                },
                depth,
                parent: parent.cloned(),
            });
            if expanded.contains(&item.id) {
                add(&item.children, expanded, depth + 1, Some(&item.id), rows);
            }
        }
    }
    let mut rows = Vec::new();
    add(items, expanded, 0, None, &mut rows);
    rows
}

pub(super) fn find<'a>(items: &'a [SidebarResource], id: &str) -> Option<&'a SidebarResource> {
    items.iter().find_map(|item| {
        if item.id == id {
            Some(item)
        } else {
            find(&item.children, id)
        }
    })
}

fn remove(items: &mut Vec<SidebarResource>, id: &str) -> Option<SidebarResource> {
    if let Some(at) = items.iter().position(|item| item.id == id) {
        return Some(items.remove(at));
    }
    items
        .iter_mut()
        .find_map(|item| remove(&mut item.children, id))
}

/// Gives `resource` back if there is no `target`.
fn insert(
    items: &mut Vec<SidebarResource>,
    mut resource: SidebarResource,
    target: &str,
    position: SidebarDropPosition,
) -> Option<SidebarResource> {
    if let Some(at) = items.iter().position(|item| item.id == target) {
        match position {
            SidebarDropPosition::Before => items.insert(at, resource),
            SidebarDropPosition::After => items.insert(at + 1, resource),
            SidebarDropPosition::Inside => items[at].children.push(resource),
        }
        return None;
    }
    for item in items {
        resource = insert(&mut item.children, resource, target, position)?;
    }
    Some(resource)
}

/// The tree after `step`, or `None` if that can't be done.
pub(super) fn moved(
    items: &[SidebarResource],
    step: &SidebarResourceMove,
) -> Option<Vec<SidebarResource>> {
    let source = find(items, &step.item_id).filter(|item| !item.disabled)?;
    if let Some(target) = &step.target_id {
        let target = find(items, target)?;
        let inside = step.position == SidebarDropPosition::Inside;
        if source.contains(&target.id) || inside && (target.disabled || !target.can_contain()) {
            return None;
        }
    } else if step.position == SidebarDropPosition::Inside {
        return None;
    }
    let mut items = items.to_vec();
    let resource = remove(&mut items, &step.item_id)?;
    match &step.target_id {
        Some(target) => {
            // It is there, or this would have ended above.
            insert(&mut items, resource, target, step.position);
        }
        None => items.push(resource),
    }
    Some(items)
}

/// The list that `id` is in, and the resource around that.
pub(super) fn home<'a>(
    items: &'a [SidebarResource],
    id: &str,
) -> Option<(Option<&'a SharedString>, &'a [SidebarResource])> {
    if items.iter().any(|item| item.id == id) {
        return Some((None, items));
    }
    items.iter().find_map(|item| {
        let (parent, list) = home(&item.children, id)?;
        Some((parent.or(Some(&item.id)), list))
    })
}

fn find_mut<'a>(items: &'a mut [SidebarResource], id: &str) -> Option<&'a mut SidebarResource> {
    items.iter_mut().find_map(|item| {
        if item.id == id {
            Some(item)
        } else {
            find_mut(&mut item.children, id)
        }
    })
}

/// Puts `id` back where it was `before` a move into `parent`, and leaves everything else as it is
/// `now`. `None` if it has gone elsewhere since, or its old place has gone.
pub(super) fn put_back(
    now: &[SidebarResource],
    before: &[SidebarResource],
    id: &str,
    parent: Option<&SharedString>,
) -> Option<Vec<SidebarResource>> {
    let (old, siblings) = home(before, id)?;
    if home(now, id)?.0 != parent {
        return None;
    }
    let mut items = now.to_vec();
    let resource = remove(&mut items, id)?;
    let list = match old {
        Some(old) => &mut find_mut(&mut items, old)?.children,
        None => &mut items,
    };
    // After the nearest one of those that were above it.
    let was = siblings.iter().position(|item| item.id == id)?;
    let place = |above: &SidebarResource| list.iter().position(|item| item.id == above.id);
    let at = siblings[..was].iter().rev().find_map(place);
    let at = at.map_or(0, |at| at + 1);
    list.insert(at, resource);
    Some(items)
}

pub(super) fn renamed(
    items: &[SidebarResource],
    id: &str,
    label: &SharedString,
) -> Vec<SidebarResource> {
    let mut items = items.to_vec();
    if let Some(item) = find_mut(&mut items, id) {
        item.label = label.clone();
    }
    items
}

#[cfg(test)]
mod tests {
    use super::*;
    use SidebarDropPosition::{After, Before, Inside};

    /// `a(b c(d)) e f()`, where `f` is an empty folder and `e` a file.
    fn tree() -> Vec<SidebarResource> {
        let folder = |id: &'static str| SidebarResource::folder(id, id);
        let file = |id: &'static str| SidebarResource::file(id, id);
        let c = folder("c").children([file("d")]);
        vec![folder("a").children([file("b"), c]), file("e"), folder("f")]
    }

    fn written(items: &[SidebarResource]) -> String {
        let item = |item: &SidebarResource| {
            if item.can_contain() {
                format!("{}({})", item.label, written(&item.children))
            } else {
                item.label.to_string()
            }
        };
        items.iter().map(item).collect::<Vec<_>>().join(" ")
    }

    fn after(
        item: &'static str,
        target: Option<&'static str>,
        position: SidebarDropPosition,
    ) -> String {
        let step = SidebarResourceMove {
            item_id: item.into(),
            target_id: target.map(Into::into),
            position,
        };
        moved(&tree(), &step).map_or("no".into(), |items| written(&items))
    }

    #[test]
    fn resources_go_where_they_are_dropped() {
        assert_eq!(after("e", Some("b"), Before), "a(e b c(d)) f()");
        assert_eq!(after("d", Some("c"), After), "a(b c() d) e f()");
        assert_eq!(after("c", Some("f"), Inside), "a(b) e f(c(d))");
        assert_eq!(after("b", None, After), "a(c(d)) e f() b");
        assert_eq!(after("a", Some("f"), After), "e f() a(b c(d))");
    }

    #[test]
    fn some_moves_make_no_sense() {
        // Into itself, into what it holds, into a file, and from or to nowhere.
        assert_eq!(after("a", Some("a"), Inside), "no");
        assert_eq!(after("a", Some("d"), Before), "no");
        assert_eq!(after("b", Some("e"), Inside), "no");
        assert_eq!(after("b", Some("gone"), After), "no");
        assert_eq!(after("gone", Some("e"), After), "no");
        assert_eq!(after("b", None, Inside), "no");
        let mut items = tree();
        items[1].disabled = true;
        items[2].disabled = true;
        let step = |item: &'static str, target: &'static str, position| SidebarResourceMove {
            item_id: item.into(),
            target_id: Some(target.into()),
            position,
        };
        assert!(moved(&items, &step("e", "a", After)).is_none());
        assert!(moved(&items, &step("b", "f", Inside)).is_none());
        assert!(moved(&items, &step("b", "f", After)).is_some());
    }

    #[test]
    fn a_move_is_taken_back_without_what_came_after_it() {
        let step = SidebarResourceMove {
            item_id: "c".into(),
            target_id: Some("f".into()),
            position: Inside,
        };
        let back = |now: &[SidebarResource]| {
            put_back(now, &tree(), "c", Some(&"f".into())).map(|items| written(&items))
        };
        let after = moved(&tree(), &step).unwrap();
        assert_eq!(back(&after).unwrap(), "a(b c(d)) e f()");
        // Names, and what was added next to it and taken out of it, stay.
        let mut now = renamed(&after, "c", &"C".into());
        now[0].children.push(SidebarResource::file("new", "new"));
        now[2].children[0].children.clear();
        assert_eq!(back(&now).unwrap(), "a(b C() new) e f()");
        // The one above it is gone.
        remove(&mut now, "b");
        assert_eq!(back(&now).unwrap(), "a(C() new) e f()");
        // Its old folder is gone, someone else moved it, or it is gone itself.
        let mut gone = after.clone();
        remove(&mut gone, "a");
        assert_eq!(back(&gone), None);
        assert_eq!(back(&tree()), None);
        remove(&mut now, "c");
        assert_eq!(back(&now), None);
    }

    #[test]
    fn rows_are_those_in_open_folders() {
        let rows = |expanded: &[&'static str]| {
            let expanded = expanded.iter().map(|id| (*id).into()).collect();
            let rows = flatten(&tree(), &expanded).into_iter();
            let row = |row: Flat| format!("{}{}", row.item.id, row.depth);
            rows.map(row).collect::<Vec<_>>().join(" ")
        };
        assert_eq!(rows(&[]), "a0 e0 f0");
        assert_eq!(rows(&["a"]), "a0 b1 c1 e0 f0");
        // An open folder in a closed one stays out of sight.
        assert_eq!(rows(&["c", "f"]), "a0 e0 f0");
        assert_eq!(rows(&["a", "c"]), "a0 b1 c1 d2 e0 f0");
    }

    #[test]
    fn a_new_name_reaches_any_depth() {
        assert_eq!(
            written(&renamed(&tree(), "d", &"x".into())),
            "a(b c(x)) e f()"
        );
    }
}

//! What goes in a list, and what is left of it for a query.

use crate::prelude::*;
use smallvec::SmallVec;
use std::rc::Rc;

pub(crate) type OnSelect = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type Content = Box<dyn FnOnce(&mut Window, &mut App) -> AnyElement>;
pub(crate) type Filter = Rc<dyn Fn(&str, &str, &[&str]) -> bool>;

/// Anything that goes in the list: an option, a group, a label or a separator.
pub struct ListEntry(pub(crate) Part);

pub(crate) enum Part {
    Item(ListItem),
    Label(ListLabel),
    Separator(ListSeparator),
    Group(Vec<Part>),
}

/// An option. `Styled` applies to its row.
pub struct ListItem {
    pub(crate) value: SharedString,
    pub(crate) label: Option<SharedString>,
    keywords: Vec<SharedString>,
    pub(crate) disabled: bool,
    pub(crate) on_select: Option<OnSelect>,
    pub(crate) content: Option<Content>,
    pub(crate) style: Option<Box<StyleRefinement>>,
}

impl ListItem {
    /// `value` is what gets selected, and has to be unique in the list.
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: None,
            keywords: Vec::new(),
            disabled: false,
            on_select: None,
            content: None,
            style: None,
        }
    }

    /// The text of the row, of the search and of the field once it is selected. The value by
    /// default.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Draws the row's content instead of the label. Only called for rows in or near view, so a
    /// long list costs little.
    pub fn content<E: IntoElement>(
        mut self,
        content: impl FnOnce(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Some(Box::new(|window, cx| {
            content(window, cx).into_any_element()
        }));
        self
    }

    /// Other words that find this option.
    pub fn keywords<K: Into<SharedString>>(
        mut self,
        keywords: impl IntoIterator<Item = K>,
    ) -> Self {
        self.keywords = keywords.into_iter().map(Into::into).collect();
        self
    }

    /// Dims the option. The pointer and the keyboard pass over it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Called with the option's value when it is picked, before the selection changes.
    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    pub(crate) fn text(&self) -> &SharedString {
        self.label.as_ref().unwrap_or(&self.value)
    }

    fn matches(&self, query: &str, filter: &Filter) -> bool {
        let words: SmallVec<[&str; 8]> = std::iter::once(self.text())
            .chain(&self.keywords)
            .map(|word| word.as_ref())
            .collect();
        filter(&self.value, query, &words)
    }
}

impl Styled for ListItem {
    fn style(&mut self) -> &mut StyleRefinement {
        self.style.get_or_insert_default()
    }
}

/// Entries that belong together, and that are hidden together when none of their options match.
/// The group's label comes first, wherever it was added.
#[derive(Default)]
pub struct ListGroup(Vec<Part>);

impl ListGroup {
    /// An empty group.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds an option, a label or a separator.
    pub fn entry(self, entry: impl Into<ListEntry>) -> Self {
        self.entries([entry])
    }

    /// Adds many entries after those that are there.
    pub fn entries(mut self, entries: impl IntoIterator<Item = impl Into<ListEntry>>) -> Self {
        self.0
            .extend(entries.into_iter().map(|entry| entry.into().0));
        self
    }
}

/// A heading over some options.
pub struct ListLabel {
    pub(crate) text: SharedString,
    pub(crate) style: Box<StyleRefinement>,
}

impl ListLabel {
    /// The words of the heading.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            style: Box::default(),
        }
    }
}

impl Styled for ListLabel {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// A line between options.
#[derive(Default)]
pub struct ListSeparator(pub(crate) Box<StyleRefinement>);

impl ListSeparator {
    /// A line in the color of borders.
    pub fn new() -> Self {
        Self::default()
    }
}

impl Styled for ListSeparator {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.0
    }
}

impl From<ListItem> for ListEntry {
    fn from(item: ListItem) -> Self {
        Self(Part::Item(item))
    }
}

impl From<ListLabel> for ListEntry {
    fn from(label: ListLabel) -> Self {
        Self(Part::Label(label))
    }
}

impl From<ListSeparator> for ListEntry {
    fn from(separator: ListSeparator) -> Self {
        Self(Part::Separator(separator))
    }
}

impl From<ListGroup> for ListEntry {
    fn from(group: ListGroup) -> Self {
        Self(Part::Group(group.0))
    }
}

/// The label of the option with this value.
pub(crate) fn label_of(parts: &[Part], value: &str) -> Option<SharedString> {
    parts.iter().find_map(|part| match part {
        Part::Item(item) => (item.value == value).then(|| item.text().clone()),
        Part::Group(parts) => label_of(parts, value),
        _ => None,
    })
}

/// beUI's fuzzy match: the characters of the query appear in order in the value or the keywords,
/// of which the first is the label.
pub(crate) fn fuzzy(value: &str, query: &str, keywords: &[&str]) -> bool {
    let mut needle = query.trim().chars().flat_map(char::to_lowercase).peekable();
    let words = std::iter::once(value).chain(keywords.iter().copied());
    let text = words.flat_map(|word| std::iter::once(' ').chain(word.chars()));
    for c in text.flat_map(char::to_lowercase) {
        needle.next_if_eq(&c);
        if needle.peek().is_none() {
            return true;
        }
    }
    needle.peek().is_none()
}

/// A line of the list. All but the options are told apart by their place in the whole list, which
/// stays when a query hides others.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Key {
    Item(SharedString),
    Other(usize),
}

pub(crate) enum Line {
    Item(ListItem),
    Label(ListLabel),
    Separator(ListSeparator),
    /// The space above and below a group's content.
    Pad,
    /// What is there instead of options.
    Empty(SharedString),
}

/// The part of a list that a query leaves.
#[derive(Default)]
pub(crate) struct Shown {
    pub lines: Vec<(Key, Line)>,
    /// The options that can be active.
    pub enabled: Vec<(SharedString, Option<OnSelect>)>,
    /// How many options match.
    pub count: usize,
    place: usize,
}

impl Shown {
    pub(crate) fn new(parts: Vec<Part>, query: &str, filter: &Filter, empty: SharedString) -> Self {
        let mut shown = Self::default();
        shown.add(parts, query, filter);
        if shown.count == 0 {
            shown.push(Line::Empty(empty));
        }
        shown
    }

    fn push(&mut self, line: Line) {
        self.place += 1;
        let key = match &line {
            Line::Item(item) => Key::Item(item.value.clone()),
            _ => Key::Other(self.place),
        };
        self.lines.push((key, line));
    }

    fn add(&mut self, parts: Vec<Part>, query: &str, filter: &Filter) {
        // A filter of the caller's may refuse an empty query, which still hides nothing.
        let blank = query.trim().is_empty();
        for part in parts {
            match part {
                Part::Item(item) => {
                    let matches = item.matches(query, filter);
                    self.count += usize::from(matches);
                    if matches && !item.disabled {
                        self.enabled
                            .push((item.value.clone(), item.on_select.clone()));
                    }
                    if matches || blank {
                        self.push(Line::Item(item));
                    } else {
                        self.place += 1;
                    }
                }
                Part::Label(label) => self.push(Line::Label(label)),
                Part::Separator(separator) => self.push(Line::Separator(separator)),
                Part::Group(mut parts) => {
                    let (lines, count) = (self.lines.len(), self.count);
                    // The browser puts a `<legend>` above everything else in its `<fieldset>`.
                    if let Some(at) = parts.iter().position(|part| matches!(part, Part::Label(_)))
                        && let Part::Label(label) = parts.remove(at)
                    {
                        self.push(Line::Label(label));
                    }
                    self.push(Line::Pad);
                    self.add(parts, query, filter);
                    self.push(Line::Pad);
                    if self.count == count {
                        self.lines.truncate(lines);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_letters_in_order() {
        let words = ["Design studio", "12 projects", "Recent"];
        for query in ["", "  ", "STUDIO", "dsgn", "design studio", " io12", "sr"] {
            assert!(fuzzy("studio", query, &words), "{query}");
        }
        for query in ["studioz", "tnecer!", "x"] {
            assert!(!fuzzy("studio", query, &words), "{query}");
        }
        assert!(fuzzy("a", "éC", &["Éclair"]));
        assert!(fuzzy("", "", &[]));
        assert!(!fuzzy("", "a", &[]));
    }

    fn list() -> Vec<Part> {
        let group = |label: &'static str, items: Vec<ListItem>| {
            ListGroup::new()
                .entry(ListSeparator::new())
                .entry(ListLabel::new(label))
                .entries(items)
        };
        [
            ListEntry::from(ListItem::new("none").label("Nothing")),
            group(
                "Fruit",
                vec![
                    ListItem::new("apple").keywords(["gala"]),
                    ListItem::new("pear").disabled(true),
                ],
            )
            .into(),
            group("Tools", vec![ListItem::new("saw")]).into(),
            group("Bare", vec![]).into(),
        ]
        .into_iter()
        .map(|entry| entry.0)
        .collect()
    }

    fn shown(query: &str, filter: Filter) -> (String, Vec<SharedString>, usize) {
        let shown = Shown::new(list(), query, &filter, "Nope".into());
        let lines = shown.lines.iter().map(|(_, line)| match line {
            Line::Item(item) => item.value.to_string(),
            Line::Label(label) => label.text.to_uppercase(),
            Line::Separator(_) => "-".into(),
            Line::Pad => ".".into(),
            Line::Empty(text) => format!("({text})"),
        });
        let lines = lines.collect::<Vec<_>>().join(" ");
        let enabled = shown.enabled.into_iter().map(|(value, _)| value).collect();
        (lines, enabled, shown.count)
    }

    #[test]
    fn a_query_hides_options_and_groups_left_without_any() {
        let filter: Filter = Rc::new(fuzzy);
        let (lines, enabled, count) = shown("", filter.clone());
        assert_eq!(lines, "none FRUIT . - apple pear . TOOLS . - saw .");
        assert_eq!((enabled.len(), count), (3, 4), "a disabled one is counted");
        let (lines, enabled, _) = shown("GAL", filter.clone());
        assert_eq!(lines, "FRUIT . - apple .");
        assert_eq!(enabled, ["apple"]);
        let (lines, enabled, _) = shown("pear", filter.clone());
        assert_eq!(lines, "FRUIT . - pear .");
        assert!(enabled.is_empty());
        assert_eq!(shown("zebra", filter).0, "(Nope)");
    }

    #[test]
    fn a_filter_of_the_callers_decides() {
        let exact: Filter = Rc::new(|value, query, _| value == query);
        assert_eq!(shown("saw", exact.clone()).0, "TOOLS . - saw .");
        // It matches nothing, but an empty query hides no option outside a group.
        assert_eq!(shown("", exact), ("none (Nope)".into(), vec![], 0));
    }

    #[test]
    fn lines_keep_their_keys() {
        let filter: Filter = Rc::new(fuzzy);
        let all = Shown::new(list(), "", &filter, "".into());
        let some = Shown::new(list(), "saw", &filter, "".into());
        assert_eq!(all.lines[7].0, some.lines[0].0, "the label of the tools");
        assert_eq!(label_of(&list(), "none").as_deref(), Some("Nothing"));
        assert_eq!(label_of(&list(), "saw").as_deref(), Some("saw"));
        assert_eq!(label_of(&list(), "gone"), None);
    }
}

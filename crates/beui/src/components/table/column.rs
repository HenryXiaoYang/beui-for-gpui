use super::collate;
use gpui::{AnyElement, App, DefiniteLength, IntoElement, Pixels, SharedString, TextAlign, Window};
use std::{cmp::Ordering, rc::Rc};

type Cell<T> = Box<dyn Fn(&T, &mut Window, &mut App) -> AnyElement>;
type Text<T> = Box<dyn Fn(&T) -> SharedString>;
type Value<T> = Box<dyn Fn(&T) -> SortValue>;
type Header = Box<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// One column of a [`Table`](super::Table): what its header says, how wide it is, and what it
/// shows of each row.
///
/// ```
/// # use beui::{prelude::*, table::TableColumn};
/// # struct Person { name: SharedString, mrr: u32 }
/// let name = TableColumn::new("name", "Name")
///     .text(|person: &Person| person.name.clone())
///     .sortable(true);
/// let mrr = TableColumn::new("mrr", "MRR")
///     .width(px(110.))
///     .cell(|person: &Person, _, _| text(format!("${}", person.mrr)).tabular())
///     .sort_by(|person| person.mrr)
///     .sortable(true);
/// ```
pub struct TableColumn<T> {
    pub(super) key: SharedString,
    pub(super) title: SharedString,
    pub(super) header: Option<Header>,
    pub(super) sortable: bool,
    pub(super) align: TextAlign,
    pub(super) width: Option<DefiniteLength>,
    pub(super) text: Option<Text<T>>,
    pub(super) cell: Option<Cell<T>>,
    pub(super) editable: bool,
    pub(super) sort_value: Option<Value<T>>,
}

impl<T: 'static> TableColumn<T> {
    /// `key` names the column in callbacks and must be unique in the table.
    pub fn new(key: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            header: None,
            sortable: false,
            align: TextAlign::Left,
            width: None,
            text: None,
            cell: None,
            editable: false,
            sort_value: None,
        }
    }

    /// What the column says about a row. It is cut with an ellipsis when it doesn't fit, sorts
    /// the column unless [`sort_by`](Self::sort_by) does, and is what an editable cell edits.
    pub fn text<S: Into<SharedString>>(mut self, text: impl Fn(&T) -> S + 'static) -> Self {
        self.text = Some(Box::new(move |row| text(row).into()));
        self
    }

    /// Draws the cells, instead of [`text`](Self::text), which still names them for a screen reader.
    /// Without it, only the texts in them that have an [`id`](crate::text::Text::id) are read.
    ///
    /// A menu for a right click goes here too: rows have none, so put a
    /// `context_menu::ContextMenu` into the cells that should open one.
    pub fn cell<E: IntoElement>(
        mut self,
        cell: impl Fn(&T, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.cell = Some(Box::new(move |row, window, cx| {
            cell(row, window, cx).into_any_element()
        }));
        self
    }

    /// Draws the header, instead of the title. Ignored where
    /// [`Table::on_column_rename`](super::Table::on_column_rename) turns the title into a field.
    pub fn header<E: IntoElement>(
        mut self,
        header: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.header = Some(Box::new(move |window, cx| {
            header(window, cx).into_any_element()
        }));
        self
    }

    /// Lets a click on the header sort by this column, from what [`sort_by`](Self::sort_by) or else
    /// [`text`](Self::text) returns. Without either the rows stay where they are.
    pub fn sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }

    /// The value to sort by. Numbers sort by size, and before text. Text sorts as a reader expects,
    /// so that É is next to E.
    pub fn sort_by<V: Into<SortValue>>(mut self, value: impl Fn(&T) -> V + 'static) -> Self {
        self.sort_value = Some(Box::new(move |row| value(row).into()));
        self
    }

    /// A width such as `px(160.)` or `relative(0.2)` of the table. Without one the column is as
    /// wide as what it shows, and takes a share of the space that is left.
    pub fn width(mut self, width: impl Into<DefiniteLength>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Where the title and the cells are, left by default. An [`editable`](Self::editable) cell
    /// can't go right, and a title that can be renamed stays left.
    pub fn align(mut self, align: TextAlign) -> Self {
        self.align = align;
        self
    }

    /// Shows the text in a field for [`Table::on_cell_edit`](super::Table::on_cell_edit). Ignored
    /// when the column has a [`cell`](Self::cell).
    pub fn editable(mut self, editable: bool) -> Self {
        self.editable = editable;
        self
    }

    pub(super) fn is_field(&self) -> bool {
        self.editable && self.cell.is_none()
    }

    pub(super) fn sort_key(&self, row: &T) -> SortKey {
        match (&self.sort_value, &self.text) {
            (Some(value), _) => value(row).into(),
            (_, Some(text)) => SortValue::from(text(row)).into(),
            _ => SortKey::Number(0.),
        }
    }
}

/// What a column sorts by.
#[derive(Clone, Debug, PartialEq)]
pub enum SortValue {
    /// Sorts by size, and before any text. Rust's number types turn into it with `into()`.
    Number(f64),
    /// Sorts as a reader expects, whatever the case and accents. Strings turn into it with
    /// `into()`.
    Text(SharedString),
}

macro_rules! numbers {
    ($($number:ty)*) => {
        $(impl From<$number> for SortValue {
            fn from(value: $number) -> Self {
                Self::Number(value as f64)
            }
        })*
    };
}
numbers!(f32 f64 i8 i16 i32 i64 isize u8 u16 u32 u64 usize);

macro_rules! texts {
    ($($text:ty)*) => {
        $(impl From<$text> for SortValue {
            fn from(value: $text) -> Self {
                Self::Text(value.into())
            }
        })*
    };
}
texts!(&'static str String SharedString);

/// What rows are sorted by, worked out once for each.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum SortKey {
    Number(f64),
    Text(String),
}

impl From<SortValue> for SortKey {
    fn from(value: SortValue) -> Self {
        match value {
            // There is one way to be no number, behind all others, and one zero.
            SortValue::Number(number) if number.is_nan() => Self::Number(f64::NAN),
            SortValue::Number(number) => Self::Number(number + 0.),
            SortValue::Text(text) => Self::Text(collate::key(&text)),
        }
    }
}

impl SortKey {
    pub fn compare(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Number(a), Self::Number(b)) => a.total_cmp(b),
            (Self::Text(a), Self::Text(b)) => a.cmp(b),
            // Such as "n/a" where a number is missing.
            (Self::Number(_), Self::Text(_)) => Ordering::Less,
            (Self::Text(_), Self::Number(_)) => Ordering::Greater,
        }
    }
}

/// How wide a column wants to be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Want {
    /// Exactly this, whatever it shows.
    Fixed(f32),
    /// At least as wide as its content, with a share of the rest in proportion to it.
    Content(f32),
}

/// The left edge of each column and the right edge of the last, in a table of at least `room`.
pub(super) fn edges(start: f32, wants: &[Want], room: f32) -> Vec<f32> {
    let (mut fixed, mut content) = (start, 0.);
    for want in wants {
        match want {
            Want::Fixed(width) => fixed += width,
            Want::Content(width) => content += width,
        }
    }
    let grow = if content > 0. {
        ((room - fixed) / content).max(1.)
    } else {
        1.
    };
    let mut at = start;
    let mut edges = vec![at];
    for want in wants {
        at += match want {
            Want::Fixed(width) => *width,
            Want::Content(width) => width * grow,
        };
        edges.push(at);
    }
    edges
}

/// The columns, as positions in `keys`, in the order the user gave them. A column that `order`
/// doesn't know goes behind the one it follows in `keys`.
pub(super) fn arrange(keys: &[SharedString], order: &[SharedString]) -> Vec<usize> {
    let mut arranged: Vec<usize> = Vec::with_capacity(keys.len());
    for key in order {
        if let Some(column) = keys.iter().position(|k| k == key)
            && !arranged.contains(&column)
        {
            arranged.push(column);
        }
    }
    for column in 0..keys.len() {
        if arranged.contains(&column) {
            continue;
        }
        let at = match column.checked_sub(1) {
            None => 0,
            Some(before) => arranged
                .iter()
                .position(|c| *c == before)
                .map_or(arranged.len(), |at| at + 1),
        };
        arranged.insert(at, column);
    }
    arranged
}

/// `keys` with `key` moved in front of what is at `to`, which may be the end.
pub(super) fn moved(keys: &[SharedString], key: &SharedString, to: usize) -> Vec<SharedString> {
    let Some(from) = keys.iter().position(|k| k == key) else {
        return keys.to_vec();
    };
    let mut keys = keys.to_vec();
    let key = keys.remove(from);
    let to = if from < to { to - 1 } else { to };
    keys.insert(to.min(keys.len()), key);
    keys
}

/// Where a column dropped at `x` goes: in front of the first one whose middle is to the right.
pub(super) fn drop_index(edges: &[f32], x: f32) -> usize {
    edges
        .windows(2)
        .position(|edge| x < (edge[0] + edge[1]) / 2.)
        .unwrap_or(edges.len().saturating_sub(1))
}

/// Widths that the user set, by column key.
pub(super) type Widths = Rc<[(SharedString, Pixels)]>;

pub(super) fn width_of(widths: &[(SharedString, Pixels)], key: &str) -> Option<Pixels> {
    widths
        .iter()
        .find(|(k, _)| k.as_ref() == key)
        .map(|(_, width)| *width)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(keys: &str) -> Vec<SharedString> {
        keys.split(' ').map(|key| key.to_string().into()).collect()
    }

    #[test]
    fn columns_share_what_is_left_by_their_content() {
        let wants = [Want::Content(100.), Want::Content(200.), Want::Fixed(120.)];
        assert_eq!(edges(48., &wants, 768.), [48., 248., 648., 768.]);
        // Too narrow: nothing shrinks, the table scrolls.
        assert_eq!(edges(0., &wants, 200.), [0., 100., 300., 420.]);
        // Without a flexible column the rest stays empty.
        assert_eq!(edges(0., &wants[2..], 500.), [0., 120.]);
        assert_eq!(edges(0., &[], 500.), [0.]);
    }

    #[test]
    fn new_columns_land_behind_their_neighbour() {
        let order = keys("c a b");
        assert_eq!(arrange(&keys("a b c"), &order), [2, 0, 1]);
        // x was put behind a, and y in front of everything.
        assert_eq!(arrange(&keys("y a x b c"), &order), [0, 4, 1, 2, 3]);
        assert_eq!(arrange(&keys("a c"), &order), [1, 0]);
        assert_eq!(arrange(&keys("a b"), &[]), [0, 1]);
        assert_eq!(arrange(&keys("a b"), &keys("b b a")), [1, 0]);
    }

    #[test]
    fn dropping_a_column() {
        let order = keys("a b c");
        assert_eq!(moved(&order, &"a".into(), 3), keys("b c a"));
        assert_eq!(moved(&order, &"a".into(), 1), order);
        assert_eq!(moved(&order, &"c".into(), 0), keys("c a b"));
        assert_eq!(moved(&order, &"gone".into(), 0), order);
        let edges = [48., 148., 248., 348.];
        let drops = [0., 97., 98., 300., 900.].map(|x| drop_index(&edges, x));
        assert_eq!(drops, [0, 0, 1, 3, 3]);
        assert_eq!(drop_index(&[], 5.), 0);
    }

    #[test]
    fn values_compare() {
        let key = |value: SortValue| SortKey::from(value);
        let (two, ten) = (key(2.into()), key(10.into()));
        assert_eq!(two.compare(&ten), Ordering::Less);
        assert_eq!(key("10".into()).compare(&key("2".into())), Ordering::Less);
        assert_eq!(ten.compare(&key("-".into())), Ordering::Less);
        // 0 / 0 has the other sign on Intel's processors.
        for nothing in [f64::NAN, -f64::NAN] {
            assert_eq!(key(nothing.into()).compare(&ten), Ordering::Greater);
        }
        assert_eq!(key((-0.).into()).compare(&key(0.into())), Ordering::Equal);
    }
}

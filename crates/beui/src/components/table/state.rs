use super::{
    Table, TableSort,
    column::{TableColumn, Widths},
};
use gpui::{App, FocusHandle, Pixels, Point, ScrollHandle, SharedString, point, px};
use std::{collections::HashSet, rc::Rc};

/// The id of a row and where it is shown.
pub(super) type Shown = (SharedString, usize);

/// What a table keeps between frames.
pub(super) struct State<T> {
    rows: Rc<[T]>,
    /// The id of each row, in the order of the data.
    pub ids: Rc<[SharedString]>,
    /// The rows in the order they are shown, as positions in the data.
    pub order: Rc<[usize]>,
    ordered_by: Option<TableSort>,

    pub sort: Option<TableSort>,
    pub selected: Rc<[SharedString]>,
    pub widths: Widths,
    pub columns: Rc<[SharedString]>,

    pub selection: Selection,
    pub scroll: ScrollHandle,
    /// Where it was scrolled to in the last frame.
    pub scrolled: Point<Pixels>,
    /// The end was reported and nothing has loaded since.
    pub end_reached: bool,
    loading: bool,
    /// What can take focus in each row that was drawn.
    pub focusable: Vec<(Shown, FocusHandle)>,
    /// The id of the row that was last scrolled into view because it has the focus.
    pub revealed: Option<SharedString>,

    /// The left edge of each column and the right edge of the last, in window coordinates.
    pub edges: Vec<f32>,
    /// The column that is being dragged, and where it would go.
    pub dragged: Option<(SharedString, Option<usize>)>,
    pub resizing: Option<Resize>,
    pub row: Hovered<Shown>,
    pub column: Hovered<SharedString>,
    /// The open menu of the hovered row or column, and its corner in the window.
    pub menu: Option<(MenuOf, Point<Pixels>)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MenuOf {
    Row,
    Column,
}

pub(super) struct Resize {
    pub key: SharedString,
    /// Its width as the drag started.
    pub from: Pixels,
    pub widths: Vec<(SharedString, Pixels)>,
}

/// The rows of a selection, and how they relate to those of the table.
#[derive(Default)]
pub(super) struct Selection {
    list: Option<Rc<[SharedString]>>,
    ids: Option<Rc<[SharedString]>>,
    set: HashSet<SharedString>,
    pub all: bool,
    pub some: bool,
}

impl Selection {
    fn sync(&mut self, list: &Rc<[SharedString]>, ids: &Rc<[SharedString]>) {
        let same = |a: &Option<Rc<[SharedString]>>, b| a.as_ref().is_some_and(|a| Rc::ptr_eq(a, b));
        let same_list = same(&self.list, list);
        if same_list && same(&self.ids, ids) {
            return;
        }
        if !same_list {
            self.set = list.iter().cloned().collect();
        }
        self.some = ids.iter().any(|id| self.set.contains(id));
        self.all = self.some && ids.iter().all(|id| self.set.contains(id));
        (self.list, self.ids) = (Some(list.clone()), Some(ids.clone()));
    }

    pub fn contains(&self, id: &SharedString) -> bool {
        self.set.contains(id)
    }

    /// The selection with `id` added, or taken out if it is in there.
    pub fn toggled(&self, id: &SharedString) -> Rc<[SharedString]> {
        let list = self.list.iter().flat_map(|list| list.iter());
        if self.contains(id) {
            list.filter(|other| *other != id).cloned().collect()
        } else {
            list.chain([id]).cloned().collect()
        }
    }

    /// The selection with every row of the table, or none of them if all are in there. Rows that
    /// the table doesn't have right now stay selected.
    pub fn all_toggled(&self, shown: impl Iterator<Item = SharedString>) -> Rc<[SharedString]> {
        let list = self.list.iter().flat_map(|list| list.iter()).cloned();
        if self.all {
            let shown: HashSet<_> = shown.collect();
            list.filter(|id| !shown.contains(id)).collect()
        } else {
            list.chain(shown.filter(|id| !self.contains(id))).collect()
        }
    }
}

/// How long something stays active after the pointer left it, so that the pointer can cross the
/// gap to its handle.
const LINGER: f64 = 0.1;

/// The row or column that shows its handle.
pub(super) struct Hovered<K> {
    pub active: Option<K>,
    until: Option<f64>,
}

impl<K> Default for Hovered<K> {
    fn default() -> Self {
        Self {
            active: None,
            until: None,
        }
    }
}

impl<K: Clone + PartialEq> Hovered<K> {
    /// `over` is what the pointer is over now, and `held` keeps the active one. Returns whether it
    /// has to be asked again soon.
    pub fn update(&mut self, over: Option<K>, held: bool, now: f64) -> bool {
        if held && self.active.is_some() {
            self.until = None;
        } else if over.is_some() {
            (self.active, self.until) = (over, None);
        } else if self.active.is_some() {
            let until = *self.until.get_or_insert(now + LINGER);
            // The clock's steps are not exact in binary.
            if now >= until - 1e-6 {
                *self = Self::default();
            }
        }
        self.until.is_some()
    }
}

impl<T: 'static> State<T> {
    pub fn new(table: &Table<T>) -> Self {
        Self {
            rows: Rc::new([]),
            ids: Rc::new([]),
            order: Rc::new([]),
            ordered_by: None,
            sort: table.default_sort.clone(),
            selected: table.default_selection.clone(),
            widths: table.default_widths.clone(),
            columns: table.default_order.clone(),
            selection: Selection::default(),
            scroll: ScrollHandle::new(),
            scrolled: point(px(0.), px(0.)),
            end_reached: false,
            loading: false,
            focusable: Vec::new(),
            revealed: None,
            edges: Vec::new(),
            dragged: None,
            resizing: None,
            row: Hovered::default(),
            column: Hovered::default(),
            menu: None,
        }
    }

    /// Takes in what the caller gave this time. Sorting and hashing thousands of rows is only done
    /// again when they changed.
    pub fn sync(&mut self, table: &Table<T>) {
        let new_rows = !Rc::ptr_eq(&self.rows, &table.rows);
        if new_rows {
            self.rows = table.rows.clone();
            let id = |(index, row)| match &table.row_id {
                Some(id) => id(row, index),
                None => index.to_string().into(),
            };
            let ids: Vec<SharedString> = self.rows.iter().enumerate().map(id).collect();
            if *self.ids != *ids {
                self.ids = ids.into();
                self.end_reached = false;
            }
        }
        let has = |key: &SharedString| table.columns.iter().any(|column| column.key == *key);
        let sort = table.sort.as_ref().unwrap_or(&self.sort);
        let sort = sort.as_ref().filter(|sort| has(&sort.key));
        if new_rows || self.ordered_by.as_ref() != sort {
            self.order = ordered(&self.rows, &table.columns, sort, &self.order);
            self.ordered_by = sort.cloned();
            self.row.active = self.row.active.take().and_then(|row| self.find(&row));
        }
        // What the user was busy with may be gone.
        self.dragged
            .take_if(|(key, _)| !table.reorderable || !has(key));
        self.resizing
            .take_if(|resize| !table.resizable || !has(&resize.key));
        self.column.active.take_if(|key| !has(key));
        self.menu.take_if(|(of, _)| match of {
            MenuOf::Row => self.row.active.is_none(),
            MenuOf::Column => self.column.active.is_none(),
        });
        let selected = table.selection.as_ref().unwrap_or(&self.selected);
        self.selection.sync(selected, &self.ids);
        if self.loading && !table.loading {
            self.end_reached = false;
        }
        self.loading = table.loading;
    }

    pub fn sorted_by(&self) -> Option<&TableSort> {
        self.ordered_by.as_ref()
    }

    /// Where a row is shown by now, unless it is gone.
    pub fn find(&self, (id, at): &Shown) -> Option<Shown> {
        let is = |row: &usize| self.ids[*row] == *id;
        let at = match self.order.get(*at) {
            Some(row) if is(row) => *at,
            _ => self.order.iter().position(is)?,
        };
        Some((id.clone(), at))
    }

    pub fn shown_ids(&self) -> impl Iterator<Item = SharedString> + '_ {
        self.order.iter().map(|row| self.ids[*row].clone())
    }
}

/// The rows sorted, as positions in the data. `before` is how they were, which is nearly right after
/// most changes and then takes one pass instead of a sort.
fn ordered<T: 'static>(
    rows: &[T],
    columns: &[TableColumn<T>],
    sort: Option<&TableSort>,
    before: &[usize],
) -> Rc<[usize]> {
    let column = sort.and_then(|sort| Some((sort, columns.iter().find(|c| c.key == sort.key)?)));
    let Some((sort, column)) = column else {
        return (0..rows.len()).collect();
    };
    let keys: Vec<_> = rows.iter().map(|row| column.sort_key(row)).collect();
    let known = before.iter().copied().filter(|row| *row < rows.len());
    let mut order: Vec<usize> = known.chain(before.len()..rows.len()).collect();
    order.sort_by(|a, b| {
        let ascending = keys[*a].compare(&keys[*b]);
        let compared = match sort.direction {
            super::SortDirection::Ascending => ascending,
            super::SortDirection::Descending => ascending.reverse(),
        };
        // Both ways leave equal rows in the order of the data.
        compared.then(a.cmp(b))
    });
    order.into()
}

/// What an item of a row's or column's menu does.
pub(super) type Action = Rc<dyn Fn(&mut gpui::Window, &mut App)>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::table::SortDirection;

    fn ids(ids: &str) -> Rc<[SharedString]> {
        ids.split_whitespace()
            .map(|id| id.to_string().into())
            .collect()
    }

    #[test]
    fn selecting() {
        let mut selection = Selection::default();
        let rows = ids("1 2 3");
        selection.sync(&ids("2 gone"), &rows);
        assert_eq!((selection.some, selection.all), (true, false));
        assert_eq!(selection.toggled(&"2".into()), ids("gone"));
        assert_eq!(selection.toggled(&"3".into()), ids("2 gone 3"));
        let all = selection.all_toggled(rows.iter().cloned());
        assert_eq!(all, ids("2 gone 1 3"));
        selection.sync(&all, &rows);
        assert!(selection.all);
        assert_eq!(selection.all_toggled(rows.iter().cloned()), ids("gone"));
        selection.sync(&all, &ids(""));
        assert_eq!((selection.some, selection.all), (false, false));
    }

    #[test]
    fn sorting_keeps_equal_rows_in_place() {
        let rows = [("b", 1), ("a", 2), ("b", 3), ("a", 4)];
        let columns = [TableColumn::new("name", "Name").text(|row: &(&'static str, i32)| row.0)];
        let sort = |direction| TableSort {
            key: "name".into(),
            direction,
        };
        let up = sort(SortDirection::Ascending);
        let down = sort(SortDirection::Descending);
        // Whatever was there before.
        for before in [&[] as &[usize], &[1, 0], &[4, 2, 0, 1, 3, 5]] {
            let sorted = |sort| ordered(&rows, &columns, sort, before);
            assert_eq!(*sorted(Some(&up)), [1, 3, 0, 2]);
            assert_eq!(*sorted(Some(&down)), [0, 2, 1, 3]);
            assert_eq!(*sorted(None), [0, 1, 2, 3]);
        }
    }

    #[test]
    fn a_handle_lingers() {
        let mut hovered = Hovered::default();
        assert!(!hovered.update(Some(1), false, 0.));
        assert!(hovered.update(None, false, 1.));
        assert!(hovered.update(None, false, 1.09));
        assert!(!hovered.update(None, true, 1.2));
        assert!(hovered.update(None, false, 2.));
        assert!(!hovered.update(None, false, 2.1));
        assert_eq!(hovered.active, None);
    }
}

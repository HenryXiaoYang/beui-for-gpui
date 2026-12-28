//! What is inside a table's border.

use super::{
    Table, TableColumn, column,
    column::Want,
    header, labels,
    menu::{self, Handle},
    state::{Shown, State},
};
use crate::{
    checkbox::Checkbox,
    field::{Field, FieldEvent, field},
    in_sight::in_sight,
    prelude::*,
};
use gpui::{
    AvailableSpace, Bounds, Entity, Focusable as _, Role, Subscription, TextAlign, fill, relative,
};
use std::{ops::Range, rc::Rc};

/// The width of the column with the checkboxes.
pub(super) const CHECKBOXES: f32 = 48.;
/// The least a column of fields gets, which have no content of their own to go by.
const FIELDS: f32 = 120.;
/// The space at both sides of a cell.
const PADDING: f32 = 32.;

/// A table while its insides are built.
pub(super) struct Context<T: 'static> {
    pub table: Rc<Table<T>>,
    pub state: Entity<State<T>>,
    /// The columns as shown, as positions in the table's list.
    pub columns: Vec<usize>,
    /// The left edge of each column and the right edge of the last, from the table's own.
    pub edges: Vec<f32>,
    /// How wide the table is, which can be more than what is in view.
    pub width: f32,
    pub row_height: f32,
    /// Where the visible part is in the window.
    pub view: Bounds<Pixels>,
    /// How far it is scrolled.
    pub x: f32,
    pub y: f32,
}

impl<T: 'static> Context<T> {
    pub fn column(&self, index: usize) -> &TableColumn<T> {
        &self.table.columns[self.columns[index]]
    }

    /// Where the row at `index` starts, scrolled as it is.
    pub fn row_top(&self, index: usize) -> f32 {
        self.header() + index as f32 * self.row_height - self.y
    }

    /// Where the column at `index` starts in the window.
    pub fn left(&self, index: usize) -> f32 {
        f32::from(self.view.left()) - self.x + self.edges[index]
    }

    /// The header with its half of the line below.
    fn header(&self) -> f32 {
        self.row_height + 0.5
    }
}

pub(super) fn body<T: 'static>(
    mut table: Table<T>,
    state: Entity<State<T>>,
    view: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = *cx.theme();
    let empty_state = table.empty_state.take();
    let table = Rc::new(table);
    let row_height = f32::from(table.row_height);
    let height = f32::from(view.size.height);
    let count = state.read(cx).order.len();
    let skeletons = match (table.loading, count) {
        (false, _) => 0,
        (true, 0) => (height / row_height).ceil().max(1.) as usize,
        (true, _) => table.skeleton_rows,
    };
    let lines = count + skeletons;
    // The lines between the rows are half in the one above and half in the one below. The lower half
    // of the last one only counts in Chrome once beUI draws that row.
    let seen = f32::from(view.size.height - state.read(cx).scrolled.y) / row_height;
    let ends = skeletons > 0 || seen as usize + table.overscan >= lines;
    let total = row_height * (lines + 1) as f32 + if ends { 1. } else { 0.5 };

    let columns = {
        let keys: Vec<_> = table.columns.iter().map(|c| c.key.clone()).collect();
        let order = table.order.clone();
        column::arrange(
            &keys,
            &order.unwrap_or_else(|| state.read(cx).columns.clone()),
        )
    };
    let scroll = state.read(cx).scroll.clone();
    let mut y = -f32::from(scroll.offset().y);
    if lines > 0 {
        y = y.min(total - height).max(0.);
    }
    let (focused_row, reveal) = state.update(cx, |state, _| {
        let mut focusable = state.focusable.iter();
        let focused = focusable.find(|(_, focus)| focus.is_focused(window));
        let (id, row) = focused.and_then(|(row, _)| state.find(row)).unzip();
        let reveal = state.revealed != id;
        state.revealed = id;
        (row, reveal)
    });
    if let Some(row) = focused_row
        && reveal
        && window.last_input_was_keyboard()
    {
        // As a browser, which scrolls just far enough to show what Tab reaches or what is typed in.
        let top = row as f32 * row_height;
        y = y.min(top).max(top + 2. * row_height + 0.5 - height);
    }

    let mut this = Context {
        table,
        state,
        columns,
        edges: Vec::new(),
        width: 0.,
        row_height,
        view,
        x: 0.,
        y,
    };
    let (table, state) = (this.table.clone(), this.state.clone());
    // The same rows as beUI measures, whatever is in view.
    let first = (y / row_height) as usize;
    let last = ((y + height) / row_height).ceil() as usize;
    let measured = first.saturating_sub(table.overscan)..(last + table.overscan).min(count);
    let wants = wants(&this, measured, window, cx);
    let room = f32::from(view.size.width);
    let start = if table.selectable { CHECKBOXES } else { 0. };
    this.edges = column::edges(start, &wants, room);
    this.width = this.edges.last().map_or(room, |right| right.max(room));
    this.x = (-f32::from(scroll.offset().x)).clamp(0., this.width - room);

    let offset = point(px(-this.x), px(-this.y));
    if scroll.offset() != offset {
        scroll.set_offset(offset);
    }
    let scrolled = state.update(cx, |state, _| {
        let left = f32::from(view.left()) - this.x;
        state.edges = this.edges.iter().map(|edge| left + edge).collect();
        std::mem::replace(&mut state.scrolled, offset) != offset
    });
    if scrolled && !table.loading && total - y - height < row_height * 4. {
        let reached = state.update(cx, |state, _| {
            std::mem::replace(&mut state.end_reached, true)
        });
        if let Some(handler) = table.on_end_reached.clone().filter(|_| !reached) {
            window.defer(cx, move |window, cx| handler(window, cx));
        }
    }

    // One more on each side is there for Tab to go to, and so is the row that has the focus.
    let mut rows: Vec<usize> = (first.saturating_sub(1)..(last + 1).min(count)).collect();
    if let Some(row) = focused_row
        && !rows.contains(&row)
    {
        let at = if rows.first().is_some_and(|first| row < *first) {
            0
        } else {
            rows.len()
        };
        rows.insert(at, row);
    }
    let mut focusable = Vec::new();
    let mut hovered = None;
    let rows: Vec<AnyElement> = rows
        .into_iter()
        .map(|index| row(&this, index, &mut hovered, &mut focusable, window, cx))
        .collect();
    let still = motion::reduced_motion(cx);
    let pulse = (skeletons > 0).then(|| pulse(window, cx));
    let skeleton_rows: Vec<AnyElement> = pulse
        .iter()
        .flat_map(|pulse| {
            (first.max(count)..lines.min(last + 1))
                .map(|index| skeleton(&this, index, alpha(theme.muted, *pulse)))
                .map(|row| in_sight(!still, row).into_any_element())
        })
        .collect();
    state.update(cx, |state, _| state.focusable = focusable);

    let empty = (lines == 0).then(|| {
        div().pt(px(this.header())).w(px(this.width)).child(
            div()
                .w_full()
                .p_10()
                .flex()
                .justify_center()
                .text_color(theme.muted_foreground)
                .child(empty_state.unwrap_or_else(|| {
                    div()
                        .w_full()
                        .text_center()
                        .child(text(table.labels.empty.clone()).id("empty"))
                        .into_any_element()
                })),
        )
    });
    let content = div()
        .id("rows")
        .relative()
        .flex_none()
        .w(px(this.width))
        .when(lines > 0, |this| this.h(px(total)))
        .role(Role::RowGroup)
        // Behind the header for Tab, though it is drawn first.
        .tab_group()
        .tab_index(1)
        .tab_stop(false)
        .children(rows)
        .children(skeleton_rows)
        .child(rules(&this, first..lines.min(last + 1), &theme))
        .children(empty);
    let (header, hovered_column) = header::header(&this, window, cx);

    let handle = |target, over| Handle::new(&this, target, over);
    let row_menu = table.on_insert_row.is_some() || table.on_delete_row.is_some();
    let column_menu = table.on_insert_column.is_some() || table.on_delete_column.is_some();
    let handles = window.with_id("handles", |window| {
        [
            row_menu.then(|| handle(menu::MenuOf::Row, hovered.is_some())),
            column_menu.then(|| handle(menu::MenuOf::Column, hovered_column.is_some())),
        ]
        .map(|handle| {
            let handle = handle?;
            handle.build(hovered.clone(), hovered_column.clone(), window, cx)
        })
    });

    div()
        .size_full()
        .relative()
        .tab_group()
        .child(
            div()
                .id("scroll")
                .cover()
                .overflow_scroll()
                .track_scroll(&scroll)
                .child(content),
        )
        .child(header)
        .children(handles.into_iter().flatten())
        .into_any_element()
}

/// How wide each column wants to be.
fn wants<T: 'static>(
    this: &Context<T>,
    rows: Range<usize>,
    window: &mut Window,
    cx: &mut App,
) -> Vec<Want> {
    let table = &this.table;
    let state = this.state.read(cx);
    let own = table.widths.as_ref().unwrap_or(&state.widths).clone();
    let live = state.resizing.as_ref().map(|resize| resize.widths.clone());
    let (order, room) = (state.order.clone(), this.view.size.width);
    let min = f32::from(table.min_column_width);
    let mut wants = Vec::with_capacity(this.columns.len());
    for index in 0..this.columns.len() {
        let column = this.column(index);
        let set = live
            .as_ref()
            .and_then(|widths| column::width_of(widths, &column.key))
            .or_else(|| column::width_of(&own, &column.key))
            .or_else(|| {
                let width = column.width?;
                Some(width.to_pixels(room.into(), window.rem_size()))
            });
        if let Some(width) = set {
            wants.push(Want::Fixed(f32::from(width).max(0.)));
            continue;
        }
        let mut content = header::width(table, column, window, cx).max(min);
        if column.is_field() || (table.on_column_rename.is_some() && !column.sortable) {
            content = content.max(FIELDS);
        }
        if let (None, Some(text), false) = (&column.cell, &column.text, column.is_field()) {
            for index in rows.clone() {
                let text = crate::text::text(text(&table.rows[order[index]]));
                content = content.max(text_width(&text, window) + PADDING);
            }
        } else if column.cell.is_some() {
            content = window.with_id("measure", |window| {
                rows.clone().fold(content, |content, index| {
                    let row = &table.rows[order[index]];
                    let cell = window.with_id(index, |window| cell(column, row, window, cx));
                    content.max(natural_width(cell, window, cx) + PADDING)
                })
            });
        }
        wants.push(Want::Content(content));
    }
    wants
}

/// How wide `element` is when it has all the space it wants.
pub(super) fn natural_width(element: AnyElement, window: &mut Window, cx: &mut App) -> f32 {
    let space = size(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
    let mut element = div().flex().child(element).into_any_element();
    f32::from(element.layout_as_root(space, window, cx).width)
}

/// How wide `text` is without wrapping. Unlike [`natural_width`] this isn't rounded to device pixels.
fn text_width(text: &crate::text::Text, window: &mut Window) -> f32 {
    let shaped = text.shape(&window.text_style(), window);
    let lines = shaped.wrap(None, None);
    lines.iter().map(|line| line.width).fold(0., f32::max)
}

/// What a column shows of a row, unless that is a field.
fn cell<T: 'static>(
    column: &TableColumn<T>,
    row: &T,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    match (&column.cell, &column.text) {
        (Some(cell), _) => cell(row, window, cx),
        (_, Some(content)) => div()
            .w_full()
            .min_w_0()
            .child(text(content(row)).truncate().id("text"))
            .into_any_element(),
        _ => div().into_any_element(),
    }
}

/// Fills its parent with `content`, but starts at exactly `left` in the window. GPUI moves boxes to
/// whole device pixels, and Chrome leaves the text of a column where the column really starts.
pub(super) fn exactly_at(left: f32, content: impl IntoElement) -> impl IntoElement {
    let mut content = content.into_any_element();
    gpui::canvas(
        move |bounds, window, cx| {
            let origin = point(px(left), bounds.top());
            content.prepaint_as_root(origin, bounds.size.map(Into::into), window, cx);
            content
        },
        |_, mut content, window, cx| content.paint(window, cx),
    )
    .size_full()
}

pub(super) fn justify<E: Styled>(element: E, align: TextAlign) -> E {
    match align {
        TextAlign::Left => element.justify_start(),
        TextAlign::Center => element.justify_center(),
        TextAlign::Right => element.justify_end(),
    }
}

fn row<T: 'static>(
    this: &Context<T>,
    index: usize,
    hovered: &mut Option<Shown>,
    focusable: &mut Vec<(Shown, gpui::FocusHandle)>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = *cx.theme();
    let (table, height) = (&this.table, this.row_height);
    let state = this.state.read(cx);
    let row = state.order[index];
    let id = state.ids[row].clone();
    let selected = state.selection.contains(&id);
    window.with_id("rows", |window| {
        window.with_id(id.clone(), |window| {
            let pointer = pointer("row", window, cx);
            if pointer.hovered {
                *hovered = Some((id.clone(), index));
            }
            let background = match (selected, pointer.hovered) {
                (true, _) => alpha(theme.muted, 0.6),
                (_, true) => alpha(theme.muted, 0.5),
                _ => gpui::transparent_black(),
            };
            let background = animated("background", background, Transition::CSS, window, cx);
            let last = this.edges.last().copied().unwrap_or(0.);
            // Chrome leaves the lines out of the background of the columns, but not of the space
            // before and after them.
            let ground = |left: f32, right: f32, inset: f32| {
                div()
                    .absolute()
                    .left(px(left))
                    .w(px(right - left))
                    .top(px(inset))
                    .h(px(height - 2. * inset))
                    .bg(background)
            };
            let start = this.edges.first().copied().unwrap_or(0.);
            let checkbox = table.selectable.then(|| {
                let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
                let focus = focus.read(cx).clone();
                focusable.push(((id.clone(), index), focus.clone()));
                let (table, state, id) = (table.clone(), this.state.clone(), id.clone());
                div()
                    .absolute()
                    .left_0()
                    .w(px(CHECKBOXES))
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        Checkbox::new("select")
                            .checked(selected)
                            .track_focus(&focus)
                            .aria_label(labels::fill(&table.labels.select_row, Some(index), ""))
                            .on_change(move |_, window, cx| {
                                let ids = state.read(cx).selection.toggled(&id);
                                select(&table, &state, ids, window, cx);
                            }),
                    )
            });
            let cells: Vec<_> = (0..this.columns.len())
                .map(|at| {
                    let column = this.column(at);
                    let content = if column.is_field() {
                        let field = cell_field(this, index, &id, column, window, cx);
                        focusable.push(((id.clone(), index), field.0));
                        field.1
                    } else {
                        let data = &table.rows[row];
                        let key = column.key.clone();
                        window.with_id(key, |window| cell(column, data, window, cx))
                    };
                    let content = div()
                        .size_full()
                        .px_4()
                        .flex()
                        .items_center()
                        .text_align(column.align)
                        .child(content);
                    // What draws itself may have no text of its own to be read.
                    let said = column.cell.as_ref().and(column.text.as_ref());
                    let said = said.map(|text| text(&table.rows[row]));
                    div()
                        .id(column.key.clone())
                        .absolute()
                        .left(px(this.edges[at]))
                        .w(px(this.edges[at + 1] - this.edges[at]))
                        .h_full()
                        .overflow_hidden()
                        .role(Role::Cell)
                        .aria_column_index(at + usize::from(table.selectable) + 1)
                        .when_some(said, |this, said| this.aria_label(said))
                        .child(exactly_at(this.left(at), justify(content, column.align)))
                })
                .collect();
            pointer
                .track(div().id(id.clone()))
                .absolute()
                .left_0()
                .top(px(this.header() + index as f32 * height))
                .w_full()
                .h(px(height))
                .role(Role::Row)
                .aria_row_index(index + 2)
                .when(table.selectable, |this| this.aria_selected(selected))
                .child(ground(0., start, 0.))
                .child(ground(start, last, 0.5))
                .child(ground(last, this.width, 0.))
                .children(checkbox)
                .children(cells)
                .into_any_element()
        })
    })
}

/// Reports a selection, and keeps it if the caller doesn't.
pub(super) fn select<T: 'static>(
    table: &Table<T>,
    state: &Entity<State<T>>,
    ids: Rc<[SharedString]>,
    window: &mut Window,
    cx: &mut App,
) {
    if table.selection.is_none() {
        state.update(cx, |state, cx| {
            state.selected = ids.clone();
            cx.notify();
        });
    }
    if let Some(handler) = &table.on_selection_change {
        handler(&ids, window, cx);
    }
}

/// The field of an editable cell, and what focuses it.
fn cell_field<T: 'static>(
    this: &Context<T>,
    index: usize,
    row: &SharedString,
    column: &TableColumn<T>,
    window: &mut Window,
    cx: &mut App,
) -> (gpui::FocusHandle, AnyElement) {
    let theme = *cx.theme();
    let table = &this.table;
    let data = &table.rows[this.state.read(cx).order[index]];
    let value = column.text.as_ref().map(|text| text(data));
    let (edit, state) = (table.clone(), this.state.clone());
    let (row, key) = (row.clone(), column.key.clone());
    let label = labels::fill(&table.labels.cell_label, Some(index), &column.key);
    window.with_id(column.key.clone(), |window| {
        let editor = editor(
            value.unwrap_or_default(),
            table.labels.cell_placeholder.clone(),
            move |value, window, cx| {
                // The table goes along if this sorts the row to another place.
                state.update(cx, |state, _| state.revealed = None);
                if let Some(handler) = &edit.on_cell_edit {
                    handler(&row, &key, value, window, cx);
                }
            },
            window,
            cx,
        );
        let focus = editor.focus_handle(cx);
        let focused = focus.is_focused(window);
        let background = if focused {
            theme.muted
        } else {
            gpui::transparent_black()
        };
        let background = animated("background", background, Transition::CSS, window, cx);
        let element = div()
            .id("field")
            .relative()
            .w_full()
            .flex_none()
            // The margin moves it without making it wider.
            .left(px(-8.))
            .px_2()
            .py_1()
            .rounded(px(6.))
            .bg(background)
            .when(focused, |this| {
                this.child(box_shadow(px(6.), [ring(1., theme.ring)]))
            })
            .child(
                field(&editor)
                    .aria_label(label)
                    .snug()
                    .placeholder_color(alpha(theme.muted_foreground, 0.4)),
            );
        (focus, element.into_any_element())
    })
}

type OnText = Rc<dyn Fn(&str, &mut Window, &mut App)>;

struct Editor {
    on_change: OnText,
    _changes: Subscription,
}

/// A field that shows `value` and reports what the user makes of it.
pub(super) fn editor(
    value: SharedString,
    placeholder: SharedString,
    on_change: impl Fn(&str, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Entity<Field> {
    let on_change: OnText = Rc::new(on_change);
    let field = window.use_keyed_state("text", cx, |window, cx| {
        Field::new(window, cx)
            .placeholder(placeholder)
            .with_text(value.to_string())
    });
    let editor = window.use_keyed_state("editor", cx, |window, cx| Editor {
        on_change: on_change.clone(),
        _changes: cx.subscribe_in(
            &field,
            window,
            |editor: &mut Editor, field, event, window, cx| {
                if *event == FieldEvent::Change {
                    let value = field.read(cx).text().to_string();
                    let on_change = editor.on_change.clone();
                    on_change(&value, window, cx);
                    // Shows the value again if the caller doesn't take the new one.
                    cx.notify();
                }
            },
        ),
    });
    editor.update(cx, |editor, _| editor.on_change = on_change);
    if field.read(cx).text() != value.as_ref() {
        field.update(cx, |field, cx| field.set_text(value.to_string(), cx));
    }
    field
}

/// The opacity of Tailwind's `animate-pulse`.
fn pulse(window: &mut Window, cx: &mut App) -> f32 {
    const SECONDS: f64 = 2.;
    const EASE: Ease = Ease(0.4, 0., 0.6, 1.);
    if motion::reduced_motion(cx) {
        return 1.;
    }
    let time = motion::elapsed_exact("pulse", (), Some(0.), window, cx);
    motion::keyframes(&[1., 0.5, 1.], &[], EASE, (time / SECONDS).fract() as f32)
}

/// A row that is still loading.
fn skeleton<T: 'static>(this: &Context<T>, index: usize, color: Hsla) -> AnyElement {
    let bars = (0..this.columns.len()).map(|at| {
        let right = this.column(at).align == TextAlign::Right;
        div()
            .absolute()
            .left(px(this.edges[at]))
            .w(px(this.edges[at + 1] - this.edges[at]))
            .h_full()
            .px_4()
            .flex()
            .items_center()
            .when(right, |this| this.justify_end())
            .child(
                div()
                    .h_3()
                    .rounded_full()
                    .bg(color)
                    .map(|this| match right {
                        true => this.w_10(),
                        false => this.w(relative(2. / 3.)),
                    }),
            )
    });
    div()
        .absolute()
        .left_0()
        .top(px(this.header() + index as f32 * this.row_height))
        .w_full()
        .h(px(this.row_height))
        .children(bars)
        .into_any_element()
}

/// The lines under the header and the rows, which are over the rows on both sides.
fn rules<T: 'static>(
    this: &Context<T>,
    rows: Range<usize>,
    theme: &crate::Theme,
) -> impl IntoElement + use<T> {
    let (row_height, border) = (this.row_height, theme.border);
    gpui::canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let mut line = |y: f32, color: Hsla| {
                let at = point(bounds.left(), bounds.top() + px(y));
                let line = Bounds::new(at, size(bounds.size.width, px(1.)));
                window.paint_quad(fill(line, color));
            };
            line(row_height, border);
            for row in rows {
                line((row + 2) as f32 * row_height, alpha(border, 0.6));
            }
        },
    )
    .cover()
}

/// The ring that browsers give a focused control, for the ones in the header. beUI's
/// `transition-colors` covers it too, and it starts in the color of the text.
pub(super) fn focus_ring(
    focus: &gpui::FocusHandle,
    color: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> Option<gpui::Div> {
    let ringed = crate::interaction::focus_visible("ringed", focus, window, cx);
    let ring = if ringed { rgb(0x005fcc).into() } else { color };
    let ring = animated("ring", ring, Transition::CSS, window, cx);
    let line = |outset: f32| div().absolute().inset(px(-outset)).rounded(px(outset + 2.));
    ringed.then(|| {
        div()
            .cover()
            .child(line(2.).border_1().border_color(gpui::white()))
            .child(line(1.).border_2().border_color(ring))
    })
}

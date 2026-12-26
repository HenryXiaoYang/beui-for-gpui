//! The row of column titles, and what the user can do to columns there.

use super::{
    SortDirection, Table, TableColumn, TableSort,
    body::{CHECKBOXES, Context, editor, exactly_at, focus_ring, justify, natural_width, select},
    column, labels,
    state::{Resize, State},
};
use crate::{
    checkbox::Checkbox,
    field::field,
    interaction::{DragPhase, draggable},
    prelude::*,
};
use gpui::{CursorStyle, Entity, Focusable as _, MouseButton, Role, accesskit};
use std::rc::Rc;

const GRIP: f32 = 24.;
const CHEVRON: f32 = 14.;

/// How wide the header of `column` is with nothing cut off.
pub(super) fn width<T: 'static>(
    table: &Table<T>,
    column: &TableColumn<T>,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let title = window.with_id("measure-header", |window| {
        window.with_id(column.key.clone(), |window| title(column, window, cx))
    });
    let title = div().medium().child(title).into_any_element();
    let grip = if table.reorderable { GRIP } else { 0. };
    let chevron = if column.sortable { 4. + CHEVRON } else { 0. };
    grip + 32. + natural_width(title, window, cx) + chevron
}

fn title<T: 'static>(column: &TableColumn<T>, window: &mut Window, cx: &mut App) -> AnyElement {
    match &column.header {
        Some(header) => header(window, cx),
        None => text(column.title.clone()).truncate().into_any_element(),
    }
}

/// The header, and the column under the pointer.
pub(super) fn header<T: 'static>(
    this: &Context<T>,
    window: &mut Window,
    cx: &mut App,
) -> (AnyElement, Option<SharedString>) {
    let theme = *cx.theme();
    let table = &this.table;
    let mut hovered = None;
    let cells: Vec<_> = window.with_id("header", |window| {
        (0..this.columns.len())
            .map(|index| {
                let key = this.column(index).key.clone();
                window.with_id(key, |window| cell(this, index, &mut hovered, window, cx))
            })
            .collect()
    });
    let all = table.selectable.then(|| {
        let selection = &this.state.read(cx).selection;
        let (all, some) = (selection.all, selection.some);
        let (table, state) = (table.clone(), this.state.clone());
        div()
            .absolute()
            .left_0()
            .w(px(CHECKBOXES))
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                Checkbox::new("select-all")
                    .checked(all)
                    .indeterminate(some && !all)
                    .aria_label(table.labels.select_all.clone())
                    .size_6()
                    .on_change(move |_, window, cx| {
                        let now = state.read(cx);
                        let ids = now.selection.all_toggled(now.shown_ids());
                        select(&table, &state, ids, window, cx);
                    }),
            )
    });
    let header = div()
        .id("header")
        .absolute()
        .top_0()
        .left(px(-this.x))
        .w(px(this.width))
        .h(px(this.row_height))
        .bg(theme.muted)
        .medium()
        .text_color(theme.muted_foreground)
        // The rows pass below it.
        .block_mouse_except_scroll()
        .tab_group()
        .role(Role::Row)
        .aria_row_index(1)
        .children(all)
        .children(cells);
    (header.into_any_element(), hovered)
}

fn cell<T: 'static>(
    this: &Context<T>,
    index: usize,
    hovered: &mut Option<SharedString>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = *cx.theme();
    let (table, column) = (&this.table, this.column(index));
    let key = column.key.clone();
    let state = this.state.read(cx);
    let (dragged, drop) = match &state.dragged {
        Some((dragged, drop)) => (*dragged == key, *drop),
        None => (false, None),
    };
    let active = state.column.active.as_ref() == Some(&key);
    let pointer = pointer("column", window, cx);
    if pointer.hovered {
        *hovered = Some(key.clone());
    }
    let grown = if dragged && !motion::reduced_motion(cx) {
        1.04
    } else {
        1.
    };
    let scale = animated("scale", grown, motion::SPRING_PRESS, window, cx);
    let shown = if dragged { 0.5 } else { 1. };
    let opacity = animated(
        "opacity",
        shown,
        motion::SPRING_PRESS.from_rest(),
        window,
        cx,
    );

    let title = if column.sortable {
        sort_button(this, column, window, cx)
    } else if table.on_column_rename.is_some() {
        name_field(this, column, window, cx)
    } else {
        div()
            .flex_1()
            .min_w_0()
            .px_4()
            .text_align(column.align)
            .child(title(column, window, cx))
            .into_any_element()
    };
    let content = div()
        .size_full()
        .flex()
        .items_center()
        .children(table.reorderable.then(|| grip(this, &key, window, cx)))
        .child(title);
    let mark = || {
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .w_0p5()
            .bg(theme.primary)
    };
    let sorted = this.state.read(cx).sorted_by();
    let sorted = sorted.filter(|sort| sort.key == key);
    let sorted = sorted.map(|sort| match sort.direction {
        SortDirection::Ascending => accesskit::SortDirection::Ascending,
        SortDirection::Descending => accesskit::SortDirection::Descending,
    });
    let last = index + 1 == this.columns.len();
    let resizer = table.resizable.then(|| resizer(this, &key, window, cx));
    pointer
        .track(div().id(key))
        .absolute()
        .top_0()
        .left(px(this.edges[index]))
        .w(px(this.edges[index + 1] - this.edges[index]))
        .h_full()
        // Covers what sticks out of the one before.
        .bg(theme.muted)
        .role(Role::ColumnHeader)
        .aria_label(column.title.clone())
        .aria_column_index(index + usize::from(table.selectable) + 1)
        .when_some(sorted, |this, sorted| {
            this.aria(move |node| node.set_sort_direction(sorted))
        })
        .when(active, |this| {
            let line = div().absolute().top_0().left_0().w_full().h(px(1.));
            this.child(line.bg(theme.primary))
        })
        .child(exactly_at(
            this.left(index),
            effect(content)
                .transform(crate::Transform::new().scale(scale))
                .opacity(opacity.clamp(0., 1.)),
        ))
        .when(drop == Some(index), |this| this.child(mark().left_0()))
        .when(last && drop == Some(index + 1), |this| {
            this.child(mark().right_0())
        })
        .children(resizer)
        .into_any_element()
}

fn sort_button<T: 'static>(
    this: &Context<T>,
    column: &TableColumn<T>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = *cx.theme();
    let sorted = this.state.read(cx).sorted_by();
    let sorted = sorted.filter(|sort| sort.key == column.key);
    let direction = sorted.map(|sort| sort.direction);
    window.with_id("sort", |window| {
        let pointer = pointer("pointer", window, cx);
        let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
        let focus = focus.read(cx).clone();
        let color = if direction.is_some() || pointer.hovered {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        let color = animated("color", color, Transition::CSS, window, cx);
        let turn = if motion::reduced_motion(cx) {
            Transition::NONE
        } else {
            Transition::tween(0.18, Ease::OUT)
        };
        let down = direction == Some(SortDirection::Descending);
        let rotate = animated("rotate", if down { 180. } else { 0. }, turn, window, cx);
        let shown = if direction.is_some() { 1. } else { 0.35 };
        let shown = animated("shown", shown, turn, window, cx);
        let chevron = lucide::CHEVRON_UP.size_3p5().rotate(rotate);
        let (table, state, key) = (this.table.clone(), this.state.clone(), column.key.clone());
        let button = pointer
            .track(div().id("sort"))
            .relative()
            .h_full()
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap_1()
            .px_4()
            .text_color(color)
            .cursor(CursorStyle::PointingHand)
            .role(Role::Button)
            .aria_label(column.title.clone())
            .track_focus(&focus.clone().tab_stop(true))
            .on_click(move |_, window, cx| {
                let sort = next_sort(state.read(cx).sorted_by(), &key);
                if table.sort.is_none() {
                    state.update(cx, |state, cx| {
                        state.sort = sort.clone();
                        cx.notify();
                    });
                }
                if let Some(handler) = &table.on_sort_change {
                    handler(sort.as_ref(), window, cx);
                }
            })
            .child(div().min_w_0().child(title(column, window, cx)))
            .child(
                div()
                    .flex_none()
                    .text_color(alpha(color, shown))
                    .child(chevron),
            )
            .children(focus_ring(&focus, color, window, cx));
        justify(button, column.align).into_any_element()
    })
}

/// Ascending, descending, unsorted.
fn next_sort(now: Option<&TableSort>, key: &SharedString) -> Option<TableSort> {
    match now.filter(|sort| sort.key == *key) {
        None => Some(TableSort::ascending(key.clone())),
        Some(sort) if sort.direction == SortDirection::Ascending => {
            Some(TableSort::descending(key.clone()))
        }
        Some(_) => None,
    }
}

fn name_field<T: 'static>(
    this: &Context<T>,
    column: &TableColumn<T>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = *cx.theme();
    let (table, key) = (this.table.clone(), column.key.clone());
    window.with_id("name", |window| {
        let editor = editor(
            column.title.clone(),
            SharedString::default(),
            move |value, window, cx| {
                if let Some(handler) = &table.on_column_rename {
                    handler(&key, value, window, cx);
                }
            },
            window,
            cx,
        );
        let color = if editor.focus_handle(cx).is_focused(window) {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        // Its background while it has the focus is the header's own, so there is nothing to draw.
        let color = animated("color", color, Transition::CSS, window, cx);
        let label = &this.table.labels.rename_column;
        div()
            .id("name")
            .flex_1()
            .min_w_0()
            .px_4()
            .text_color(color)
            .child(
                field(&editor)
                    .aria_label(labels::fill(label, None, &column.key))
                    .snug(),
            )
            .into_any_element()
    })
}

fn grip<T: 'static>(
    this: &Context<T>,
    key: &SharedString,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = *cx.theme();
    let dragging = this.state.read(cx).dragged.is_some();
    window.with_id("grip", |window| {
        let pointer = pointer("pointer", window, cx);
        let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
        let focus = focus.read(cx).clone();
        let color = if pointer.hovered {
            theme.foreground
        } else {
            alpha(theme.muted_foreground, 0.6)
        };
        let color = animated("color", color, Transition::CSS, window, cx);
        let grip = pointer
            .track(div().id("grip"))
            .relative()
            .h_full()
            .w_6()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .text_color(color)
            .cursor(if dragging {
                CursorStyle::ClosedHand
            } else {
                CursorStyle::OpenHand
            })
            .role(Role::Button)
            .aria_label(labels::fill(&this.table.labels.reorder_column, None, key))
            .track_focus(&focus.clone().tab_stop(true))
            // A drag leaves the focus where it is.
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .child(lucide::GRIP_VERTICAL.size_3p5())
            .children(focus_ring(&focus, color, window, cx));
        let (table, state, key) = (this.table.clone(), this.state.clone(), key.clone());
        let keys = shown_keys(this);
        let (moving, moved) = (table.clone(), state.clone());
        let (step_key, step_keys) = (key.clone(), keys.clone());
        let grip = grip.on_key_down(move |event, window, cx| {
            let at = step_keys.iter().position(|key| *key == step_key);
            let to = match (event.keystroke.key.as_str(), at) {
                ("left", Some(at)) if at > 0 => at - 1,
                ("right", Some(at)) if at + 1 < step_keys.len() => at + 2,
                _ => return,
            };
            cx.stop_propagation();
            reorder(&moving, &moved, &step_keys, &step_key, to, window, cx);
        });
        draggable("drag", grip, window, cx, move |event, window, cx| {
            let now = state.read(cx);
            let to = column::drop_index(&now.edges, event.position.x.into());
            let dropped = now.dragged.as_ref().and_then(|(_, to)| *to);
            let next = match event.phase {
                DragPhase::Start => Some((key.clone(), None)),
                DragPhase::Move => Some((key.clone(), Some(to))),
                DragPhase::End => None,
            };
            state.update(cx, |state, cx| {
                state.dragged = next;
                cx.notify();
            });
            if let (DragPhase::End, Some(to)) = (event.phase, dropped) {
                reorder(&table, &state, &keys, &key, to, window, cx);
            }
        })
        .into_any_element()
    })
}

fn shown_keys<T: 'static>(this: &Context<T>) -> Rc<[SharedString]> {
    (0..this.columns.len())
        .map(|index| this.column(index).key.clone())
        .collect()
}

/// Puts the column with `key` in front of the one at `to`.
fn reorder<T: 'static>(
    table: &Table<T>,
    state: &Entity<State<T>>,
    keys: &[SharedString],
    key: &SharedString,
    to: usize,
    window: &mut Window,
    cx: &mut App,
) {
    let order: Rc<[SharedString]> = column::moved(keys, key, to).into();
    if table.order.is_none() {
        state.update(cx, |state, cx| {
            state.columns = order.clone();
            cx.notify();
        });
    }
    if let Some(handler) = &table.on_column_order_change {
        handler(&order, window, cx);
    }
}

fn resizer<T: 'static>(
    this: &Context<T>,
    key: &SharedString,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let label = labels::fill(&this.table.labels.resize_column, None, key);
    // Its color under the pointer is the header's own, so there is nothing to draw.
    let handle = div()
        .id("resize")
        .absolute()
        .top_0()
        .right_0()
        .h_full()
        .w_1p5()
        .cursor(CursorStyle::ResizeColumn)
        .occlude()
        .role(Role::Button)
        .aria_label(label)
        .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default());
    let (table, state, key) = (this.table.clone(), this.state.clone(), key.clone());
    // Every column keeps the width it has as the drag starts, so that the others stay in place.
    let widths: Vec<_> = (0..this.columns.len())
        .map(|index| {
            let width = this.edges[index + 1] - this.edges[index];
            (this.column(index).key.clone(), px(width.round()))
        })
        .collect();
    draggable(
        "resize-drag",
        handle,
        window,
        cx,
        move |event, window, cx| {
            let min = table.min_column_width;
            let done = state.update(cx, |state, cx| {
                cx.notify();
                if event.phase == DragPhase::Start {
                    let from = column::width_of(&widths, &key)?;
                    state.resizing = Some(Resize {
                        key: key.clone(),
                        from,
                        widths: widths.clone(),
                    });
                    return None;
                }
                let resizing = state.resizing.as_mut()?;
                let width = (resizing.from + event.offset.x).max(min);
                for (key, value) in &mut resizing.widths {
                    // A press that doesn't move leaves the width alone.
                    if *key == resizing.key && event.offset.x != px(0.) {
                        *value = width;
                    }
                }
                if event.phase != DragPhase::End {
                    return None;
                }
                let done: column::Widths = state.resizing.take()?.widths.into();
                if table.widths.is_none() {
                    state.widths = done.clone();
                }
                Some(done)
            });
            let Some(widths) = done else { return };
            if let (Some(handler), Some(width)) =
                (&table.on_column_resize, column::width_of(&widths, &key))
            {
                handler(&key, width, window, cx);
            }
            if let Some(handler) = &table.on_column_widths_change {
                handler(&widths, window, cx);
            }
        },
    )
    .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_header_cycles_through_the_orders() {
        let key = SharedString::from("mrr");
        let up = next_sort(Some(&TableSort::descending("name")), &key);
        assert_eq!(up, Some(TableSort::ascending("mrr")));
        let down = next_sort(up.as_ref(), &key);
        assert_eq!(down, Some(TableSort::descending("mrr")));
        assert_eq!(next_sort(down.as_ref(), &key), None);
        assert_eq!(next_sort(None, &key), up);
    }
}

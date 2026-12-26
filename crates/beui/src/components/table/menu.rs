//! The handles that appear at the edge of a row or column, and their menus.

use super::{
    InsertPosition,
    body::Context,
    labels,
    state::{Action, State},
};
use crate::{overlay::overlay, palette, prelude::*};
use gpui::{CursorStyle, Entity, FocusHandle, Role, deferred};
use std::rc::Rc;

pub(super) use super::state::MenuOf;

const MENU_WIDTH: f32 = 188.;

struct Item {
    label: SharedString,
    icon: Icon,
    destructive: bool,
    action: Action,
}

/// The handle of the row or column under the pointer.
pub(super) struct Handle<'a, T: 'static> {
    this: &'a Context<T>,
    of: MenuOf,
    over: bool,
}

impl<'a, T: 'static> Handle<'a, T> {
    pub fn new(this: &'a Context<T>, of: MenuOf, over: bool) -> Self {
        Self { this, of, over }
    }

    /// Follows the pointer from `row` or `column` to the handle and builds what is to be seen.
    pub fn build(
        self,
        row: Option<(SharedString, usize)>,
        column: Option<SharedString>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let Self { this, of, over } = self;
        let id = match of {
            MenuOf::Row => "row",
            MenuOf::Column => "column",
        };
        window.with_id(id, |window| {
            let pointer = pointer("pointer", window, cx);
            let now = motion::now(cx);
            let (lingers, open) = this.state.update(cx, |state, _| {
                let open = state.menu.filter(|(menu, _)| *menu == of);
                let held = open.is_some() || (pointer.hovered && !over);
                let lingers = match of {
                    MenuOf::Row => state.row.update(row, held, now),
                    MenuOf::Column => state.column.update(column, held, now),
                };
                (lingers, open.map(|(_, at)| at))
            });
            if lingers {
                window.request_animation_frame();
            }
            let state = this.state.read(cx);
            // The middle of the edge that the handle sits on, from the corner of the table.
            let (label, size, at, icon) = match of {
                MenuOf::Row => {
                    let (row, index) = state.row.active.as_ref()?;
                    if state.ids.get(*state.order.get(*index)?) != Some(row) {
                        return None;
                    }
                    (
                        labels::fill(&this.table.labels.row_options, Some(*index), ""),
                        size(px(8.), px(24.)),
                        (-this.x, this.row_top(*index) + this.row_height / 2.),
                        // As wide as the handle, which it is squeezed into.
                        lucide::ELLIPSIS_VERTICAL.px(8.),
                    )
                }
                MenuOf::Column => {
                    let key = state.column.active.as_ref()?;
                    let index = this
                        .columns
                        .iter()
                        .position(|column| this.table.columns[*column].key == *key)?;
                    (
                        labels::fill(&this.table.labels.column_options, None, key),
                        size(px(24.), px(8.)),
                        (
                            (this.edges[index] + this.edges[index + 1]) / 2. - this.x,
                            0.,
                        ),
                        lucide::ELLIPSIS.px(12.),
                    )
                }
            };
            let corner = point(px(at.0) - size.width / 2., px(at.1) - size.height / 2.);
            let theme = *cx.theme();
            let background = if pointer.hovered {
                alpha(theme.primary, 0.9)
            } else {
                theme.primary
            };
            let background = animated("background", background, Transition::CSS, window, cx);
            let in_window = this.view.origin + corner;
            let menu_at = point(
                (in_window.x + size.width - px(MENU_WIDTH)).max(px(8.)),
                in_window.y + size.height + px(4.),
            );
            let toggled = this.state.clone();
            let menu = open.map(|at| menu(this, of, at, window, cx));
            let trigger = pointer
                .track(div().id(id))
                .absolute()
                .left(corner.x)
                .top(corner.y)
                .w(size.width)
                .h(size.height)
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(background)
                .text_color(theme.primary_foreground)
                .cursor(CursorStyle::PointingHand)
                .occlude()
                .tab_index(0)
                .role(Role::Button)
                .aria_label(label)
                .aria_expanded(open.is_some())
                .on_click(move |_, _, cx| {
                    toggled.update(cx, |state, cx| {
                        state.menu = match state.menu {
                            Some((menu, _)) if menu == of => None,
                            _ => Some((of, menu_at)),
                        };
                        cx.notify();
                    });
                })
                .child(box_shadow(
                    px(4.),
                    [
                        shadow(0., 1., 3., 0., alpha(gpui::black(), 0.1)),
                        shadow(0., 1., 2., -1., alpha(gpui::black(), 0.1)),
                    ],
                ))
                .child(div().flex_none().child(icon));
            // Over the table's edge, which would cut it in half.
            let layer = deferred(div().absolute().size_full().child(trigger));
            Some(div().cover().child(layer).children(menu).into_any_element())
        })
    }
}

fn items<T: 'static>(this: &Context<T>, of: MenuOf, state: &State<T>) -> Option<Vec<Item>> {
    let table = &this.table;
    let labels = &table.labels;
    let (inserts, deletes, icons, delete, target, index) = match of {
        MenuOf::Row => {
            let (id, index) = state.row.active.clone()?;
            (
                table.on_insert_row.is_some(),
                table.on_delete_row.is_some(),
                [lucide::ARROW_UP_TO_LINE, lucide::ARROW_DOWN_TO_LINE],
                &labels.delete_row,
                id,
                index,
            )
        }
        MenuOf::Column => {
            let key = state.column.active.clone()?;
            let index = this
                .columns
                .iter()
                .position(|column| table.columns[*column].key == key)?;
            (
                table.on_insert_column.is_some(),
                table.on_delete_column.is_some(),
                [lucide::ARROW_LEFT_TO_LINE, lucide::ARROW_RIGHT_TO_LINE],
                &labels.delete_column,
                key,
                index,
            )
        }
    };
    let mut items = Vec::new();
    if inserts {
        let [before, after] = icons;
        for (label, icon, position) in [
            (&labels.insert_before, before, InsertPosition::Before),
            (&labels.insert_after, after, InsertPosition::After),
        ] {
            let table = table.clone();
            items.push(Item {
                label: label.clone(),
                icon,
                destructive: false,
                action: Rc::new(move |window, cx| {
                    let handler = match of {
                        MenuOf::Row => &table.on_insert_row,
                        MenuOf::Column => &table.on_insert_column,
                    };
                    if let Some(handler) = handler {
                        handler(index, position, window, cx);
                    }
                }),
            });
        }
    }
    if deletes {
        let table = table.clone();
        items.push(Item {
            label: delete.clone(),
            icon: lucide::TRASH_2,
            destructive: true,
            action: Rc::new(move |window, cx| {
                let handler = match of {
                    MenuOf::Row => &table.on_delete_row,
                    MenuOf::Column => &table.on_delete_column,
                };
                if let Some(handler) = handler {
                    handler(&target, index, window, cx);
                }
            }),
        });
    }
    Some(items)
}

fn close<T: 'static>(state: &Entity<State<T>>, cx: &mut App) {
    state.update(cx, |state, cx| {
        state.menu = None;
        cx.notify();
    });
}

fn menu<T: 'static>(
    this: &Context<T>,
    of: MenuOf,
    at: gpui::Point<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = *cx.theme();
    let items = items(this, of, this.state.read(cx)).unwrap_or_default();
    window.with_id("menu", |window| {
        let spring = if motion::reduced_motion(cx) {
            Transition::NONE
        } else {
            motion::SPRING_PANEL
        };
        let shown = animated_from("shown", 0., 1., spring, window, cx);
        let panel = bounds_tracker("panel", window, cx);
        let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
        let focus = focus.read(cx).clone();
        let handles: Vec<FocusHandle> = (0..items.len())
            .map(|index| {
                let handle = window.use_keyed_state(("item", index), cx, |_, cx| cx.focus_handle());
                handle.read(cx).clone().tab_stop(true)
            })
            .collect();
        let rows: Vec<_> = items
            .into_iter()
            .zip(&handles)
            .map(|(item, focus)| {
                window.with_id(item.label.clone(), |window| {
                    let pointer = pointer("pointer", window, cx);
                    let (color, under) = if item.destructive {
                        let rose: Hsla = palette::ROSE_500.into();
                        (rose, alpha(rose, 0.1))
                    } else {
                        (theme.foreground, theme.muted)
                    };
                    let background = if pointer.hovered || focus.is_focused(window) {
                        under
                    } else {
                        gpui::transparent_black()
                    };
                    let background =
                        animated("background", background, Transition::CSS, window, cx);
                    let (state, action) = (this.state.clone(), item.action);
                    pointer
                        .track(div().id(item.label.clone()))
                        .flex()
                        .w_full()
                        .items_center()
                        .gap_2p5()
                        .rounded_full()
                        .px_3()
                        .py_1p5()
                        .bg(background)
                        .text_color(color)
                        .cursor(CursorStyle::PointingHand)
                        .role(Role::MenuItem)
                        .aria_label(item.label.clone())
                        .track_focus(focus)
                        .on_click(move |_, window, cx| {
                            close(&state, cx);
                            action(window, cx);
                        })
                        .child(div().flex_none().child(item.icon.size_4()))
                        .child(text(item.label).nowrap())
                })
            })
            .collect();
        let surface = div()
            .id("panel")
            .relative()
            .w_full()
            .rounded(px(16.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .p_2()
            .type_sm()
            .role(Role::Menu)
            .on_key_down(move |event, window, cx| {
                let count = handles.len();
                let at = handles.iter().position(|handle| handle.is_focused(window));
                let next = match (event.keystroke.key.as_str(), at) {
                    ("down", at) => at.map_or(0, |at| (at + 1) % count),
                    ("up", at) => at.map_or(count, |at| at + count).saturating_sub(1) % count,
                    _ => return,
                };
                cx.stop_propagation();
                window.focus(&handles[next], cx);
            })
            .child(
                box_shadow(
                    px(16.),
                    [
                        shadow(0., 20., 25., -5., alpha(gpui::black(), 0.1)),
                        shadow(0., 8., 10., -6., alpha(gpui::black(), 0.1)),
                    ],
                )
                .border(1.),
            )
            .child(panel.probe())
            .children(rows);
        let transform = crate::Transform::new()
            .scale(0.96 + 0.04 * shown)
            .translate(0., -4. * (1. - shown));
        let (scrolled, dismissed) = (this.state.clone(), this.state.clone());
        overlay(
            "layer",
            // What is below can't scroll, but the menu goes as if it had.
            div()
                .id("backdrop")
                .size_full()
                .on_scroll(move |_, _, cx| close(&scrolled, cx))
                .child(
                    div()
                        .absolute()
                        .left(at.x)
                        .top(at.y)
                        .w(px(MENU_WIDTH))
                        .child(
                            effect(surface)
                                .transform(transform)
                                .opacity(shown.clamp(0., 1.)),
                        ),
                ),
        )
        .panel(&panel)
        .modal()
        .focus(&focus)
        .on_dismiss(move |_, _, cx| close(&dismissed, cx))
        .into_any_element()
    })
}

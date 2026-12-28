//! The parts that a sortable list is made of.

use super::{
    list::List,
    rows::{Rows, Shown},
    state::SortableMove,
};
use crate::{
    interaction::{DragPhase, draggable, focus_visible},
    prelude::*,
};
use gpui::{AbsoluteLength, Role, Style};

/// The rows of a sortable list, in their order. Style it to change the gap between them.
#[derive(IntoElement)]
pub struct SortableListGroup {
    list: List,
    items: Vec<SortableListItem>,
    style: StyleRefinement,
}

impl SortableListGroup {
    pub(super) fn new(list: List) -> Self {
        Self {
            list,
            items: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Adds one row after the ones that are there. Keep the order of the list's items.
    pub fn item(self, item: SortableListItem) -> Self {
        self.items([item])
    }

    /// Adds rows, in the order of the list's items.
    pub fn items(mut self, items: impl IntoIterator<Item = SortableListItem>) -> Self {
        self.items.extend(items);
        self
    }
}

impl Styled for SortableListGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for SortableListGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let list = self.list;
        let rows = self.items.into_iter().map(|item| {
            let id = item.id.clone();
            window.with_id(ElementId::from(id), |window| item.row(&list, window, cx))
        });
        let mut style = Style::default();
        let mut column = div().flex().flex_col().w_full().gap_2();
        if self.style.gap.height.is_some() {
            column.style().gap.height = self.style.gap.height;
        }
        style.refine(column.style());
        let rows = Rows {
            rows: rows.collect(),
            state: list.state,
            style,
        };
        let mut group = div()
            .id("group")
            .role(Role::List)
            .aria_label(list.label)
            .aria_size_of_set(list.known.len());
        group.style().refine(&self.style);
        group.child(rows)
    }
}

/// A row of a sortable list, which lays its children out in a line. Without a handle in it, it
/// can't be moved by hand.
pub struct SortableListItem {
    id: SharedString,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl SortableListItem {
    pub(super) fn new(id: SharedString) -> Self {
        Self {
            id,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    fn row(self, list: &List, window: &mut Window, cx: &mut App) -> Shown {
        let theme = *cx.theme();
        let state = list.state.read(cx);
        let dragging = state.dragged() == Some(&self.id);
        let position = list.known.get(&self.id).map_or(0, |(index, _)| index + 1);
        let (scale, transition) = if motion::reduced_motion(cx) {
            (1., Transition::NONE)
        } else {
            let scale = if dragging { 1.025 } else { 1. };
            (scale, motion::SPRING_LAYOUT)
        };
        let scale = animated("scale", scale, transition, window, cx);
        let mut row = div()
            .id(self.id.clone())
            .relative()
            .flex()
            .items_center()
            .gap_3()
            .rounded(px(16.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .p_3()
            .role(Role::ListItem)
            .aria_position_in_set(position)
            .aria_size_of_set(list.known.len());
        row.style().refine(&list.item_style);
        row.style().refine(&self.style);
        if dragging {
            let radius = match row.style().corner_radii.top_left {
                Some(AbsoluteLength::Pixels(radius)) => radius,
                Some(AbsoluteLength::Rems(rems)) => rems.to_pixels(window.rem_size()),
                None => px(0.),
            };
            let border = match row.style().border_widths.top {
                Some(AbsoluteLength::Pixels(width)) => width.into(),
                _ => 1.,
            };
            let black = alpha(gpui::black(), 0.1);
            let large = [
                shadow(0., 10., 15., -3., black),
                shadow(0., 4., 6., -4., black),
            ];
            row = row.child(box_shadow(radius, large).border(border));
        }
        Shown {
            row: effect(row.children(self.children)),
            id: self.id,
            scale,
        }
    }
}

impl ParentElement for SortableListItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for SortableListItem {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The button that a row is dragged by, and moved with Up, Down, Home and End. Shows a grip unless
/// it is given children.
#[derive(IntoElement)]
pub struct SortableListHandle {
    list: List,
    id: SharedString,
    disabled: bool,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl SortableListHandle {
    pub(super) fn new(list: List, id: SharedString) -> Self {
        Self {
            list,
            id,
            disabled: false,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Dims this handle, so that its row can't be moved by it. The other rows still can, and make
    /// this one change places.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl ParentElement for SortableListHandle {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for SortableListHandle {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for SortableListHandle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (list, id) = (self.list, self.id);
        let disabled = self.disabled || list.disabled;
        let name = list.known.get(&id).map_or("", |(_, name)| name);
        let label = list.labels.reorder.replace("{item}", name);
        let element = ElementId::Name(format!("handle-{id}").into());
        let focus = list.state.update(cx, |state, cx| {
            let handles = &mut state.handles;
            let focus = handles.entry(id.clone());
            focus.or_insert_with(|| cx.focus_handle()).clone()
        });
        window.with_id(element.clone(), |window| {
            let theme = *cx.theme();
            let hover = pointer("pointer", window, cx);
            let focused = focus.is_focused(window);
            let ringed = focus_visible("ring", &focus, window, cx);
            let ringed = list.state.update(cx, |state, _| {
                let before = state.focused.take_if(|(other, _)| *other == id);
                let ringed = ringed || before.is_some_and(|(_, ringed)| ringed);
                if focused {
                    state.focused = Some((id.clone(), ringed));
                }
                focused && ringed && !disabled
            });
            let mut button = hover
                .track(div().id(element))
                .relative()
                .flex()
                .flex_none()
                .size_9()
                .items_center()
                .justify_center()
                .rounded_full()
                .text_color(theme.muted_foreground)
                .when(hover.hovered, |this| {
                    this.bg(theme.muted).text_color(theme.foreground)
                })
                .role(Role::Button)
                .aria_label(label)
                .aria_description(list.labels.instructions.clone());
            button.style().refine(&self.style);
            let button = if self.children.is_empty() {
                button.child(lucide::GRIP_VERTICAL.px(18.))
            } else {
                button.children(self.children)
            };
            let button = button.when(ringed, |this| {
                this.child(box_shadow(px(9999.), [ring(2., theme.ring)]))
            });
            if disabled {
                if list.state.read(cx).dragged() == Some(&id) {
                    // It doesn't hear any more when the pointer lets go.
                    let list = list.clone();
                    window.defer(cx, move |window, cx| list.release(window, cx));
                }
                let button = button
                    .cursor(gpui::CursorStyle::OperationNotAllowed)
                    .aria_disabled(true);
                return effect(button).opacity(0.4);
            }
            let (keys, moving) = (list.clone(), id.clone());
            let button = button
                .track_focus(&focus.tab_stop(true))
                .cursor(gpui::CursorStyle::OpenHand)
                .on_key_down(move |event, window, cx| {
                    let modifiers = event.keystroke.modifiers;
                    if modifiers.alt || modifiers.control || modifiers.platform {
                        return;
                    }
                    let to = match event.keystroke.key.as_str() {
                        "up" => SortableMove::Up,
                        "down" => SortableMove::Down,
                        "home" => SortableMove::First,
                        "end" => SortableMove::Last,
                        _ => return,
                    };
                    cx.stop_propagation();
                    keys.move_item(&moving, to, window, cx);
                });
            let drag = move |event: &crate::interaction::DragEvent,
                             window: &mut Window,
                             cx: &mut App| {
                let [x, y] = [event.position.x, event.position.y].map(f32::from);
                match event.phase {
                    DragPhase::Start => {
                        let now = motion::now(cx);
                        list.state.update(cx, |state, _| {
                            state.press(&id, [x, y], now);
                            // beUI's code moves the focus here, and a browser then shows a ring
                            // unless something without one had it.
                            let ringed = state.focused.take().is_none_or(|(_, ringed)| ringed);
                            state.focused = Some((id.clone(), ringed));
                        });
                    }
                    DragPhase::Move => list.moved_to([x, y], event.velocity.y.into(), window, cx),
                    DragPhase::End => list.release(window, cx),
                }
            };
            effect(draggable("drag", button, window, cx, drag))
        })
    }
}

/// The button that takes the last move back. Says so unless it is given children.
#[derive(IntoElement)]
pub struct SortableListUndo {
    list: List,
    disabled: bool,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl SortableListUndo {
    pub(super) fn new(list: List) -> Self {
        Self {
            list,
            disabled: false,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Dims the button and takes no presses. It does so by itself while there is no move to take
    /// back.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl ParentElement for SortableListUndo {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for SortableListUndo {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for SortableListUndo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let list = self.list;
        let disabled = self.disabled || list.disabled || !list.state.read(cx).can_undo();
        window.with_id("undo", |window| {
            let theme = *cx.theme();
            let focus = window
                .use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
                .read(cx)
                .clone();
            let ringed = focus_visible("ring", &focus, window, cx) && !disabled;
            let hover = pointer("pointer", window, cx);
            let color = if hover.hovered {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            let color = animated("color", color, Transition::CSS, window, cx);
            let mut button = hover
                .track(div().id("undo"))
                .relative()
                .flex()
                .items_center()
                .gap_1p5()
                .rounded_full()
                .px_2()
                .py_1()
                .type_xs()
                .text_color(color)
                .role(Role::Button)
                .aria_label(list.labels.undo.clone())
                .when(ringed, |this| {
                    this.child(box_shadow(px(9999.), [ring(2., theme.ring)]))
                });
            button.style().refine(&self.style);
            let button = if self.children.is_empty() {
                button
                    .child(lucide::UNDO_2.px(13.))
                    .child(text(list.labels.undo.clone()))
            } else {
                button.children(self.children)
            };
            let button = if disabled {
                button.aria_disabled(true)
            } else {
                button
                    .track_focus(&focus)
                    .cursor_pointer()
                    .on_click(move |_, window, cx| list.undo(window, cx))
            };
            let button = effect(button).opacity(if disabled { 0.4 } else { 1. });
            // A line of text in a browser reaches a pixel further down than the button in it.
            div().flex().mt_4().pb(px(1.)).child(button)
        })
    }
}

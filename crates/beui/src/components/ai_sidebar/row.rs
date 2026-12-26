//! A row of the tree and its menu.

use super::{
    RenderIcon, RenderMenu, fill,
    marquee::marquee,
    state::{DropTarget, SidebarMoveDirection, Tree},
    tree::{Flat, SidebarDropPosition, SidebarResourceKind, find},
};
use crate::{
    field::field, interaction::focus_visible, overlay::Side, popover::MorphPopover, prelude::*,
    tooltip::Tooltip,
};
use gpui::{
    ClickEvent, Context, CursorStyle, FocusHandle, MouseButton, Pixels, Point, Render, Role,
};

/// What is dragged: a row of the sidebar with this id.
pub(super) struct Dragged {
    sidebar: gpui::EntityId,
    pub(super) id: SharedString,
}

/// What follows the pointer.
struct Ghost {
    row: Flat,
    width: Pixels,
}

impl Render for Ghost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let row = div()
            .w(self.width)
            .h_9()
            .flex()
            .items_center()
            .gap_2p5()
            .pl(indent(self.row.depth))
            .pr_3()
            .rounded(px(12.))
            .bg(theme.muted)
            .font_family(crate::font::SANS)
            .type_sm()
            .text_color(theme.foreground)
            .child(icon(self.row.item.kind, false).size_4())
            .child(
                div()
                    .min_w_0()
                    .child(text(self.row.item.label.clone()).truncate()),
            );
        effect(row).opacity(0.7)
    }
}

/// The height of a row, and how far the next one is below it.
pub(super) fn sizes(window: &Window) -> (Pixels, Pixels) {
    let rem = window.rem_size();
    (rem * 2.25, rem * 2.375)
}

fn indent(depth: usize) -> Pixels {
    px(12. + depth as f32 * 16.)
}

fn icon(kind: SidebarResourceKind, expanded: bool) -> Icon {
    match kind {
        SidebarResourceKind::Folder | SidebarResourceKind::Project if expanded => {
            lucide::FOLDER_OPEN
        }
        SidebarResourceKind::Folder | SidebarResourceKind::Project => lucide::FOLDER,
        SidebarResourceKind::Bookmark => lucide::BOOKMARK,
        SidebarResourceKind::File => lucide::FILE_TEXT,
    }
}

/// Works the menu of one resource, for a menu of your own. Clone it into listeners.
#[derive(Clone)]
pub struct SidebarResourceMenu {
    tree: Tree,
    at: usize,
}

impl SidebarResourceMenu {
    fn id(&self) -> SharedString {
        self.tree.0.rows[self.at].item.id.clone()
    }

    /// Closes the menu. The focus goes back to the row.
    pub fn close(&self, window: &mut Window, cx: &mut App) {
        self.tree.set_menu(&self.id(), false, window, cx);
    }

    /// Closes the menu and lets the resource be given a new name in its row.
    pub fn rename(&self, window: &mut Window, cx: &mut App) {
        self.close(window, cx);
        self.tree.rename(self.at, window, cx);
    }

    /// Whether the resource can move that way from where it is.
    pub fn can_move(&self, direction: SidebarMoveDirection) -> bool {
        self.tree.step(self.at, direction).is_some()
    }

    /// The name of the folder or project that [`SidebarMoveDirection::Into`] leads to.
    pub fn move_into_label(&self) -> Option<SharedString> {
        let step = self.tree.step(self.at, SidebarMoveDirection::Into)?;
        let folder = find(&self.tree.0.items, step.target_id.as_ref()?)?;
        Some(folder.label.clone())
    }

    /// Closes the menu and moves the resource, if it can go that way.
    pub fn go(&self, direction: SidebarMoveDirection, window: &mut Window, cx: &mut App) {
        self.close(window, cx);
        self.tree.go(self.at, direction, window, cx);
    }
}

pub(super) struct Row<'a> {
    pub tree: &'a Tree,
    pub at: usize,
    pub render_icon: Option<&'a RenderIcon>,
    pub render_menu: Option<&'a RenderMenu>,
}

impl Row<'_> {
    pub fn render(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = *cx.theme();
        let (tree, at) = (self.tree, self.at);
        let row = &tree.0.rows[at];
        let item = &row.item;
        let id = item.id.clone();
        let state = tree.0.state.read(cx);
        let expanded = state.expanded.contains(&id);
        let focused = state.focused.as_ref() == Some(&id);
        let menu_open = state.menu.as_ref() == Some(&id);
        let dragging = state.dragging.as_ref() == Some(&id);
        let drop = state.drop.as_ref();
        let drop = drop
            .filter(|drop| drop.id.as_ref() == Some(&id))
            .map(|drop| drop.position);
        let renaming = state.renaming.as_ref();
        let renaming = renaming
            .filter(|(renaming, _)| *renaming == id)
            .map(|(_, field)| field.clone());
        let focus = state.focus.clone();
        let folder = item.can_contain();
        let active = !folder && tree.0.active.as_ref() == Some(&id);
        window.with_id(id.clone(), |window| {
            let pointer = pointer("pointer", window, cx);
            let ringed = focused && focus_visible("ring", &focus, window, cx);
            let inside = drop == Some(SidebarDropPosition::Inside);
            let lit = active || pointer.hovered || menu_open;
            let background = match (inside || menu_open, ringed) {
                (false, true) => alpha(theme.muted, 0.7),
                _ if lit || inside => theme.muted,
                _ => gpui::transparent_black(),
            };
            let color = if lit {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            let background = animated("background", background, Transition::CSS, window, cx);
            let color = animated("color", color, Transition::CSS, window, cx);
            let bounds = bounds_tracker("bounds", window, cx);

            let symbol = match self.render_icon {
                Some(render) => render(item, window, cx),
                None => icon(item.kind, expanded).size_4().into_any_element(),
            };
            let symbol = div()
                .flex()
                .flex_none()
                .size_5()
                .items_center()
                .justify_center()
                .child(symbol);
            let line = |bottom: bool| {
                div()
                    .absolute()
                    .left_2()
                    .right_2()
                    .h_0p5()
                    .rounded_full()
                    .bg(theme.primary)
                    .map(|this| {
                        if bottom {
                            this.bottom(px(-2.))
                        } else {
                            this.top(px(-2.))
                        }
                    })
            };
            let mut element = div()
                .id(id.clone())
                .relative()
                .flex()
                .min_h_9()
                .min_w_0()
                .items_center()
                .gap_2p5()
                .pl(indent(row.depth))
                .pr_3()
                .rounded(px(12.))
                .type_sm()
                .bg(background)
                .text_color(color)
                .role(Role::TreeItem)
                .aria_label(item.label.clone())
                .aria_level(row.depth + 1)
                .map(|this| {
                    if folder {
                        this.aria_expanded(expanded)
                    } else {
                        this.aria_selected(active)
                    }
                })
                .when(item.disabled, |this| this.aria(|node| node.set_disabled()))
                .child(bounds.probe())
                .when(inside, |this| {
                    this.child(box_shadow(px(12.), [ring(1., alpha(theme.primary, 0.45))]))
                })
                .when(ringed, |this| {
                    this.child(box_shadow(px(12.), [ring(2., theme.ring).inset()]))
                })
                .when(drop == Some(SidebarDropPosition::Before), |this| {
                    this.child(line(false))
                })
                .child(symbol);
            element = match &renaming {
                Some(state) => element.child(self.name_field(state, window, cx)),
                None => {
                    let running = pointer.hovered || menu_open;
                    element.child(marquee(item.label.clone(), running, window, cx))
                }
            };
            if renaming.is_none() && !item.disabled {
                element = element.child(self.actions(pointer.hovered, menu_open, window, cx));
            }
            if drop == Some(SidebarDropPosition::After) {
                element = element.child(line(true));
            }
            if focused {
                element = element.track_focus(&focus.tab_index(0).tab_stop(true));
            }
            let element = self.listen(pointer.track(element), &bounds, renaming.is_some(), cx);
            let opacity = match (dragging, item.disabled) {
                (true, _) => 0.4,
                (_, true) => 0.45,
                _ => 1.,
            };
            effect(element).opacity(opacity).into_any_element()
        })
    }

    fn listen(
        &self,
        element: gpui::Stateful<gpui::Div>,
        bounds: &crate::interaction::BoundsTracker,
        renaming: bool,
        cx: &App,
    ) -> gpui::Stateful<gpui::Div> {
        let (tree, at) = (self.tree, self.at);
        let row = &tree.0.rows[at];
        let id = row.item.id.clone();
        let sidebar = tree.0.state.entity_id();
        let (press, click, keys) = (tree.clone(), tree.clone(), tree.clone());
        let folder = row.item.can_contain();
        let pressed = id.clone();
        let element = element
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                press.focus_row(&pressed, window, cx);
                window.prevent_default();
            })
            .on_key_down(move |event, window, cx| {
                // Keys in the menu, which hangs in the tree by its row, are its own.
                let focus = keys.0.state.read(cx).focus.clone();
                if focus.is_focused(window) && keys.key(at, &event.keystroke, window, cx) {
                    cx.stop_propagation();
                }
            });
        if row.item.disabled {
            return element.cursor(CursorStyle::OperationNotAllowed);
        }
        let element = element.cursor(CursorStyle::PointingHand).on_click(
            move |event: &ClickEvent, window, cx| {
                // Enter and Space come as keys.
                if matches!(event, ClickEvent::Keyboard(_)) {
                    return;
                }
                click.activate(at, window, cx);
                if event.click_count() == 2 && !folder {
                    click.rename(at, window, cx);
                }
            },
        );
        if renaming {
            return element;
        }
        let (drags, ghost) = (tree.clone(), row.clone());
        let width = bounds.get(cx).map_or(px(200.), |bounds| bounds.size.width);
        element.on_drag(Dragged { sidebar, id }, move |dragged, _, _, cx| {
            drags.update(cx, |state| state.dragging = Some(dragged.id.clone()));
            let row = ghost.clone();
            cx.new(|_| Ghost { row, width })
        })
    }

    fn name_field(
        &self,
        state: &gpui::Entity<crate::field::Field>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let label = &self.tree.0.rows[self.at].item.label;
        let name = fill(&self.tree.0.labels.rename_item, &[("item", label)]);
        let tree = self.tree.clone();
        let id = self.tree.0.rows[self.at].item.id.clone();
        div()
            .id("name")
            .relative()
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .mx_1()
            .h_7()
            .rounded_full()
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .px_3()
            .text_color(theme.foreground)
            .cursor(CursorStyle::IBeam)
            // Not a press on the row.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_key_down(move |event, window, cx| {
                // Typed text only reaches the field if other keys go on.
                if event.keystroke.key == "escape" {
                    tree.finish_rename(None, window, cx);
                    tree.focus_row(&id, window, cx);
                    cx.stop_propagation();
                }
            })
            .when(state.read(cx).is_focused(window), |this| {
                this.child(box_shadow(px(14.), [ring(2., theme.ring)]).border(1.))
            })
            .child(field(state).aria_label(name))
    }

    /// The button with the dots, and its menu.
    fn actions(
        &self,
        hovered: bool,
        open: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let (tree, at) = (self.tree.clone(), self.at);
        let item = &tree.0.rows[at].item;
        let name = fill(&tree.0.labels.actions, &[("item", &item.label)]);
        let id = item.id.clone();
        let first = window
            .use_keyed_state("first", cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let menu = SidebarResourceMenu {
            tree: tree.clone(),
            at,
        };
        let labels = tree.0.labels.clone();
        let own = self.render_menu.cloned();
        let item = item.clone();
        let to_first = first.clone();
        let popover = MorphPopover::new("menu")
            .side(Side::Bottom)
            .w(px(160.))
            .aria_label(name.clone())
            .p_2()
            .open(open)
            .on_open_change(move |open, window, cx| tree.set_menu(&id, open, window, cx))
            .on_open_auto_focus(move |window, cx| {
                window.focus(&to_first, cx);
                window.focus_next(cx);
            })
            .trigger(move |popover, window, cx| {
                let pointer = pointer("pointer", window, cx);
                let ringed = focus_visible("ring", &popover.focus_handle, window, cx);
                let shown = if hovered || open || ringed { 1. } else { 0. };
                let shown = animated("shown", shown, Transition::CSS, window, cx);
                let button = div()
                    .id("button")
                    .relative()
                    .flex()
                    .flex_none()
                    .size_7()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .cursor(CursorStyle::PointingHand)
                    .role(Role::Button)
                    .aria_label(name.clone())
                    .aria_expanded(open)
                    // The row's menu key opens it, so Tab doesn't stop here.
                    .track_focus(&popover.focus_handle.clone().tab_stop(false))
                    .when(pointer.hovered, |this| {
                        this.bg(alpha(theme.foreground, 0.05))
                    })
                    .when(ringed, |this| {
                        this.child(box_shadow(px(14.), [ring(2., theme.ring)]))
                    })
                    .child(lucide::ELLIPSIS.size_4());
                let tip = Tooltip::new("tip").side(Side::Top).disabled(open);
                tip.label(name)
                    .child(effect(pointer.track(button)).opacity(shown))
            })
            .content(move |_, window, cx| {
                let entries = match own {
                    Some(own) => own(&item, &menu, window, cx),
                    None => entries(&menu, &labels, window, cx),
                };
                // The first thing in it that can take the focus comes right after this.
                div()
                    .child(div().track_focus(&first.tab_index(0)))
                    .child(entries)
            });
        div()
            .id("actions")
            .flex_none()
            // Not a press on the row.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(popover)
    }
}

/// Where in a row, from 0 to 1, the pointer means which place. The middle of a folder is inside.
fn drop_position(part: f32, folder: bool) -> SidebarDropPosition {
    if folder && (0.25..=0.75).contains(&part) {
        SidebarDropPosition::Inside
    } else if part < 0.5 {
        SidebarDropPosition::Before
    } else {
        SidebarDropPosition::After
    }
}

/// How close to the edge of what scrolls a drag makes it scroll, as in Chrome, and after how long.
const EDGE: f32 = 20.;
const EDGE_DELAY: f64 = 0.2;

/// How far to scroll in a frame of 16ms with a drag at `y` in a box from `top` to `bottom`.
fn creep(y: f32, top: f32, bottom: f32) -> f32 {
    if !(top..=bottom).contains(&y) {
        0.
    } else if y < top + EDGE {
        y - top - EDGE
    } else {
        (y - bottom + EDGE).max(0.)
    }
}

impl Tree {
    /// Finds out what the pointer `at` would drop `id` on, and says whether that has changed.
    pub(super) fn aim(
        &self,
        id: &SharedString,
        at: Point<Pixels>,
        window: &Window,
        cx: &mut App,
    ) -> bool {
        let Some(rows) = self.0.bounds.get(cx) else {
            return false;
        };
        let (height, step) = sizes(window);
        let nth = ((at.y - rows.top()) / step).max(0.);
        let target = match self.0.rows.get(nth as usize) {
            // Below the rows, where there is room while something is dragged.
            None => DropTarget {
                id: None,
                position: SidebarDropPosition::After,
            },
            Some(row) => {
                let source = find(&self.0.items, id);
                if source.is_none_or(|source| source.contains(&row.item.id)) {
                    // As in beUI the last target stays marked.
                    self.0.state.update(cx, |state, _| state.drops = false);
                    return false;
                }
                let part = nth.fract() * (step / height);
                if part > 1. {
                    return false;
                }
                DropTarget {
                    id: Some(row.item.id.clone()),
                    position: drop_position(part, row.item.can_contain() && !row.item.disabled),
                }
            }
        };
        self.0.state.update(cx, |state, _| {
            let target = Some(target);
            let changed = !state.drops || state.drop != target;
            (state.drop, state.drops) = (target, true);
            changed
        })
    }

    /// Scrolls while something is dragged near an edge. Call it on every render.
    pub(super) fn scroll_at_edges(&self, window: &mut Window, cx: &mut App) {
        let Some(scroll) = &self.0.scroll else {
            return;
        };
        let (at, view) = (window.mouse_position(), scroll.bounds());
        let [y, top, bottom] = [at.y, view.top(), view.bottom()].map(f32::from);
        let inside = (view.left()..view.right()).contains(&at.x);
        let by = if inside { creep(y, top, bottom) } else { 0. };
        let now = motion::now(cx);
        let state = self.0.state.read(cx);
        let Some(id) = state.dragging.clone().filter(|_| by != 0.) else {
            return self.0.state.update(cx, |state, _| state.edge = None);
        };
        let [since, last] = state.edge.unwrap_or([now; 2]);
        self.0
            .state
            .update(cx, |state, _| state.edge = Some([since, now]));
        if now - since > EDGE_DELAY {
            // Other rows are below the pointer than in the last frame.
            self.aim(&id, at, window, cx);
            let mut offset = scroll.offset();
            let frames = ((now - last) / 0.016).min(4.) as f32;
            let to = (offset.y - px(by * frames)).clamp(-scroll.max_offset().y, px(0.));
            if to == offset.y {
                return;
            }
            offset.y = to;
            scroll.set_offset(offset);
        }
        window.request_animation_frame();
    }

    /// Whether what is dragged is one of these resources.
    pub(super) fn owns(&self, dragged: &Dragged) -> bool {
        dragged.sidebar == self.0.state.entity_id()
    }

    /// Lets go of a resource where the last target was.
    pub(super) fn drop(&self, dragged: &Dragged, window: &mut Window, cx: &mut App) {
        if !self.owns(dragged) {
            return;
        }
        let target = self.0.state.update(cx, |state, cx| {
            cx.notify();
            state.dragging = None;
            state.drop.take().filter(|_| state.drops)
        });
        if let Some(DropTarget { id, position }) = target {
            let step = super::SidebarResourceMove {
                item_id: dragged.id.clone(),
                target_id: id,
                position,
            };
            self.perform(step, window, cx);
        }
    }
}

/// What a menu has unless the app draws its own.
fn entries(
    menu: &SidebarResourceMenu,
    labels: &super::AiSidebarLabels,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = *cx.theme();
    let into = menu.move_into_label().unwrap_or_default();
    let moves = [
        (
            SidebarMoveDirection::Up,
            lucide::ARROW_UP,
            labels.move_up.clone(),
        ),
        (
            SidebarMoveDirection::Down,
            lucide::ARROW_DOWN,
            labels.move_down.clone(),
        ),
        (
            SidebarMoveDirection::Into,
            lucide::FOLDER_INPUT,
            fill(&labels.move_into, &[("target", &into)]),
        ),
        (
            SidebarMoveDirection::Out,
            lucide::UNDO_2,
            labels.move_out.clone(),
        ),
    ];
    let moves: Vec<_> = moves
        .into_iter()
        .filter(|(direction, ..)| menu.can_move(*direction))
        .map(|(direction, icon, label)| {
            let menu = menu.clone();
            entry(("move", direction as usize), icon, label, window, cx)
                .on_click(move |_, window, cx| menu.go(direction, window, cx))
        })
        .collect();
    let rename = menu.clone();
    div()
        .child(
            entry("rename", lucide::PENCIL, labels.rename.clone(), window, cx)
                .on_click(move |_, window, cx| rename.rename(window, cx)),
        )
        .when(!moves.is_empty(), |this| {
            this.child(div().my_1().h_px().bg(theme.border))
        })
        .children(moves)
        .into_any_element()
}

fn entry(
    id: impl Into<ElementId>,
    icon: Icon,
    label: SharedString,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Stateful<gpui::Div> {
    let theme = *cx.theme();
    let id = id.into();
    window.with_id(id.clone(), |window| {
        let focus: FocusHandle = window
            .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let ringed = focus_visible("ring", &focus, window, cx);
        let pointer = pointer("pointer", window, cx);
        let background = if pointer.hovered || ringed {
            alpha(theme.foreground, 0.07)
        } else {
            gpui::transparent_black()
        };
        let background = animated("background", background, Transition::CSS, window, cx);
        let entry = div()
            .id(id)
            .relative()
            .flex()
            .h_8()
            .w_full()
            .items_center()
            .gap_2()
            .rounded_lg()
            .px_3()
            .type_xs()
            .text_color(theme.foreground)
            .bg(background)
            .cursor(CursorStyle::PointingHand)
            .role(Role::MenuItem)
            .aria_label(label.clone())
            .track_focus(&focus.tab_index(0).tab_stop(true))
            .when(ringed, |this| {
                this.child(box_shadow(px(8.), [ring(2., theme.ring)]))
            })
            .child(icon.size_3p5())
            .child(div().min_w_0().child(text(label).truncate()));
        pointer.track(entry)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_scrolls_faster_closer_to_the_edge() {
        let creep = |y| creep(y, 100., 500.);
        assert_eq!([creep(100.), creep(110.), creep(120.)], [-20., -10., 0.]);
        assert_eq!([creep(300.), creep(485.), creep(500.)], [0., 5., 20.]);
        assert_eq!([creep(99.), creep(501.)], [0., 0.]);
    }
}

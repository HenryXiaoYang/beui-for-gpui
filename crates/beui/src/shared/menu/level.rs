//! One open panel of rows: the menu itself or a submenu.

use super::{
    Highlight, MenuTone, Near, Part, Placement, Popup, Typeahead,
    entries::{Row, RowKind},
    item_row, placement, stand_in, step, typed,
};
use crate::{
    interaction::BoundsTracker,
    overlay::{Align, Side},
    prelude::*,
};
use gpui::{
    Bounds, DispatchPhase, Entity, FocusHandle, FontWeight, HoverListenerMode, KeyDownEvent,
    MouseMoveEvent, Orientation, Point, Role, ScrollHandle, Task, TextAlign, Toggled,
    accesskit::HasPopup,
};
use std::{rc::Rc, time::Duration};

/// Long enough to skip the submenus a pointer crosses on its way somewhere else.
const SUB_OPEN_DELAY: Duration = Duration::from_millis(100);
/// Seconds a pointer heading for an open submenu may cross sibling rows.
const SUB_GRACE: f64 = 0.3;

/// Whose look the rows have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MenuKind {
    Dropdown,
    Context,
}

/// Closes the menu or chooses a row. `true` when a key asked for it.
type ByKey = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// What all panels of a menu share.
pub(crate) struct Menu {
    pub kind: MenuKind,
    /// Closes all of it.
    pub close: ByKey,
    /// Played by checkbox and radio rows that leave the menu open.
    pub tick: Option<fn(&mut App)>,
    pub label: Option<SharedString>,
}

/// What gets the focus when a panel opens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Focus {
    #[default]
    First,
    Last,
    /// The panel, with no row picked yet.
    Panel,
    /// Nothing: the submenu was only hovered.
    None,
}

/// Asks a panel to take the focus. A new `turn` asks again.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Request {
    pub focus: Focus,
    pub turn: usize,
}

pub(crate) struct Level {
    /// Rows aren't focused themselves: the panel is, and `active` says which row it means.
    focus: FocusHandle,
    active: Option<ElementId>,
    /// The highlight glides after the pointer, and jumps after a key.
    glide: bool,
    /// Whether the active row shows a focus ring, as `:focus-visible` would.
    ring: bool,
    sub: Option<ElementId>,
    sub_request: Request,
    sub_instant: bool,
    /// The submenu that opens when the pointer has rested on its row, and what waits for that.
    pending: Option<(ElementId, Task<()>)>,
    /// The submenu's row that the pointer is on.
    over: Option<ElementId>,
    /// The corridor to an open submenu, and until when it counts.
    grace: Option<([Point<Pixels>; 3], f64)>,
    typeahead: Typeahead,
    scroll: ScrollHandle,
    near: Near,
    answered: Option<(usize, Request)>,
    /// Where the panel is.
    pub placement: Option<Placement>,
}

impl Level {
    pub(crate) fn state(focus: FocusHandle, window: &mut Window, cx: &mut App) -> Entity<Self> {
        window.use_keyed_state("level", cx, |_, _| Self {
            focus,
            active: None,
            glide: true,
            ring: false,
            sub: None,
            sub_request: Request::default(),
            sub_instant: false,
            pending: None,
            over: None,
            grace: None,
            typeahead: Typeahead::default(),
            scroll: ScrollHandle::new(),
            near: Near::default(),
            answered: None,
            placement: None,
        })
    }

    fn open_sub(&mut self, id: Option<ElementId>, focus: Focus, instant: bool) {
        self.sub = id;
        self.sub_instant = instant;
        self.sub_request = Request {
            focus,
            turn: self.sub_request.turn + 1,
        };
    }

    /// Makes `id` the active row, which closes a submenu that isn't its own.
    fn activate(&mut self, id: &ElementId) {
        self.active = Some(id.clone());
        if self.sub.is_some() && self.sub.as_ref() != Some(id) {
            self.open_sub(None, Focus::None, false);
        }
    }
}

/// Changes a level, and renders again if something that shows has changed.
fn change<T>(level: &Entity<Level>, cx: &mut App, f: impl FnOnce(&mut Level) -> T) -> T {
    level.update(cx, |level, cx| {
        let shown = |level: &Level| {
            let request = level.sub_request;
            (level.active.clone(), level.sub.clone(), request, level.ring)
        };
        let before = shown(level);
        let result = f(level);
        if shown(level) != before {
            cx.notify();
        }
        result
    })
}

/// A row as the keyboard sees it.
struct Target {
    id: ElementId,
    /// Its place among the panel's children.
    child: usize,
    text: SharedString,
    sub: bool,
    choose: ByKey,
}

/// A panel and its rows.
pub(crate) struct Body {
    pub menu: Rc<Menu>,
    pub level: Entity<Level>,
    pub entries: Vec<Part>,
    /// `false` while leaving, when nothing can be done with it any more.
    pub present: bool,
    /// Which opening of the panel this is, and what it was asked to focus.
    pub request: (usize, Request),
    pub parent: Option<Entity<Level>>,
    pub bounds: BoundsTracker,
    pub style: StyleRefinement,
}

impl Body {
    pub(crate) fn render(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let Self {
            menu,
            level,
            entries,
            present,
            request,
            parent,
            bounds,
            mut style,
        } = self;
        let theme = *cx.theme();
        let targets: Rc<[Target]> = entries
            .iter()
            .enumerate()
            .filter_map(|(child, entry)| match entry {
                Part::Row(row) if !row.disabled => Some(target(row, child, &menu, &level)),
                _ => None,
            })
            .collect();
        if present {
            answer(&level, request, &targets, window, cx);
            let sub = level.read(cx).sub.clone();
            if sub.is_some_and(|sub| !targets.iter().any(|it| it.sub && it.id == sub)) {
                // It is gone with its row, and the focus with it.
                level.update(cx, |level, _| level.open_sub(None, Focus::None, false));
                let focus = level.read(cx).focus.clone();
                window.defer(cx, move |window, cx| focus.focus(window, cx));
            }
        }

        let (active, glide, scroll) = {
            let level = level.read(cx);
            let shown = |id: &ElementId| targets.iter().any(|target| target.id == *id);
            // A context menu drops the highlight as it closes. A dropdown's leaves with it.
            let kept = present || menu.kind == MenuKind::Dropdown;
            let active = level.active.clone().filter(|id| kept && shown(id));
            (active, level.glide, level.scroll.clone())
        };
        // Opened at another point, a context menu starts over with its highlight in place.
        let opening = match menu.kind {
            MenuKind::Dropdown => 0,
            MenuKind::Context => request.0 + request.1.turn,
        };
        let id = ("highlight", opening);
        let highlight = Highlight::new(id, active.clone(), !glide, window, cx);
        let heights = entries.iter().map(usual_height).collect::<Vec<_>>();
        let sub = level.read(cx).sub.clone();
        level.update(cx, |level, _| {
            let at = targets
                .iter()
                .find(|target| Some(&target.id) == active.as_ref());
            let at = at.map(|target| target.child);
            let count = entries.len();
            level
                .near
                .update(count, at, |row| heights[row], &scroll, window);
        });
        if level.read(cx).near.is_long() {
            // The rows to build were chosen before the list scrolls to the active one.
            let (scrolls, before) = (scroll.clone(), scroll.offset());
            window.defer(cx, move |window, _| {
                if scrolls.offset() != before {
                    window.refresh();
                }
            });
        }
        let rows: Vec<AnyElement> = entries
            .into_iter()
            .enumerate()
            .map(|(child, entry)| match entry {
                // A submenu belongs to its row, wherever that has scrolled to.
                entry
                    if !level.read(cx).near.builds(child)
                        && !matches!(&entry, Part::Row(row) if sub.as_ref() == Some(&row.id)) =>
                {
                    let height = level.read(cx).near.height(child, |row| heights[row]);
                    stand_in(height).into_any_element()
                }
                Part::Row(row) => {
                    let choose = targets
                        .binary_search_by_key(&child, |target| target.child)
                        .ok()
                        .map(|at| &targets[at]);
                    let scene = Scene {
                        menu: &menu,
                        level: &level,
                        panel: &bounds,
                        highlight: &highlight,
                        active: active.as_ref() == Some(&row.id),
                        present,
                        choose: choose.map(|target| target.choose.clone()),
                    };
                    scene.row(*row, window, cx)
                }
                Part::Label {
                    text: words,
                    inset,
                    style,
                } => {
                    let words = match menu.kind {
                        MenuKind::Dropdown => text(words),
                        MenuKind::Context => text(words.to_uppercase()).tracking(0.12),
                    };
                    label(menu.kind, words.id(("label", child)), inset, &style, cx)
                }
                Part::Separator(style) => {
                    let mut line = div()
                        .flex_none()
                        .h(px(1.))
                        .mx(px(-8.))
                        .my_1()
                        .bg(theme.border);
                    line.style().refine(&style);
                    line.into_any_element()
                }
                Part::Element(element) => element,
            })
            .collect();

        // The panel keeps its border and shadow still, so its padding belongs to what scrolls.
        let padding = std::mem::take(&mut style.padding);
        let mut list = div()
            .id("rows")
            .flex()
            .flex_col()
            .min_h_0()
            .p_2()
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .children(rows);
        list.style().padding.refine(&padding);
        // Rows only reach the rounded corners when there are too many of them.
        let mut list = effect(list).rounded(px(15.));
        if scroll.max_offset().y > px(0.) {
            list = list.clip();
        }

        let focus = level.read(cx).focus.clone();
        let mut panel = div()
            .id("panel")
            .relative()
            .flex()
            .flex_col()
            .max_h_full()
            .rounded(px(16.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            // It hangs in the tree under its trigger, whose text style it must not take.
            .font_family(crate::font::SANS)
            .font_weight(FontWeight::NORMAL)
            .text_align(TextAlign::Left)
            .type_base()
            .text_color(theme.foreground)
            .role(Role::Menu)
            .aria_orientation(Orientation::Vertical)
            .when_some(menu.label.clone(), |this, label| this.aria_label(label))
            .track_focus(&focus)
            .map(|this| match menu.kind {
                MenuKind::Dropdown => {
                    let shadow = shadow(0., 8., 24., -8., gpui::black().opacity(0.16));
                    this.min_w(px(192.))
                        .child(box_shadow(px(16.), [shadow]).border(1.))
                }
                MenuKind::Context => this.min_w(px(224.)),
            })
            // Positioned children sit inside the border, which is part of the panel too.
            .child(div().absolute().inset(px(-1.)).child(bounds.probe()))
            .child(list);
        panel.style().refine(&style);
        if !present {
            return panel.into_any_element();
        }

        let (moved, left) = (level.clone(), level.clone());
        let (hovered, clears) = (parent.clone(), menu.kind == MenuKind::Dropdown);
        panel
            .occlude()
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .on_mouse_move(move |_, _, cx| moved.update(cx, |level, _| level.glide = true))
            .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
            .on_hover(move |over, window, cx| {
                if *over {
                    if let Some(parent) = &hovered {
                        parent.update(cx, |parent, _| parent.grace = None);
                    }
                    return;
                }
                // Leaving the panel drops the highlight, unless the row it sits on owns the open
                // submenu the pointer is heading into.
                let focused = left.read(cx).focus.is_focused(window);
                if clears && focused {
                    change(&left, cx, |level| {
                        if level.sub.is_none() {
                            level.active = None;
                        }
                    });
                }
            })
            .on_key_down(move |event, window, cx| {
                // Keys of a submenu come by here too. Each panel answers only for its own.
                if level.read(cx).focus.is_focused(window)
                    && key(event, &menu, &level, parent.as_ref(), &targets, window, cx)
                {
                    cx.stop_propagation();
                }
            })
            .into_any_element()
    }
}

/// How high an entry usually is, until it has been seen.
fn usual_height(entry: &Part) -> f32 {
    match entry {
        Part::Separator(_) => 9.,
        Part::Label { .. } => 28.,
        _ => 32.,
    }
}

fn target(row: &Row, child: usize, menu: &Rc<Menu>, level: &Entity<Level>) -> Target {
    let sub = matches!(row.kind, RowKind::Sub { .. });
    let choose: ByKey = if sub {
        let (level, id) = (level.clone(), row.id.clone());
        Rc::new(move |by_key, _, cx| {
            change(&level, cx, |level| {
                level.pending = None;
                level.open_sub(Some(id.clone()), Focus::First, by_key);
            });
        })
    } else {
        let stays = menu.kind == MenuKind::Dropdown && !matches!(row.kind, RowKind::Item);
        let close = row.close_on_select.unwrap_or(!stays);
        // A choice that closes the menu sounds through the close sweep instead.
        let ticks = match &row.kind {
            RowKind::Checkbox(_) => !close,
            RowKind::Radio { checked, .. } => !close && !checked,
            _ => false,
        };
        let tick = menu.tick.filter(|_| ticks);
        let (menu, action) = (menu.clone(), row.action.clone());
        Rc::new(move |by_key, window, cx| {
            if let Some(tick) = tick {
                tick(cx);
            }
            if let Some(action) = &action {
                action(window, cx);
            }
            if close {
                // How a context menu was opened decides how it goes after a row.
                (menu.close)(by_key && menu.kind == MenuKind::Dropdown, window, cx);
            }
        })
    };
    Target {
        id: row.id.clone(),
        child,
        text: row.text.clone().unwrap_or_default(),
        sub,
        choose,
    }
}

/// Takes the focus if the panel was asked to since it last did.
fn answer(
    level: &Entity<Level>,
    request: (usize, Request),
    targets: &[Target],
    window: &mut Window,
    cx: &mut App,
) {
    let ring = window.last_input_was_keyboard();
    let focus = level.update(cx, |level, _| {
        if level.answered == Some(request) {
            return None;
        }
        level.answered = Some(request);
        let target = match request.1.focus {
            Focus::None => return None,
            Focus::Panel => None,
            Focus::First => targets.first(),
            Focus::Last => targets.last(),
        };
        if let Some(target) = target {
            level.scroll.scroll_to_item(target.child);
        }
        level.active = target.map(|target| target.id.clone());
        level.ring = ring;
        Some(level.focus.clone())
    });
    if let Some(focus) = focus {
        // It has to be in the window before it can take the focus.
        window.defer(cx, move |window, cx| focus.focus(window, cx));
    }
}

/// Handles a key for the focused panel, and says whether it used it.
fn key(
    event: &KeyDownEvent,
    menu: &Menu,
    level: &Entity<Level>,
    parent: Option<&Entity<Level>>,
    targets: &[Target],
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let key = event.keystroke.key.as_str();
    let now = motion::now(cx);
    let active = level.read(cx).active.clone();
    let at = targets
        .iter()
        .position(|target| Some(&target.id) == active.as_ref());
    let current = at.and_then(|at| targets.get(at));
    if let Some(row) = current.filter(|row| row.sub)
        && matches!(key, "right" | "enter" | "space")
    {
        (row.choose)(true, window, cx);
        return true;
    }
    level.update(cx, |level, _| level.glide = false);
    if let Some(parent) = parent.filter(|_| key == "left") {
        change(parent, cx, |parent| {
            parent.open_sub(None, Focus::None, true)
        });
        parent.read(cx).focus.clone().focus(window, cx);
        return true;
    }
    if key == "tab" {
        (menu.close)(true, window, cx);
        return true;
    }
    let mut next = step(key, at, targets.len());
    if next.is_none()
        && let Some(typed) = typed(event)
    {
        let texts: Vec<_> = targets.iter().map(|target| target.text.clone()).collect();
        next = change(level, cx, |level| {
            level.typeahead.find(typed, now, &texts, at)
        });
    }
    if let Some(row) = next.and_then(|next| targets.get(next)) {
        change(level, cx, |level| {
            level.ring = true;
            level.activate(&row.id);
            level.scroll.scroll_to_item(row.child);
        });
        return true;
    }
    match current.filter(|_| matches!(key, "enter" | "space")) {
        Some(row) => {
            (row.choose)(true, window, cx);
            true
        }
        None => matches!(key, "up" | "down" | "home" | "end"),
    }
}

/// What a row needs to know of its panel.
struct Scene<'a> {
    menu: &'a Rc<Menu>,
    level: &'a Entity<Level>,
    panel: &'a BoundsTracker,
    highlight: &'a Highlight,
    active: bool,
    present: bool,
    /// `None` when the row is disabled.
    choose: Option<ByKey>,
}

impl Scene<'_> {
    fn row(self, row: Row, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = *cx.theme();
        let dropdown = self.menu.kind == MenuKind::Dropdown;
        let destructive = row.tone == MenuTone::Destructive;
        let color = if destructive {
            theme.destructive
        } else {
            theme.foreground
        };
        let icon_color = if dropdown && !destructive {
            theme.muted_foreground
        } else {
            color
        };
        let highlight = if destructive {
            alpha(theme.destructive, 0.1)
        } else {
            alpha(theme.foreground, 0.07)
        };
        let ring_color = {
            let level = self.level.read(cx);
            let ringed = !dropdown && self.active && level.ring && level.focus.is_focused(window);
            ringed.then(|| alpha(theme.foreground, 0.15))
        };
        let id = row.id.clone();
        let is_sub = matches!(row.kind, RowKind::Sub { .. });
        window.with_id(id.clone(), |window| {
            let checked = match &row.kind {
                RowKind::Checkbox(checked) | RowKind::Radio { checked, .. } => Some(*checked),
                _ => None,
            };
            let mark = checked.map(|checked| {
                let radio = matches!(row.kind, RowKind::Radio { .. });
                check(self.menu.kind, radio, checked, icon_color, window, cx)
            });
            let mut element = item_row(id.clone())
                .text_color(color)
                .when_some(ring_color, |this, color| {
                    this.child(box_shadow(px(8.), [ring(2., color)]))
                })
                .child(self.highlight.behind(&id, highlight))
                .map(|this| {
                    if dropdown {
                        this.gap_2()
                    } else {
                        this.gap_2p5()
                            .when(!row.disabled, |this| this.cursor_pointer())
                    }
                })
                .when(row.inset, |this| this.pl_9())
                .role(match &row.kind {
                    RowKind::Checkbox(_) => Role::MenuItemCheckBox,
                    RowKind::Radio { .. } => Role::MenuItemRadio,
                    _ => Role::MenuItem,
                })
                .when_some(row.text, |this, text| this.aria_label(text))
                .when_some(checked, |this, checked| {
                    this.aria_toggled(if checked {
                        Toggled::True
                    } else {
                        Toggled::False
                    })
                })
                .when_some(row.shortcut.clone(), |this, keys| {
                    this.aria_keyshortcuts(keys)
                })
                .aria({
                    let disabled = row.disabled;
                    let sub = matches!(row.kind, RowKind::Sub { .. });
                    move |node| {
                        if disabled {
                            node.set_disabled();
                        }
                        if sub {
                            node.set_has_popup(HasPopup::Menu);
                        }
                    }
                })
                .when(self.active, |this| this.aria_active_descendant())
                .children(row.icon.map(|icon| icon.size_4().text_color(icon_color)))
                .children(row.children)
                .children(row.shortcut.map(|keys| {
                    div()
                        .ml_auto()
                        .pl_4()
                        .text_color(theme.muted_foreground)
                        .map(|this| {
                            if dropdown {
                                this.type_xs()
                            } else {
                                this.type_px(11., 11. * 20. / 14.).medium()
                            }
                        })
                        .child(shortcut(&keys))
                }))
                .children(mark);
            if let RowKind::Sub {
                entries,
                style,
                gap,
            } = row.kind
            {
                let open = self.present && self.level.read(cx).sub.as_ref() == Some(&id);
                element = element.aria_expanded(open).child(
                    lucide::CHEVRON_RIGHT
                        .size_4()
                        .text_color(icon_color)
                        .ml_auto(),
                );
                let sub = bounds_tracker("sub", window, cx);
                if self.present {
                    let level = self.level.clone();
                    element = element.child(watch_leave(level, id.clone(), sub.clone()));
                }
                element = self.sub(element, open, entries, *style, gap, sub, window, cx);
            }
            element.style().refine(&row.style);
            let element = self.input(element, id, is_sub);
            effect(element)
                .opacity(match (row.disabled, dropdown) {
                    (false, _) => 1.,
                    (true, true) => 0.5,
                    (true, false) => 0.4,
                })
                .into_any_element()
        })
    }

    /// Adds the submenu that belongs to the row.
    #[allow(clippy::too_many_arguments)]
    fn sub(
        &self,
        row: gpui::Stateful<gpui::Div>,
        open: bool,
        entries: Vec<Part>,
        style: StyleRefinement,
        gap: Pixels,
        bounds: BoundsTracker,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::Stateful<gpui::Div> {
        let anchor = bounds_tracker("row", window, cx);
        let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
        let row = row.child(anchor.probe());
        let panel = self.panel.clone();
        let popup = Popup {
            menu: self.menu.clone(),
            entries,
            open,
            instant: self.level.read(cx).sub_instant,
            request: self.level.read(cx).sub_request,
            focus: focus.read(cx).clone(),
            parent: Some(self.level.clone()),
            bounds,
            // The gap counts from the edge of the parent panel, not from the row inside it, so
            // the two panels never touch.
            anchor: Rc::new(move |cx| {
                let (row, panel) = (anchor.get(cx)?, panel.get(cx)?);
                Some(Bounds::new(
                    point(panel.left(), row.top()),
                    size(panel.size.width, row.size.height),
                ))
            }),
            side: Side::Right,
            align: Align::Start,
            gap,
            style,
        };
        row.children(popup.render(window, cx))
    }

    /// Lets the pointer use the row.
    fn input(
        self,
        row: gpui::Stateful<gpui::Div>,
        id: ElementId,
        is_sub: bool,
    ) -> gpui::Stateful<gpui::Div> {
        let disabled = self.choose.is_none();
        if !self.present || (disabled && self.menu.kind == MenuKind::Context) {
            return row;
        }
        let level = self.level.clone();
        row.on_mouse_move(move |event, window, cx| {
            let now = motion::now(cx);
            let crossing = level.update(cx, |level, _| {
                let grace = level.grace.take();
                level.grace = grace.filter(|(corridor, until)| {
                    now < *until && placement::inside(event.position, corridor)
                });
                level.grace.is_some()
            });
            // On the way to an open submenu, crossing this row changes nothing.
            if crossing {
                return;
            }
            let focus = level.read(cx).focus.clone();
            if disabled {
                if level.read(cx).sub.is_some() {
                    // Or it would stay in the submenu that closes.
                    focus.focus(window, cx);
                }
                change(&level, cx, |level| {
                    if level.sub.is_some() {
                        level.open_sub(None, Focus::None, false);
                    }
                    if focus.is_focused(window) {
                        level.active = None;
                    }
                });
                return;
            }
            change(&level, cx, |level| level.activate(&id));
            focus.focus(window, cx);
            if is_sub {
                rest_on_sub(&level, &id, cx);
            }
        })
        .when_some(self.choose, |this, choose| {
            this.on_click(move |_, window, cx| choose(false, window, cx))
        })
    }
}

/// Opens the submenu of `id` once the pointer has rested on its row.
fn rest_on_sub(level: &Entity<Level>, id: &ElementId, cx: &mut App) {
    level.update(cx, |level, cx| {
        level.over = Some(id.clone());
        let waiting = level.pending.as_ref().is_some_and(|(row, _)| row == id);
        if waiting || level.sub.as_ref() == Some(id) {
            return;
        }
        let wait = cx.spawn(async move |level, cx| {
            cx.background_executor().timer(SUB_OPEN_DELAY).await;
            level
                .update(cx, |level, cx| {
                    if let Some((row, _)) = level.pending.take() {
                        level.open_sub(Some(row), Focus::None, false);
                        cx.notify();
                    }
                })
                .ok();
        });
        level.pending = Some((id.clone(), wait));
    });
}

/// Notices the pointer leaving a submenu's row before any other row hears of the move, and leaves
/// a corridor from there to the submenu's near edge, so that a diagonal path across the rows below
/// does not close it.
fn watch_leave(level: Entity<Level>, id: ElementId, sub: BoundsTracker) -> impl IntoElement {
    let listen = move |row: Bounds<Pixels>, _, window: &mut Window, _: &mut App| {
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
            let at = event.position;
            if phase != DispatchPhase::Capture
                || row.contains(&at)
                || level.read(cx).over.as_ref() != Some(&id)
            {
                return;
            }
            let (now, sub) = (motion::now(cx), sub.get(cx));
            level.update(cx, |level, _| {
                level.over = None;
                level.pending = level.pending.take().filter(|(row, _)| *row != id);
                if let Some(sub) = sub.filter(|_| level.sub.as_ref() == Some(&id)) {
                    let right = sub.left() >= at.x;
                    let edge = if right { sub.left() } else { sub.right() };
                    let back = px(if right { -5. } else { 5. });
                    let corridor = [
                        point(at.x + back, at.y),
                        point(edge, sub.top()),
                        point(edge, sub.bottom()),
                    ];
                    level.grace = Some((corridor, now + SUB_GRACE));
                }
            });
        });
    };
    gpui::canvas(|_, _, _| {}, listen).cover()
}

/// The keys of a shortcut. Symbols such as ⌘ aren't in beUI's font, and Chrome takes them from the
/// system's own, while GPUI may settle on any font that has them.
fn shortcut(keys: &str) -> crate::text::Text {
    let spans = keys.split_inclusive(|_| true).map(|key| {
        let symbol = !key.is_ascii() && !key.chars().all(char::is_alphanumeric);
        let key = span(key.to_string());
        if symbol {
            key.family(".SystemUIFont")
        } else {
            key
        }
    });
    let tracking = crate::text::tracking::WIDE;
    rich_text(spans).nowrap().tracking(tracking)
}

/// The check at the end of a row, never before the label.
fn check(
    kind: MenuKind,
    radio: bool,
    checked: bool,
    color: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let reduce = motion::reduced_motion(cx);
    let (transition, small) = match (kind, radio, reduce) {
        // A plain fade in CSS, which reduced motion leaves alone.
        (MenuKind::Context, true, _) => (Transition::CSS, 1.),
        (MenuKind::Context, _, true) => (Transition::tween(0.08, Ease::CSS_OUT), 1.),
        (MenuKind::Context, _, false) => (motion::SPRING_PANEL, 0.75),
        (MenuKind::Dropdown, _, true) => (Transition::tween(0.1, Ease::CSS_OUT), 1.),
        (MenuKind::Dropdown, _, false) => (motion::SPRING_PANEL, 0.6),
    };
    let target = if checked { 1. } else { 0. };
    let progress = animated("check", target, transition, window, cx);
    let icon = lucide::CHECK.size_3p5().stroke_width(2.4).text_color(color);
    div()
        .ml_auto()
        .flex()
        .flex_none()
        .size_4()
        .items_center()
        .justify_center()
        .when(progress > 0., |this| {
            let scale = small + (1. - small) * progress;
            this.child(
                effect(icon)
                    .transform(crate::Transform::new().scale(scale))
                    .opacity(progress),
            )
        })
}

fn label(
    kind: MenuKind,
    words: crate::text::Text,
    inset: bool,
    style: &StyleRefinement,
    cx: &App,
) -> AnyElement {
    let label = div()
        .flex_none()
        .px_3()
        .medium()
        .text_color(cx.theme().muted_foreground)
        .when(inset, |this| this.pl_9());
    let mut label = match kind {
        MenuKind::Dropdown => label.py_1p5().type_xs(),
        MenuKind::Context => label.pt_1p5().pb_1().type_ratio(11.),
    }
    .child(words);
    label.style().refine(style);
    label.into_any_element()
}

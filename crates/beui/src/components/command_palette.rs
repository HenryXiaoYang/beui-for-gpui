//! Command Palette.

mod list;
mod search;
mod state;

use crate::{
    aria::announcement, field::field, interaction::focus_visible, modal::cycle_focus,
    overlay::overlay, prelude::*, scope::scoped,
};
use gpui::{Div, Entity, FocusHandle, KeyDownEvent, Stateful, WeakEntity};
use list::{List, empty};
use search::Searchable;
use state::{Palette, active_row};
use std::rc::Rc;

type OnSelect = Rc<dyn Fn(&mut Window, &mut App)>;
type OnOpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;
/// Runs the row at this place.
type Choose = Rc<dyn Fn(usize, &mut Window, &mut App)>;
/// Stores and reports the recent commands.
type Remember = Rc<dyn Fn(&WeakEntity<Palette>, Vec<SharedString>, &mut Window, &mut App)>;
type OnRecentsChange = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;

/// A command of a [`CommandPalette`].
pub struct CommandItem {
    id: SharedString,
    label: SharedString,
    group: Option<SharedString>,
    hint: Option<SharedString>,
    keywords: Vec<SharedString>,
    icon: Option<Icon>,
    badge: Option<AnyElement>,
    on_select: Option<OnSelect>,
}

impl CommandItem {
    /// `id` has to be unique in the palette. `label` is shown and searched.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            group: None,
            hint: None,
            keywords: Vec::new(),
            icon: None,
            badge: None,
            on_select: None,
        }
    }

    /// Heading the command is listed under, which is searched too. "Results" by default.
    pub fn group(mut self, group: impl Into<SharedString>) -> Self {
        self.group = Some(group.into());
        self
    }

    /// Shortcut shown as a key at the end of the row, such as "⌘K".
    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Other words that find this command. One of more than three words counts as a description,
    /// which only matches when nothing else does.
    pub fn keywords<K: Into<SharedString>>(
        mut self,
        keywords: impl IntoIterator<Item = K>,
    ) -> Self {
        self.keywords = keywords.into_iter().map(Into::into).collect();
        self
    }

    /// Shown before the label.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Shown after the label, such as a status tag.
    pub fn badge(mut self, badge: impl IntoElement) -> Self {
        self.badge = Some(badge.into_any_element());
        self
    }

    /// Called when the command is chosen, before the palette closes. Focus is back where it was by
    /// then, so `window.dispatch_action(..)` reaches what the user was working in.
    pub fn on_select(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    fn searchable(&self) -> Searchable<'_> {
        Searchable {
            id: &self.id,
            label: &self.label,
            group: self.group.as_ref(),
            keywords: &self.keywords,
        }
    }
}

/// A dialog that finds and runs commands from the keyboard, opened with ⌘K or Ctrl+K.
///
/// Typing filters the commands, the arrow keys move the active row while the field keeps focus,
/// Enter runs it, and Escape closes. Render it all the time, closed too: that is when it listens
/// for its shortcut. It covers the window wherever it is rendered, and takes no space there.
///
/// ```
/// # use beui::{command_palette::{CommandItem, CommandPalette}, prelude::*};
/// CommandPalette::new("commands").items([
///     CommandItem::new("home", "Go to Home")
///         .group("Navigation")
///         .icon(lucide::HOUSE)
///         .hint("G H")
///         .on_select(|_, _| println!("home")),
///     CommandItem::new("new", "Create document").group("Actions"),
/// ]);
/// ```
#[derive(IntoElement)]
pub struct CommandPalette {
    id: ElementId,
    items: Vec<CommandItem>,
    shortcut: SharedString,
    placeholder: SharedString,
    empty_message: SharedString,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OnOpenChange>,
    recent: bool,
    recent_limit: usize,
    default_recents: Vec<SharedString>,
    on_recents_change: Option<OnRecentsChange>,
    labels: CommandPaletteLabels,
    style: StyleRefinement,
}

/// The palette's other texts, for translation.
#[derive(Clone, Debug, PartialEq)]
pub struct CommandPaletteLabels {
    /// Names the scrim for assistive technology. "Close command palette" by default.
    pub close: SharedString,
    /// Names the dialog. "Command palette" by default.
    pub dialog: SharedString,
    /// Names the list. "Commands" by default.
    pub list: SharedString,
    /// Heading of the commands without a group. "Results" by default.
    pub results: SharedString,
    /// Beside the up and down keys at the bottom of the palette, "Navigate" by default.
    pub navigate: SharedString,
    /// Beside the Enter key at the bottom of the palette, "Select" by default.
    pub select: SharedString,
    /// Beside the Esc key at the bottom of the palette, "Close" by default.
    pub dismiss: SharedString,
    /// Heading of the recent commands. "Recent" by default.
    pub recent: SharedString,
    /// The button at the bottom that forgets the recent commands, "Clear recent" by default.
    pub clear_recent: SharedString,
}

impl Default for CommandPaletteLabels {
    fn default() -> Self {
        Self {
            close: "Close command palette".into(),
            dialog: "Command palette".into(),
            list: "Commands".into(),
            results: "Results".into(),
            navigate: "Navigate".into(),
            select: "Select".into(),
            dismiss: "Close".into(),
            recent: "Recent".into(),
            clear_recent: "Clear recent".into(),
        }
    }
}

impl CommandPalette {
    /// Closed and without commands; it opens with ⌘K or Ctrl+K. The recent commands and whether it
    /// is open are kept under `id`, so it must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            shortcut: "k".into(),
            placeholder: "Type a command or search…".into(),
            empty_message: "No results found.".into(),
            open: None,
            default_open: false,
            on_open_change: None,
            recent: false,
            recent_limit: 5,
            default_recents: Vec::new(),
            on_recents_change: None,
            labels: CommandPaletteLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Adds one command to search. For a whole list use [`items`](Self::items).
    pub fn item(self, item: CommandItem) -> Self {
        self.items([item])
    }

    /// The commands to search.
    pub fn items(mut self, items: impl IntoIterator<Item = CommandItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// ⌘ or Ctrl with this key opens and closes the palette. "k" by default; "" turns it off.
    pub fn shortcut(mut self, key: impl Into<SharedString>) -> Self {
        self.shortcut = key.into();
        self
    }

    /// Hint in the search field. "Type a command or search…" by default.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Shown when no command matches. "No results found." by default.
    pub fn empty_message(mut self, message: impl Into<SharedString>) -> Self {
        self.empty_message = message.into();
        self
    }

    /// Makes the caller decide whether the palette is open, from what
    /// [`on_open_change`](Self::on_open_change) reports.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether the palette starts open. Without effect together with [`open`](Self::open).
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Called when the shortcut, a choice, Escape or a click on the scrim opens or closes the
    /// palette.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Lists the commands people pick first, under "Recent", while the search is empty. They are
    /// remembered while the app runs; to keep them longer, save what
    /// [`on_recents_change`](Self::on_recents_change) reports and pass it to
    /// [`default_recents`](Self::default_recents).
    pub fn recent(mut self, recent: bool) -> Self {
        self.recent = recent;
        self
    }

    /// How many recent commands to keep. 5 by default.
    pub fn recent_limit(mut self, limit: usize) -> Self {
        self.recent_limit = limit;
        self
    }

    /// The ids of the recent commands to start with, newest first.
    pub fn default_recents<I: Into<SharedString>>(
        mut self,
        ids: impl IntoIterator<Item = I>,
    ) -> Self {
        self.default_recents = ids.into_iter().map(Into::into).collect();
        self
    }

    /// Called with the ids of the recent commands, newest first, when they change.
    pub fn on_recents_change(
        mut self,
        handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_recents_change = Some(Rc::new(handler));
        self
    }

    /// Replaces the texts that have no method of their own.
    pub fn labels(mut self, labels: CommandPaletteLabels) -> Self {
        self.labels = labels;
        self
    }
}

/// Styles the dialog panel.
impl Styled for CommandPalette {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Opened by a shortcut many times a day, so it reads as instant, and leaves a little faster.
const PANEL_IN: Transition = Transition::tween(0.18, Ease::OUT);
const PANEL_OUT: Transition = Transition::tween(0.14, Ease::OUT);
const DROP: f32 = 8.;

impl RenderOnce for CommandPalette {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        scoped(id, window, |window| {
            let layer = self.build(window, cx);
            layer.unwrap_or_else(|| gpui::Empty.into_any_element())
        })
    }
}

impl CommandPalette {
    fn build(&mut self, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        let recents = std::mem::take(&mut self.default_recents);
        let open = self.open.unwrap_or(self.default_open);
        let state = window.use_keyed_state("palette", cx, |window, cx| {
            Palette::new(open, recents, window, cx)
        });
        #[cfg(test)]
        tests::rendered(&state, cx);
        let open = self.open.unwrap_or_else(|| state.read(cx).open);
        let set_open = self.set_open(state.downgrade());
        state.update(cx, |state, cx| {
            state.follow(open, window, cx);
            state.shortcut = self.shortcut.clone();
            let set_open = set_open.clone();
            state.toggle = Some(Rc::new(move |window, cx| set_open(!open, window, cx)));
        });
        // A palette that is rendered open for the first time doesn't fade in.
        let (target, transition) = if open {
            (1., PANEL_IN)
        } else {
            (0., PANEL_OUT)
        };
        let progress = animated("panel", target, transition, window, cx);
        if !open && progress == 0. {
            return None;
        }

        let dim = if cx.theme().dark { 0.5 } else { 0.25 };
        let scrim = div()
            .id("scrim")
            .cover()
            .bg(alpha(gpui::black(), dim))
            .role(gpui::Role::Button)
            .aria_label(self.labels.close.clone())
            .when(open, |this| {
                let set_open = set_open.clone();
                this.on_click(move |_, window, cx| set_open(false, window, cx))
            });
        let panel = self.panel(open, &state, &set_open, window, cx);
        let view = window.viewport_size();
        let drop = if motion::reduced_motion(cx) {
            0.
        } else {
            DROP * (progress - 1.)
        };
        let layer = overlay(
            "layer",
            div()
                .size_full()
                .child(effect(scrim).opacity(progress))
                .child(
                    div()
                        .absolute()
                        .left_4()
                        .right_4()
                        .top(view.height * 0.18)
                        .flex()
                        .justify_center()
                        .child(
                            effect(panel)
                                .opacity(progress)
                                .transform(crate::Transform::new().translate(0., drop)),
                        ),
                ),
        );
        // It lets go of the pointer and the keyboard as soon as it starts to leave.
        let layer = if open {
            layer
                .modal()
                .on_dismiss(move |_, window, cx| set_open(false, window, cx))
        } else {
            layer
        };
        Some(layer.into_any_element())
    }

    fn set_open(&self, state: WeakEntity<Palette>) -> OnOpenChange {
        let (controlled, on_open_change) = (self.open.is_some(), self.on_open_change.clone());
        Rc::new(move |open, window, cx| {
            if !controlled {
                state
                    .update(cx, |state, cx| {
                        state.open = open;
                        cx.notify();
                    })
                    .ok();
            }
            if let Some(on_open_change) = &on_open_change {
                on_open_change(open, window, cx);
            }
        })
    }

    fn panel(
        &mut self,
        open: bool,
        state: &Entity<Palette>,
        set_open: &OnOpenChange,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let theme = *cx.theme();
        let (field_state, panel_focus) = {
            let state = state.read(cx);
            (state.field.clone(), state.panel.clone())
        };
        field_state.update(cx, |field, cx| {
            field.set_placeholder(self.placeholder.clone(), cx)
        });
        let field_focus = gpui::Focusable::focus_handle(field_state.read(cx), cx);
        let query = field_state.read(cx).text().to_string();

        let listing = state.update(cx, |state, _| self.listing(state, &query));
        let ids = listing.ids.clone();
        let height = listing
            .height
            .min(f32::from(window.viewport_size().height) * 0.55);

        let actions = self.items.iter_mut().map(|item| item.on_select.take());
        let actions: Rc<[Option<OnSelect>]> = actions.collect();
        let select: Choose = Rc::new({
            let (state, set_open) = (state.downgrade(), set_open.clone());
            let (ids, listing, remember) = (ids.clone(), listing.clone(), self.remember());
            move |row, window, cx| {
                let (Some(id), Some(item)) = (ids.get(row), listing.order.get(row)) else {
                    return;
                };
                let recents = state.read_with(cx, |state, _| state.recents.clone());
                if let (Some(remember), Ok(mut recents)) = (&remember, recents) {
                    recents.retain(|recent| recent != id);
                    recents.insert(0, id.clone());
                    remember(&state, recents, window, cx);
                }
                // The command acts where focus was, and a dialog it opens returns it there.
                state
                    .update(cx, |state, cx| state.give_focus_back(window, cx))
                    .ok();
                if let Some(on_select) = &actions[*item] {
                    on_select(window, cx);
                }
                set_open(false, window, cx);
            }
        });
        let active = state.update(cx, |state, _| {
            let at = active_row(&ids, &query, &state.cursor);
            if at.is_none() {
                state.cursor = None;
            }
            at.unwrap_or(0)
        });

        let list = if ids.is_empty() {
            empty(self.empty_message.clone(), &theme).into_any_element()
        } else {
            let list = List {
                listing: &listing,
                active,
                height,
                query: &query,
                select: &select,
            };
            self.list(list, open, state, window, cx)
        };
        let spoken = match listing.order.get(active) {
            Some(&nth) => self.items[nth].label.clone(),
            None => self.empty_message.clone(),
        };
        let header = div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap_3()
            .border_b_1()
            .border_color(theme.border)
            .px_4()
            .child(lucide::SEARCH.size_4().text_color(theme.muted_foreground))
            .child(
                div()
                    .h_12()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .type_sm()
                    .text_color(theme.foreground)
                    .cursor_text()
                    // The field is one line high; the space above and below it is part of it.
                    .on_mouse_down(gpui::MouseButton::Left, {
                        let focus = field_focus.clone();
                        move |_, window, cx| {
                            window.prevent_default();
                            focus.focus(window, cx);
                        }
                    })
                    .child(
                        field(&field_state)
                            .aria_label(self.placeholder.clone())
                            .combobox(true),
                    ),
            )
            // A leaving field would still take focus.
            .when(!open, |this| this.child(div().cover().occlude()));
        let clear = listing
            .has_recent
            .then(|| self.clear_recent(open, state, &field_focus, window, cx));

        let keys = {
            let (state, panel, ids) = (state.downgrade(), panel_focus.clone(), ids.clone());
            move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                let step = match event.keystroke.key.as_str() {
                    "down" => 1,
                    "up" => -1,
                    // Enter on a focused row or button presses that.
                    "enter" if field_focus.is_focused(window) => {
                        cx.stop_propagation();
                        return select(active, window, cx);
                    }
                    "tab" => return cycle_focus(event, &panel, window, cx),
                    _ => return,
                };
                cx.stop_propagation();
                let Some(last) = ids.len().checked_sub(1) else {
                    return;
                };
                state
                    .update(cx, |state, cx| {
                        let at = active_row(&ids, &query, &state.cursor).unwrap_or(0);
                        let to = at.saturating_add_signed(step).min(last);
                        state.cursor = Some((ids[to].clone(), query.clone()));
                        cx.notify();
                    })
                    .ok();
            }
        };
        let mut panel = div()
            .id("panel")
            .track_focus(&panel_focus)
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .max_w(px(576.))
            .rounded_2xl()
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .role(gpui::Role::Dialog)
            .aria_label(self.labels.dialog.clone())
            .aria(|node| node.set_modal())
            // Before the field, which moves its caret with the same keys.
            .when(open, |this| this.occlude().capture_key_down(keys))
            .child(
                box_shadow(
                    px(16.),
                    [shadow(0., 16., 48., -12., alpha(gpui::black(), 0.25))],
                )
                .border(1.),
            )
            .child(header)
            .child(announcement("active", spoken))
            .child(
                div()
                    .id("list")
                    .role(gpui::Role::ListBox)
                    .aria_label(self.labels.list.clone())
                    .flex_none()
                    .h(px(height))
                    .px_2()
                    .overflow_y_scroll()
                    .track_scroll(&state.read(cx).scroll)
                    .child(list),
            )
            .child(self.footer(clear, &theme));
        panel.style().refine(&self.style);
        panel
    }

    fn remember(&self) -> Option<Remember> {
        let (limit, on_change) = (self.recent_limit, self.on_recents_change.clone());
        self.recent.then(|| {
            Rc::new(
                move |state: &WeakEntity<Palette>,
                      mut recents: Vec<SharedString>,
                      window: &mut Window,
                      cx: &mut App| {
                    recents.truncate(limit);
                    state
                        .update(cx, |state, cx| {
                            state.recents.clone_from(&recents);
                            cx.notify();
                        })
                        .ok();
                    if let Some(on_change) = &on_change {
                        on_change(&recents, window, cx);
                    }
                },
            ) as Remember
        })
    }

    fn clear_recent(
        &self,
        open: bool,
        state: &Entity<Palette>,
        field: &FocusHandle,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let theme = *cx.theme();
        let pointer = pointer("clear-pointer", window, cx);
        let color = if pointer.hovered {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        let color = animated("clear-color", color, Transition::CSS, window, cx);
        let focus = handle("clear-focus", window, cx);
        let ringed = focus_visible("clear-ring", &focus, window, cx);
        let button = pointer
            .track(div().id("clear").track_focus(&focus.tab_stop(open)))
            .relative()
            .mx(px(-8.))
            .rounded_full()
            .px_2()
            .py_1()
            .cursor_pointer()
            .text_color(color)
            .role(gpui::Role::Button)
            .aria_label(self.labels.clear_recent.clone())
            .when(ringed, |this| {
                this.child(box_shadow(px(12.), [ring(2., theme.ring)]))
            })
            .child(text(self.labels.clear_recent.clone()).nowrap());
        let (state, field, remember) = (state.downgrade(), field.clone(), self.remember());
        button.when(open, |this| {
            this.on_click(move |_, window, cx| {
                if let Some(remember) = &remember {
                    remember(&state, Vec::new(), window, cx);
                }
                // The button goes away with the recent commands.
                field.focus(window, cx);
            })
        })
    }

    fn footer(&self, clear: Option<Stateful<Div>>, theme: &crate::Theme) -> Div {
        let hint = |id: &'static str, keys: &[&'static str], label: &SharedString| {
            let keys = keys.iter().map(|name| key(*name, 16. / 12., theme));
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap_1p5()
                .children(keys)
                .child(text(label.clone()).nowrap().id(id))
        };
        div()
            .flex()
            .flex_none()
            .h_10()
            .items_center()
            .gap_4()
            .border_t_1()
            .border_color(theme.border)
            .px_4()
            .type_xs()
            .text_color(theme.muted_foreground)
            .child(hint("navigate", &["↑", "↓"], &self.labels.navigate))
            .child(hint("select", &["↵"], &self.labels.select))
            .child(
                div()
                    .ml_auto()
                    .flex()
                    .items_center()
                    .gap_4()
                    .children(clear)
                    .child(hint("dismiss", &["Esc"], &self.labels.dismiss)),
            )
    }
}

/// A key cap. It keeps the ratio of line height to size of the text around it.
fn key(name: impl Into<SharedString>, ratio: f32, theme: &crate::Theme) -> Div {
    div()
        .flex()
        .flex_none()
        .h_5()
        .min_w_5()
        .items_center()
        .justify_center()
        .rounded_md()
        .border_1()
        .border_color(theme.border)
        .px_1()
        .type_px(11., 11. * ratio)
        .text_color(theme.muted_foreground)
        .child(text(name).nowrap())
}

fn handle(id: &'static str, window: &mut Window, cx: &mut App) -> FocusHandle {
    window
        .use_keyed_state(id, cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone()
}

#[cfg(test)]
mod tests;

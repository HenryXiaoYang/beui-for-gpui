//! What a select chooses from, and how the keyboard and the pointer do it.

use crate::{
    interaction::BoundsTracker,
    prelude::*,
    shared::menu::{
        Highlight, Near, Typeahead, VIEWPORT_PADDING, give_back, item_row, stand_in, typed,
    },
};
use gpui::{
    Bounds, ClickEvent, Div, Entity, FocusHandle, KeyDownEvent, Role, ScrollHandle, Stateful,
};
use std::rc::Rc;

type OnChange = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
pub(super) type OnOpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// An option of a [`Select`](super::Select) or a [`MorphSelect`](super::MorphSelect).
pub struct SelectItem {
    pub(super) value: SharedString,
    pub(super) text: Option<SharedString>,
    disabled: bool,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl SelectItem {
    /// `value` is what the select reports, and has to be different for every option.
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            text: None,
            disabled: false,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// The option's text, which the button shows too and typing matches. Without one that is the
    /// value.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.text = Some(label.into());
        self
    }

    /// Dims the option. The pointer and the keyboard pass over it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub(super) fn text(&self) -> SharedString {
        self.text.clone().unwrap_or_else(|| self.value.clone())
    }
}

/// Shown in the list instead of the label, for an icon or a price beside it. The button still shows
/// the label.
impl ParentElement for SelectItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for SelectItem {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What both selects are made with.
pub(super) struct Common {
    pub(super) id: ElementId,
    pub(super) value: Option<SharedString>,
    pub(super) default_value: Option<SharedString>,
    pub(super) on_change: Option<OnChange>,
    pub(super) disabled: bool,
    pub(super) sound: bool,
    pub(super) placeholder: SharedString,
    pub(super) label: Option<SharedString>,
    pub(super) tabular: bool,
    pub(super) items: Vec<SelectItem>,
    pub(super) style: StyleRefinement,
}

/// The methods both selects have.
macro_rules! forward {
    ($name:ident) => {
        impl $name {
            /// Adds an option after the ones that are there.
            pub fn item(mut self, item: SelectItem) -> Self {
                self.common.items.push(item);
                self
            }

            /// Adds options after the ones that are there.
            pub fn items(mut self, items: impl IntoIterator<Item = SelectItem>) -> Self {
                self.common.items.extend(items);
                self
            }

            /// The chosen value, for controlled use. `None`, or one that no option has, shows the
            /// placeholder.
            pub fn value(mut self, value: Option<impl Into<SharedString>>) -> Self {
                self.common.value = Some(value.map(Into::into).unwrap_or_default());
                self
            }

            /// The value it starts with when it isn't controlled.
            pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
                self.common.default_value = Some(value.into());
                self
            }

            /// Called with the value of the option that is picked.
            pub fn on_change(
                mut self,
                handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.common.on_change = Some(std::rc::Rc::new(handler));
                self
            }

            /// Shown while nothing is chosen. "Select" by default.
            pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
                self.common.placeholder = placeholder.into();
                self
            }

            /// Dims the button and keeps the list closed.
            pub fn disabled(mut self, disabled: bool) -> Self {
                self.common.disabled = disabled;
                self
            }

            /// Plays a soft sweep as the list opens and closes, and a tick for a pick.
            pub fn sound(mut self, sound: bool) -> Self {
                self.common.sound = sound;
                self
            }

            /// Gives all digits the same width, for options that are numbers or times.
            pub fn tabular(mut self) -> Self {
                self.common.tabular = true;
                self
            }

            /// Says what is being chosen, for assistive technology.
            pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
                self.common.label = Some(label.into());
                self
            }
        }

        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.common.style
            }
        }
    };
}
pub(super) use forward;

pub(super) struct State {
    /// While they aren't controlled.
    value: Option<SharedString>,
    open: bool,
    /// As last rendered.
    was_open: bool,
    /// Whether the latest open or close skips its animation: a key asked for it.
    instant: bool,
    /// Options aren't focused themselves: the list is, and this says which one it means.
    active: Option<SharedString>,
    /// The option that was last brought into view.
    in_view: Option<SharedString>,
    /// Where it was then, if that has to be checked once what is around it has been built.
    guessed: Option<Pixels>,
    /// The list has never been there.
    unopened: bool,
    /// The highlight glides after the pointer, and jumps after a key.
    glide: bool,
    typeahead: Typeahead,
    scroll: ScrollHandle,
    near: Near,
    trigger: FocusHandle,
    list: FocusHandle,
}

/// The height of an option that shows one line of text.
const ROW: f32 = 32.;
/// Around the options.
const PADDING: Pixels = px(8.);

/// An option that can be chosen.
struct Target {
    value: SharedString,
    text: SharedString,
    /// Its place among all options.
    index: usize,
}

/// Opens, closes and picks.
#[derive(Clone)]
pub(super) struct Control {
    state: Entity<State>,
    pub(super) open: bool,
    pub(super) value: Option<SharedString>,
    /// The button's place, if the list is as high as there is room for.
    grows: Option<BoundsTracker>,
    open_controlled: bool,
    value_controlled: bool,
    sound: bool,
    on_change: Option<OnChange>,
    on_open_change: Option<OnOpenChange>,
    targets: Rc<[Target]>,
}

impl Common {
    pub(super) fn new(id: ElementId) -> Self {
        Self {
            id,
            value: None,
            default_value: None,
            on_change: None,
            disabled: false,
            sound: false,
            placeholder: "Select".into(),
            label: None,
            tabular: false,
            items: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Call it on every render, inside the id.
    pub(super) fn control(
        &self,
        open: Option<bool>,
        default_open: bool,
        on_open_change: Option<OnOpenChange>,
        grows: Option<BoundsTracker>,
        window: &mut Window,
        cx: &mut App,
    ) -> Control {
        let state = window.use_keyed_state("state", cx, |_, cx| State {
            value: self.default_value.clone(),
            open: default_open,
            // A list that is there from the start leaves the focus where it is.
            was_open: open.unwrap_or(default_open),
            instant: false,
            active: None,
            in_view: None,
            guessed: None,
            unopened: true,
            glide: true,
            typeahead: Typeahead::default(),
            scroll: ScrollHandle::new(),
            near: Near::default(),
            trigger: cx.focus_handle().tab_stop(true),
            list: cx.focus_handle(),
        });
        let targets = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| !item.disabled)
            .map(|(index, item)| Target {
                value: item.value.clone(),
                text: item.text(),
                index,
            })
            .collect();
        let control = Control {
            open: open.unwrap_or(state.read(cx).open),
            value: self.value.clone().or_else(|| state.read(cx).value.clone()),
            state,
            grows,
            open_controlled: open.is_some(),
            value_controlled: self.value.is_some(),
            sound: self.sound,
            on_change: self.on_change.clone(),
            on_open_change,
            targets,
        };
        control.follow(window, cx);
        control
    }

    /// The text of the chosen option.
    pub(super) fn chosen(&self, control: &Control) -> Option<SharedString> {
        let value = control.value.as_ref()?;
        let item = self.items.iter().find(|item| item.value == *value)?;
        Some(item.text())
    }
}

impl Control {
    /// Keeps up with the list being opened and closed, whoever did it.
    fn follow(&self, window: &mut Window, cx: &mut App) {
        let open = self.open;
        let (changed, trigger, list) = self.state.update(cx, |state, _| {
            let changed = state.was_open != open;
            state.was_open = open;
            if changed && open {
                state.active = self.value.clone();
                state.in_view = None;
            }
            (changed, state.trigger.clone(), state.list.clone())
        });
        if changed && open {
            // It has to be in the window before it can take the focus.
            window.defer(cx, move |window, cx| list.focus(window, cx));
        } else if changed && list.contains_focused(window, cx) {
            window.defer(cx, move |window, cx| trigger.focus(window, cx));
        }
        let Some(active) = self.active(cx).filter(|_| open) else {
            return;
        };
        let (value, index) = (active.value.clone(), active.index);
        let state = self.state.read(cx);
        let new = state.in_view.as_ref() != Some(&value);
        if !new && state.guessed.is_none() {
            return;
        }
        let (scroll, guessed) = (state.scroll.clone(), state.guessed.filter(|_| !new));
        // Options come from a little above, which a browser counts when it scrolls to one.
        let rises = changed && !motion::reduced_motion(cx);
        let rise = if rises { px(-super::RISE) } else { px(0.) };
        let first = self.state.update(cx, |state, _| {
            state.in_view = Some(value);
            std::mem::replace(&mut state.unopened, false)
        });
        // The first time it opens, beUI scrolls before it knows how high the list wants to be, and so
        // while it is still below the button, however little room there is.
        let below = self.grows.clone().filter(|_| first);
        let state = self.state.clone();
        window.defer(cx, move |window, cx| {
            let Some(option) = scroll.bounds_for_item(index) else {
                return;
            };
            let top = option.top() - scroll.bounds().top();
            let room = below.and_then(|button| button.get(cx)).map(|button| {
                let edges = VIEWPORT_PADDING + px(super::GAP + 2.);
                (window.viewport_size().height - button.bottom() - edges).max(PADDING * 2.)
            });
            let moved =
                guessed != Some(top) && bring_into_view(&scroll, option, rise, room, window);
            state.update(cx, |state, _| {
                // Rows between here and there may turn out higher than they were thought to be.
                state.guessed = (moved && state.near.is_long()).then_some(top);
            });
        });
    }

    /// The option the keyboard is on.
    fn active(&self, cx: &App) -> Option<&Target> {
        let active = self.state.read(cx).active.as_ref();
        self.targets
            .iter()
            .find(|target| Some(&target.value) == active)
            .or_else(|| self.targets.first())
    }

    /// Its place among all options.
    pub(super) fn active_index(&self, cx: &App) -> Option<usize> {
        self.active(cx).map(|active| active.index)
    }

    pub(super) fn instant(&self, cx: &App) -> bool {
        self.state.read(cx).instant
    }

    pub(super) fn trigger(&self, cx: &App) -> FocusHandle {
        self.state.read(cx).trigger.clone()
    }

    pub(super) fn list(&self, cx: &App) -> FocusHandle {
        self.state.read(cx).list.clone()
    }

    pub(super) fn scroll(&self, cx: &App) -> ScrollHandle {
        self.state.read(cx).scroll.clone()
    }

    pub(super) fn set_open(&self, open: bool, by_key: bool, window: &mut Window, cx: &mut App) {
        if self.sound && open != self.open {
            let sound = if open {
                crate::sounds::OPEN
            } else {
                crate::sounds::CLOSE
            };
            sound.play(cx);
        }
        self.commit(open, by_key, window, cx);
    }

    fn commit(&self, open: bool, by_key: bool, window: &mut Window, cx: &mut App) {
        if !open && !self.open_controlled {
            // At once, so that a dialog a pick opens finds the focus where it will give it back.
            give_back([self.list(cx), self.trigger(cx)], window, cx);
        }
        self.state.update(cx, |state, cx| {
            if open != self.open {
                state.instant = by_key;
            }
            if !self.open_controlled {
                state.open = open;
            }
            cx.notify();
        });
        if let Some(on_open_change) = &self.on_open_change {
            on_open_change(open, window, cx);
        }
    }

    fn pick(&self, value: &SharedString, by_key: bool, window: &mut Window, cx: &mut App) {
        if self.sound {
            crate::sounds::SELECT.play(cx);
        }
        if !self.value_controlled {
            let value = Some(value.clone());
            self.state.update(cx, |state, _| state.value = value);
        }
        if let Some(on_change) = &self.on_change {
            on_change(value, window, cx);
        }
        self.commit(false, by_key, window, cx);
    }

    fn activate(&self, value: &SharedString, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            if state.active.as_ref() != Some(value) {
                state.active = Some(value.clone());
                cx.notify();
            }
        });
    }

    /// Lets the button open the list, and close it again.
    pub(super) fn opens(&self, trigger: Stateful<Div>) -> Stateful<Div> {
        let (click, keys) = (self.clone(), self.clone());
        trigger
            .on_click(move |event: &ClickEvent, window, cx| {
                // Enter and Space come as keys.
                if !matches!(event, ClickEvent::Keyboard(_)) {
                    click.set_open(!click.open, false, window, cx);
                }
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                let open = match event.keystroke.key.as_str() {
                    "enter" | "space" => !keys.open,
                    "up" | "down" if !keys.open => true,
                    _ => return,
                };
                cx.stop_propagation();
                keys.set_open(open, true, window, cx);
            })
    }

    /// Handles a key for the list, and says whether it used it. Tab goes on from the button, for
    /// whoever moves the focus next.
    pub(super) fn key(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) -> bool {
        self.state.update(cx, |state, _| state.glide = false);
        let active = self.active(cx);
        let last = self.targets.len().saturating_sub(1);
        let at = active.and_then(|active| {
            let same = |target: &Target| target.index == active.index;
            self.targets.iter().position(same)
        });
        let next = match event.keystroke.key.as_str() {
            "tab" => {
                self.set_open(false, true, window, cx);
                self.trigger(cx).focus(window, cx);
                return false;
            }
            "enter" | "space" => {
                if let Some(active) = active {
                    self.pick(&active.value, true, window, cx);
                }
                return true;
            }
            "down" => at.map(|at| (at + 1).min(last)),
            "up" => at.map(|at| at.saturating_sub(1)),
            "home" => Some(0),
            "end" => Some(last),
            _ => {
                let Some(typed) = typed(event) else {
                    return false;
                };
                let now = motion::now(cx);
                let texts: Vec<_> = self.targets.iter().map(|to| to.text.clone()).collect();
                self.state.update(cx, |state, _| {
                    state.typeahead.find_option(typed, now, &texts, at)
                })
            }
        };
        if let Some(next) = next.and_then(|next| self.targets.get(next)) {
            self.activate(&next.value, cx);
        }
        true
    }

    /// The highlight of the option that is active. Call it once on every render, also while the
    /// list is closed.
    pub(super) fn highlight(&self, window: &mut Window, cx: &mut App) -> Highlight {
        let active = self.active(cx).map(|active| active.value.clone().into());
        let glide = self.state.read(cx).glide;
        Highlight::new("highlight", active, !glide, window, cx)
    }

    /// The options, with the active one marked.
    pub(super) fn rows(
        &self,
        items: Vec<SelectItem>,
        (highlight, shade): (&Highlight, Hsla),
        tabular: bool,
        window: &Window,
        cx: &mut App,
    ) -> Vec<Stateful<Div>> {
        let active = self.active_index(cx);
        let count = items.len();
        self.state.update(cx, |state, _| {
            let usual = state.near.any_height().unwrap_or(ROW);
            let State { near, scroll, .. } = state;
            near.update(items.len(), active, |_| usual, scroll, window);
        });
        let theme = cx.theme();
        let near = &self.state.read(cx).near;
        let usual = near.any_height().unwrap_or(ROW);
        let row = |(index, item): (usize, SelectItem)| {
            if !near.builds(index) {
                return stand_in(near.height(index, |_| usual)).id(index);
            }
            let selected = self.value.as_ref() == Some(&item.value);
            let id = ElementId::from(item.value.clone());
            let label = item.text();
            let mut row = item_row(id.clone())
                .justify_between()
                .gap_2()
                .text_color(theme.foreground)
                .role(Role::ListBoxOption)
                .aria_label(label.clone())
                .aria_selected(selected)
                .aria_disabled(item.disabled)
                .aria_position_in_set(index + 1)
                .aria_size_of_set(count)
                .when(active == Some(index), |this| this.aria_active_descendant())
                .child(highlight.behind(&id, shade))
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .min_w_0()
                        .items_center()
                        .gap_2()
                        .when(item.children.is_empty(), |this| {
                            let label = text(label);
                            this.child(if tabular { label.tabular() } else { label })
                        })
                        .children(item.children),
                )
                .when(selected, |this| this.child(lucide::CHECK.size_3p5()));
            row.style().refine(&item.style);
            if item.disabled {
                return row.opacity(0.5);
            }
            if !self.open {
                return row;
            }
            let (moves, picks) = (self.clone(), self.clone());
            let (value, picked) = (item.value.clone(), item.value);
            row.cursor_pointer()
                .on_mouse_move(move |_, _, cx| {
                    moves.state.update(cx, |state, _| state.glide = true);
                    moves.activate(&value, cx);
                })
                .on_click(move |_, window, cx| picks.pick(&picked, false, window, cx))
        };
        items.into_iter().enumerate().map(row).collect()
    }
}

/// Scrolls as a browser does for what takes the focus: to the middle if none of the option can be
/// seen, and just far enough if part of it can. The list counts as no higher than `room`. Says
/// whether it had to.
fn bring_into_view(
    scroll: &ScrollHandle,
    option: Bounds<Pixels>,
    shift: Pixels,
    room: Option<Pixels>,
    window: &mut Window,
) -> bool {
    let (mut view, mut offset) = (scroll.bounds(), scroll.offset());
    if let Some(room) = room {
        view.size.height = view.size.height.min(room);
    }
    let (top, bottom) = (
        option.top() + offset.y + shift,
        option.bottom() + offset.y + shift,
    );
    let (above, below) = (view.top() - top, bottom - view.bottom());
    let by = if bottom <= view.top() || top >= view.bottom() {
        view.center().y - (top + bottom) / 2.
    } else if above > px(0.) {
        above
    } else if below > px(0.) {
        // To its top if it is higher than the view.
        -below.min(-above)
    } else {
        return false;
    };
    let before = offset.y;
    offset.y = (before + by).max(-scroll.max_offset().y).min(px(0.));
    scroll.set_offset(offset);
    window.refresh();
    offset.y != before
}

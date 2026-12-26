//! A menu that opens from a trigger.

use crate::{
    interaction::BoundsTracker,
    overlay::{Align, Dismiss, Side},
    prelude::*,
    shared::menu::{Focus, Menu, MenuKind, Part, Popup, Request, give_back},
};
use gpui::{ClickEvent, Entity, FocusHandle, KeyDownEvent};
use std::rc::Rc;

pub use crate::shared::menu::{
    MenuCheckboxItem, MenuEntry, MenuItem, MenuLabel, MenuRadioGroup, MenuRadioItem, MenuSeparator,
    MenuSub, MenuTone, MenuTrigger,
};

type Trigger = Box<dyn FnOnce(&MenuTrigger, &mut Window, &mut App) -> AnyElement>;
type OnOpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// A menu that grows out of its trigger, with a highlight that glides after the pointer, submenus
/// that stay open on a diagonal path, checkbox and radio rows, typeahead and full keyboard use.
/// Opened or closed by a key it does so at once.
///
/// `Styled` applies to the menu's panel.
///
/// ```
/// # use beui::{dropdown_menu::*, prelude::*};
/// DropdownMenu::new("file")
///     .trigger(|trigger, _, _| {
///         let button = trigger.attach(div().id("open"));
///         button.aria_label("File").child(text("File"))
///     })
///     .w_56()
///     .entry(MenuItem::new("new").icon(lucide::PLUS).label("New").shortcut("⌘N"))
///     .entry(MenuSeparator::new())
///     .entry(MenuSub::new("share").label("Share").entry(MenuItem::new("mail").label("Email")));
/// ```
#[derive(IntoElement)]
pub struct DropdownMenu {
    id: ElementId,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OnOpenChange>,
    sound: bool,
    disabled: bool,
    trigger: Option<Trigger>,
    entries: Vec<Part>,
    label: Option<SharedString>,
    side: Side,
    align: Align,
    side_offset: Pixels,
    style: StyleRefinement,
}

impl DropdownMenu {
    /// `id` is unique among its siblings: whether the menu is open is kept under it. The menu opens
    /// at its [`trigger`](Self::trigger).
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: None,
            default_open: false,
            on_open_change: None,
            sound: false,
            disabled: false,
            trigger: None,
            entries: Vec::new(),
            label: None,
            side: Side::Bottom,
            align: Align::Start,
            side_offset: px(6.),
            style: StyleRefinement::default(),
        }
    }

    /// The element that opens the menu by click, Enter, Space or an up or down arrow. It can be
    /// anything, but should take focus: see [`MenuTrigger`].
    pub fn trigger<E: IntoElement>(
        mut self,
        trigger: impl FnOnce(&MenuTrigger, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.trigger = Some(Box::new(move |state, window, cx| {
            trigger(state, window, cx).into_any_element()
        }));
        self
    }

    /// Stops clicks and keys on the trigger from opening the menu.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Adds a row, or anything else that converts into a [`MenuEntry`].
    pub fn entry(self, entry: impl Into<MenuEntry>) -> Self {
        self.entries([entry])
    }

    /// Adds rows below those there are. They have to be of one type, so mix kinds with
    /// [`entry`](Self::entry).
    pub fn entries(mut self, entries: impl IntoIterator<Item = impl Into<MenuEntry>>) -> Self {
        let entries = entries.into_iter().flat_map(|entry| entry.into().0);
        self.entries.extend(entries);
        self
    }

    /// Whether the menu is open, for controlled use.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether the menu starts open when it isn't controlled.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Called with the new state when the menu opens or closes.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Plays a soft sweep as the menu opens and closes, and a tick for checkbox and radio rows.
    pub fn sound(mut self, sound: bool) -> Self {
        self.sound = sound;
        self
    }

    /// Names the menu for assistive technology.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The preferred side, below by default. Only [`Side::Top`] and [`Side::Bottom`] go with a
    /// dropdown. The menu goes to the other one when it has more room there.
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// Which edges of menu and trigger line up, the left ones by default. The menu shifts where it
    /// wouldn't fit the window.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// The gap between trigger and menu. 6px by default.
    pub fn side_offset(mut self, offset: impl Into<Pixels>) -> Self {
        self.side_offset = offset.into();
        self
    }
}

impl Styled for DropdownMenu {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

struct State {
    open: bool,
    was_open: bool,
    request: Request,
    /// Whether the latest open or close skips its animation.
    instant: bool,
    trigger: FocusHandle,
    panel: FocusHandle,
}

impl State {
    /// The panel, and where its focus goes when it closes.
    fn focus(&self) -> [FocusHandle; 2] {
        [self.panel.clone(), self.trigger.clone()]
    }
}

/// Opens and closes one menu.
#[derive(Clone)]
struct Control {
    state: Entity<State>,
    open: bool,
    controlled: bool,
    sound: bool,
    on_open_change: Option<OnOpenChange>,
}

impl Control {
    fn set(&self, open: bool, focus: Focus, instant: bool, window: &mut Window, cx: &mut App) {
        if !open && !self.controlled {
            // At once, so that a dialog a row opens finds the focus where it will give it back.
            give_back(self.state.read(cx).focus(), window, cx);
        }
        if self.sound && open != self.open {
            let sound = if open {
                crate::sounds::OPEN
            } else {
                crate::sounds::CLOSE
            };
            sound.play(cx);
        }
        self.state.update(cx, |state, cx| {
            if open != self.open {
                state.instant = instant;
            }
            if open {
                let turn = state.request.turn + 1;
                state.request = Request { focus, turn };
            }
            if !self.controlled {
                state.open = open;
            }
            cx.notify();
        });
        if let Some(on_open_change) = &self.on_open_change {
            on_open_change(open, window, cx);
        }
    }

    /// A key on the trigger. Says whether it used it.
    fn key(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) -> bool {
        let (open, focus) = match event.keystroke.key.as_str() {
            "enter" | "space" => (!self.open, Focus::First),
            "down" => (true, Focus::First),
            "up" => (true, Focus::Last),
            _ => return false,
        };
        self.set(open, focus, true, window, cx);
        true
    }
}

impl RenderOnce for DropdownMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let state = window.use_keyed_state("state", cx, |_, cx| State {
                open: self.default_open,
                was_open: false,
                request: Request::default(),
                instant: false,
                trigger: cx.focus_handle().tab_stop(true),
                panel: cx.focus_handle(),
            });
            let open = self.open.unwrap_or(state.read(cx).open);
            restore_focus(&state, open, window, cx);
            let (trigger, focus, request, instant) = {
                let state = state.read(cx);
                let trigger = MenuTrigger {
                    open,
                    focus_handle: state.trigger.clone(),
                };
                let focus = state.panel.clone();
                (trigger, focus, state.request, state.instant)
            };
            let control = Control {
                state,
                open,
                controlled: self.open.is_some(),
                sound: self.sound,
                on_open_change: self.on_open_change,
            };
            let menu = Rc::new(Menu {
                kind: MenuKind::Dropdown,
                close: {
                    let control = control.clone();
                    Rc::new(move |by_key, window, cx| {
                        control.set(false, Focus::First, by_key, window, cx)
                    })
                },
                tick: self.sound.then_some(|cx| crate::sounds::SELECT.play(cx)),
                label: self.label,
            });
            let anchor = bounds_tracker("trigger", window, cx);
            let bounds = bounds_tracker("panel", window, cx);
            let popup = Popup {
                menu: menu.clone(),
                entries: self.entries,
                open,
                instant,
                request,
                focus,
                parent: None,
                bounds,
                anchor: {
                    let anchor = anchor.clone();
                    Rc::new(move |cx| anchor.get(cx))
                },
                side: self.side,
                align: self.align,
                gap: self.side_offset,
                style: self.style,
            };
            let popup = popup.render(window, cx).map(|popup| {
                if !open {
                    return popup;
                }
                dismissible(popup, menu, &anchor)
            });
            let content = self.trigger.map(|content| content(&trigger, window, cx));
            // The menu is beside the trigger, not in it, or its keys would reach the trigger too.
            div()
                .id(id)
                .grid()
                .child(trigger_box(content, &anchor, control, self.disabled))
                .children(popup)
        })
    }
}

fn dismissible(
    popup: crate::overlay::Overlay,
    menu: Rc<Menu>,
    anchor: &BoundsTracker,
) -> crate::overlay::Overlay {
    popup.ignore(anchor).on_dismiss(move |reason, window, cx| {
        // Escape and Tab are keys, so the menu goes at once. A press outside lets it fold away.
        (menu.close)(reason == Dismiss::Escape, window, cx)
    })
}

fn trigger_box(
    content: Option<AnyElement>,
    bounds: &BoundsTracker,
    control: Control,
    disabled: bool,
) -> impl IntoElement + use<> {
    let keys = control.clone();
    div()
        .id("trigger")
        .relative()
        .grid()
        .children(content)
        .child(bounds.probe())
        .when(!disabled, |this| {
            this.on_click(move |event: &ClickEvent, window, cx| {
                // Enter and Space come as keys. A pointer wants no row picked yet.
                if !matches!(event, ClickEvent::Keyboard(_)) {
                    control.set(!control.open, Focus::Panel, false, window, cx);
                }
            })
            .on_key_down(move |event, window, cx| {
                if keys.key(event, window, cx) {
                    cx.stop_propagation();
                }
            })
        })
}

/// Gives focus back to the trigger when the menu closes, whoever closed it.
fn restore_focus(state: &Entity<State>, open: bool, window: &mut Window, cx: &mut App) {
    let (closed, focus) = state.update(cx, |state, _| {
        let closed = state.was_open && !open;
        state.was_open = open;
        (closed, state.focus())
    });
    if closed {
        window.defer(cx, move |window, cx| give_back(focus, window, cx));
    }
}

#[cfg(test)]
mod tests;

//! A menu that opens where the pointer is.

use crate::{
    Filter, Transform,
    interaction::BoundsTracker,
    overlay::{Dismiss, Overlay, overlay},
    prelude::*,
    shared::menu::{
        Body, Focus, Level, Menu, MenuKind, Part, Placed, Request, clamp, floating, give_back,
        mounted,
    },
    vector::drawing,
};
use gpui::{
    Bounds, DispatchPhase, Entity, FocusHandle, LongPressEvent, MouseButton, Point, ScrollEvent,
    Size, TouchPhase,
};
use std::{cell::Cell, rc::Rc};

pub use crate::shared::menu::{
    MenuCheckboxItem, MenuEntry, MenuItem, MenuLabel, MenuRadioGroup, MenuRadioItem, MenuSeparator,
    MenuSub, MenuTone, MenuTrigger,
};

type Trigger = Box<dyn FnOnce(&MenuTrigger, &mut Window, &mut App) -> AnyElement>;
type OnOpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Kept free between the menu and the edges of the window.
const VIEWPORT_PADDING: Pixels = px(8.);
const ENTER: f32 = 0.3;
const EXIT: f32 = 0.2;
/// Seconds the menu is laid out but unseen before it unfolds: two frames.
const PREPARE: f32 = 0.032;

/// A menu that unfolds from the pointer on a right click, a long press, the menu key or
/// Shift+F10 on its trigger, with the same rows, highlight and keys as
/// Dropdown Menu. A key opens and closes it at once. As it closes, the focus goes back to where it
/// was.
///
/// `Styled` applies to the menu's panel.
///
/// ```
/// # use beui::{context_menu::*, prelude::*};
/// ContextMenu::new("file-menu")
///     .trigger(|trigger, _, _| trigger.attach(div().id("file")).child(text("notes.txt").id("label")))
///     .entry(MenuItem::new("open").icon(lucide::EYE).label("Open"))
///     .entry(MenuItem::new("trash").tone(MenuTone::Destructive).label("Move to trash"));
/// ```
#[derive(IntoElement)]
pub struct ContextMenu {
    id: ElementId,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OnOpenChange>,
    disabled: bool,
    trigger: Option<Trigger>,
    entries: Vec<Part>,
    label: SharedString,
    style: StyleRefinement,
}

impl ContextMenu {
    /// A closed menu without rows; only its [`trigger`](Self::trigger) shows in the page. Whether
    /// and where it is open is kept under `id`, so it must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: None,
            default_open: false,
            on_open_change: None,
            disabled: false,
            trigger: None,
            entries: Vec::new(),
            label: "Context menu".into(),
            style: StyleRefinement::default(),
        }
    }

    /// What the menu belongs to. It can be anything; to open the menu from the keyboard it has to
    /// take focus, see [`MenuTrigger`].
    pub fn trigger<E: IntoElement>(
        mut self,
        trigger: impl FnOnce(&MenuTrigger, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.trigger = Some(Box::new(move |state, window, cx| {
            trigger(state, window, cx).into_any_element()
        }));
        self
    }

    /// Stops right clicks, long presses and keys from opening the menu.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Adds a row, or anything else that converts into a [`MenuEntry`].
    pub fn entry(self, entry: impl Into<MenuEntry>) -> Self {
        self.entries([entry])
    }

    /// Adds rows at the bottom of the menu, after those that are already there. For a mix of kinds,
    /// turn each into a [`MenuEntry`] first.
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

    /// Names the menu for assistive technology. "Context menu" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
}

impl Styled for ContextMenu {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

struct State {
    open: bool,
    was_open: bool,
    point: Point<Pixels>,
    /// Counts the times it was asked to open, each of which unfolds it anew.
    turn: usize,
    by_key: bool,
    /// What had the focus before the menu took it, which is the trigger if that takes focus.
    before: Option<FocusHandle>,
    /// The window's size as the menu opened.
    view: Size<Pixels>,
    trigger: FocusHandle,
    panel: FocusHandle,
}

/// Opens and closes one menu.
#[derive(Clone)]
struct Control {
    state: Entity<State>,
    controlled: bool,
    on_open_change: Option<OnOpenChange>,
}

impl Control {
    fn set(&self, open: bool, window: &mut Window, cx: &mut App, f: impl FnOnce(&mut State)) {
        self.state.update(cx, |state, cx| {
            f(state);
            if !self.controlled {
                state.open = open;
            }
            cx.notify();
        });
        if let Some(on_open_change) = &self.on_open_change {
            on_open_change(open, window, cx);
        }
    }

    fn open_at(&self, point: Point<Pixels>, by_key: bool, window: &mut Window, cx: &mut App) {
        self.set(true, window, cx, |state| {
            state.point = point;
            state.by_key = by_key;
            state.turn += 1;
        });
    }

    /// A key animates nothing. A menu that a key opened doesn't fold away either.
    fn close(&self, by_key: bool, window: &mut Window, cx: &mut App) {
        if !self.controlled {
            // At once, so that a dialog a row opens finds the focus where it will give it back.
            give_back(self.state.read(cx).focus(), window, cx);
        }
        self.set(false, window, cx, |state| state.by_key |= by_key);
    }
}

impl State {
    /// The panel, and where its focus goes when it closes.
    fn focus(&self) -> [FocusHandle; 2] {
        let before = self.before.as_ref().unwrap_or(&self.trigger);
        [self.panel.clone(), before.clone()]
    }
}

impl RenderOnce for ContextMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let state = window.use_keyed_state("state", cx, |window, cx| State {
                open: self.default_open,
                was_open: false,
                point: Point::default(),
                turn: 0,
                by_key: false,
                before: None,
                view: window.viewport_size(),
                trigger: cx.focus_handle().tab_stop(true),
                panel: cx.focus_handle(),
            });
            let open = self.open.unwrap_or(state.read(cx).open);
            let control = Control {
                state: state.clone(),
                controlled: self.open.is_some(),
                on_open_change: self.on_open_change,
            };
            follow(&control, open, window, cx);
            let trigger = MenuTrigger {
                open,
                focus_handle: state.read(cx).trigger.clone(),
            };
            let menu = Rc::new(Menu {
                kind: MenuKind::Context,
                close: {
                    let control = control.clone();
                    Rc::new(move |by_key, window, cx| control.close(by_key, window, cx))
                },
                tick: None,
                label: Some(self.label),
            });
            let bounds = bounds_tracker("panel", window, cx);
            let panel = Panel {
                menu,
                entries: self.entries,
                open,
                bounds,
                style: self.style,
            };
            let panel = panel.render(&state, window, cx).map(|panel| {
                if !open {
                    return panel;
                }
                let control = control.clone();
                panel.on_dismiss(move |reason, window, cx| {
                    control.close(reason == Dismiss::Escape, window, cx);
                })
            });
            let content = self.trigger.map(|content| content(&trigger, window, cx));
            let anchor = bounds_tracker("trigger", window, cx);
            // The menu is beside the trigger, not in it, or its keys would reach the trigger too.
            div()
                .id(id)
                .grid()
                .child(trigger_box(content, anchor, control.clone(), self.disabled))
                .when(open, |this| this.child(close_on_scroll(control)))
                .children(panel)
        })
    }
}

/// Gives focus back when the menu closes, and closes it when the window changes size.
fn follow(control: &Control, open: bool, window: &mut Window, cx: &mut App) {
    let (view, focused) = (window.viewport_size(), window.focused(cx));
    let (closed, resized, focus) = control.state.update(cx, |state, _| {
        let (opened, closed) = (open && !state.was_open, state.was_open && !open);
        if opened {
            state.before = focused;
        }
        state.was_open = open;
        let resized = std::mem::replace(&mut state.view, view) != view;
        (closed, resized && open && !opened, state.focus())
    });
    if closed {
        window.defer(cx, move |window, cx| give_back(focus, window, cx));
    }
    if resized {
        let control = control.clone();
        window.defer(cx, move |window, cx| control.close(false, window, cx));
    }
}

/// The point the menu belongs to moves away when what is behind it scrolls.
fn close_on_scroll(control: Control) -> impl IntoElement {
    let listen = move |_, _, window: &mut Window, _: &mut App| {
        // Panels keep the scrolling over them to themselves.
        window.on_mouse_event(move |_: &ScrollEvent, phase, window, cx| {
            if phase == DispatchPhase::Bubble {
                control.close(false, window, cx);
            }
        });
    };
    gpui::canvas(|_, _, _| {}, listen).absolute()
}

fn trigger_box(
    content: Option<AnyElement>,
    bounds: BoundsTracker,
    control: Control,
    disabled: bool,
) -> impl IntoElement {
    let (keys, touch, area) = (control.clone(), control.clone(), bounds.clone());
    let long_press = move |bounds: Bounds<Pixels>, _, window: &mut Window, _: &mut App| {
        window.on_mouse_event(move |event: &LongPressEvent, phase, window, cx| {
            if phase == DispatchPhase::Bubble
                && event.phase == TouchPhase::Started
                && !window.default_prevented()
                && bounds.contains(&event.start_position)
            {
                // Claims the gesture.
                window.prevent_default();
                touch.open_at(event.start_position, false, window, cx);
            }
        });
    };
    div()
        .id("trigger")
        .relative()
        .grid()
        .children(content)
        .child(bounds.probe())
        .when(!disabled, |this| {
            this.child(gpui::canvas(|_, _, _| {}, long_press).cover())
                .map(|this| {
                    let open = move |at, window: &mut Window, cx: &mut App| {
                        control.open_at(at, false, window, cx);
                        // A menu of something further out must not open as well.
                        cx.stop_propagation();
                    };
                    // Windows opens menus when the button is let go, and macOS when it is pressed.
                    if cfg!(target_os = "windows") {
                        this.on_mouse_up(MouseButton::Right, move |event, window, cx| {
                            open(event.position, window, cx);
                        })
                    } else {
                        this.on_mouse_down(MouseButton::Right, move |event, window, cx| {
                            open(event.position, window, cx);
                        })
                    }
                })
                .on_key_down(move |event, window, cx| {
                    let stroke = &event.keystroke;
                    let asked = stroke.key == "menu"
                        || stroke.key == "f10" && stroke.modifiers.shift
                        || stroke.key == "contextmenu";
                    if let Some(bounds) = area.get(cx).filter(|_| asked) {
                        let inset = px(24.).min(bounds.size.width / 2.);
                        let at = point(bounds.left() + inset, bounds.center().y);
                        keys.open_at(at, true, window, cx);
                        cx.stop_propagation();
                    }
                })
        })
}

/// How far the clip is in from each edge, and its corners' radius: top, right, bottom, left.
type Clip = [f32; 5];

const SHOWN: Clip = [0., 0., 0., 0., 12.];
/// Where the clip starts from, on its way to the point while the menu can't be seen yet.
const START: Clip = [0., 0., 0., 0., 10.];

/// A small square around `origin`, which the menu unfolds from and folds back into.
fn collapsed(origin: Point<Pixels>, size: Size<Pixels>) -> Clip {
    const HALF: Pixels = px(8.);
    let edge = |at: Pixels, length: Pixels| f32::from(clamp(at - HALF, px(0.), length));
    [
        edge(origin.y, size.height),
        edge(size.width - origin.x, size.width),
        edge(size.height - origin.y, size.height),
        edge(origin.x, size.width),
        10.,
    ]
}

/// The corner of a menu of `size` opened at `at`, kept inside the window.
fn corner(at: Point<Pixels>, size: Size<Pixels>, view: Size<Pixels>) -> Point<Pixels> {
    let keep = |at: Pixels, size: Pixels, view: Pixels| {
        clamp(at, VIEWPORT_PADDING, view - size - VIEWPORT_PADDING)
    };
    point(
        keep(at.x, size.width, view.width),
        keep(at.y, size.height, view.height),
    )
}

struct Panel {
    menu: Rc<Menu>,
    entries: Vec<Part>,
    open: bool,
    bounds: BoundsTracker,
    style: StyleRefinement,
}

impl Panel {
    fn render(self, state: &Entity<State>, window: &mut Window, cx: &mut App) -> Option<Overlay> {
        let Self {
            menu,
            entries,
            open,
            bounds,
            style,
        } = self;
        let (stay, mount) = mounted(open, window, cx);
        if !mount.shown {
            return None;
        }
        let (at, turn, by_key, focus) = {
            let state = state.read(cx);
            (state.point, state.turn, state.by_key, state.panel.clone())
        };
        window.with_id(("stay", mount.stay), |window| {
            let reduce = motion::reduced_motion(cx);
            let timing = if by_key {
                Transition::NONE
            } else if reduce {
                Transition::tween(0.1, Ease::OUT)
            } else {
                Transition::tween(if open { ENTER } else { EXIT }, Ease::OUT)
            };
            let still = by_key || reduce;
            let unfolding = PREPARE + ENTER;
            let run_for = (!still).then_some(unfolding + 0.02).or(Some(0.));
            let since = motion::elapsed("since", (mount.opened, turn), run_for, window, cx);
            // A little slack, since frames don't land on exact times.
            let ready = still || since >= PREPARE - 0.001;
            let seen = if open && ready { 1. } else { 0. };
            let opacity = animated_from("opacity", 0., seen, timing, window, cx);
            if !open && opacity == 0. {
                stay.update(cx, |mount, _| mount.shown = false);
                return None;
            }

            let level = Level::state(focus, window, cx);
            let body = Body {
                menu,
                level,
                entries,
                present: open,
                request: (
                    mount.opened,
                    Request {
                        focus: Focus::First,
                        turn,
                    },
                ),
                parent: None,
                bounds: bounds.clone(),
                style,
            };
            let clip = Rc::new(Cell::new(SHOWN));
            let mut panel = effect(body.render(window, cx)).opacity(opacity);
            if !still && (!open || since < unfolding) {
                panel = panel.mask(clip_shape(clip.clone()).size_full());
            }
            // The clip would cut a box shadow, so a filter around it draws the shadow.
            let shadow = Filter::DropShadow {
                x: 0.,
                y: 8.,
                blur: 12.,
                color: gpui::black().opacity(0.12),
            };
            let overlay = overlay(
                "overlay",
                floating(effect(panel).filter(shadow), move |size, window, cx| {
                    let view = window.viewport_size();
                    let max_height = view.height - VIEWPORT_PADDING * 2.;
                    let size = gpui::size(size.width, size.height.min(max_height));
                    let corner = corner(at, size, view);
                    let inside = |at: Pixels, length: Pixels| {
                        let least = px(12.);
                        clamp(at, least, (length - least).max(least))
                    };
                    let origin = point(
                        inside(at.x - corner.x, size.width),
                        inside(at.y - corner.y, size.height),
                    );
                    let target = if still || (open && ready) {
                        SHOWN
                    } else {
                        collapsed(origin, size)
                    };
                    clip.set(animated_from("clip", START, target, timing, window, cx));
                    Some(Placed {
                        at: corner,
                        transform: Transform::IDENTITY,
                        origin,
                        max_height,
                    })
                }),
            );
            Some(overlay.panel(&bounds))
        })
    }
}

fn clip_shape(clip: Rc<Cell<Clip>>) -> gpui::Canvas<()> {
    drawing(move |bounds, window, _| {
        let [top, right, bottom, left, radius] = clip.get();
        let corner = bounds.origin + point(px(left), px(top));
        let opposite = bounds.bottom_right() - point(px(right), px(bottom));
        let shape = Bounds::from_corners(corner, opposite);
        window.paint_quad(gpui::fill(shape, gpui::black()).corner_radii(px(radius)));
    })
}

#[cfg(test)]
mod tests;

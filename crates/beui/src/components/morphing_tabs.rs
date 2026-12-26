//! Morphing Tabs.

mod geometry;
mod state;

use crate::{
    Transform,
    interaction::{DragPhase, PointerTracker, draggable, focus_visible},
    motion::presence_list,
    prelude::*,
    text::tracking,
    vector::{Placement, drawing},
};
use geometry::{INSET, PANEL_RADIUS, RAIL_HEIGHT, Slots, TAB_HEIGHT, outline, shifted};
use gpui::{Div, Entity, FocusHandle, MouseButton, Orientation, Role, Stateful, black, white};
use state::State;
use std::{collections::HashMap, rc::Rc};

type Content = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;
type OnTab = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type OnOrder = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;

/// One tab of [`MorphingTabs`] and the panel it opens.
pub struct MorphingTab {
    id: SharedString,
    label: SharedString,
    icon: Option<AnyElement>,
    disabled: bool,
    content: Option<Content>,
}

impl MorphingTab {
    /// `id` names it in callbacks and in the order.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            disabled: false,
            content: None,
        }
    }

    /// An icon before the label, in a 32px square.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Stops it from being picked or dragged.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The panel while this tab is active. It is drawn a moment longer than that, while it fades,
    /// so this takes a function.
    pub fn content<E: IntoElement>(
        mut self,
        content: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Some(Rc::new(move |window, cx| {
            content(window, cx).into_any_element()
        }));
        self
    }
}

/// Tabs whose active one grows out of the panel below, and which can be dragged into another
/// order.
///
/// Left and right move the selection, and with Alt they move the tab itself. The order is kept
/// here; [`on_order_change`](Self::on_order_change) reports it.
///
/// ```
/// # use beui::{morphing_tabs::{MorphingTab, MorphingTabs}, prelude::*};
/// MorphingTabs::new("rooms")
///     .aria_label("Rooms")
///     .tab(MorphingTab::new("general", "General").content(|_, _| text("The common room.")))
///     .tab(MorphingTab::new("archive", "Archive").content(|_, _| text("Past rooms.")))
///     .on_order_change(|ids, _, _| println!("{ids:?}"));
/// ```
#[derive(IntoElement)]
pub struct MorphingTabs {
    id: ElementId,
    tabs: Vec<MorphingTab>,
    value: Option<Option<SharedString>>,
    default_value: Option<SharedString>,
    on_change: Option<OnTab>,
    on_order_change: Option<OnOrder>,
    on_close: Option<OnTab>,
    aria_label: SharedString,
    close_label: SharedString,
    style: StyleRefinement,
}

impl MorphingTabs {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            tabs: Vec::new(),
            value: None,
            default_value: None,
            on_change: None,
            on_order_change: None,
            on_close: None,
            aria_label: "Tabs".into(),
            close_label: "Close {label}".into(),
            style: StyleRefinement::default(),
        }
    }

    /// Adds a tab. Ids must be unique.
    pub fn tab(mut self, tab: MorphingTab) -> Self {
        self.tabs.push(tab);
        self
    }

    pub fn tabs(mut self, tabs: impl IntoIterator<Item = MorphingTab>) -> Self {
        self.tabs.extend(tabs);
        self
    }

    /// The active tab, for keeping it yourself. Pair it with [`on_change`](Self::on_change). The
    /// first enabled tab stands in for `None`, a disabled tab or one that is gone.
    pub fn value(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.value = Some(id.map(Into::into));
        self
    }

    /// The tab that is active at first, instead of the first enabled one.
    pub fn default_value(mut self, id: impl Into<SharedString>) -> Self {
        self.default_value = Some(id.into());
        self
    }

    /// Called with a tab's id when it is picked, or takes over from an active one that is gone.
    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Called with all ids in their new order after a drag or a move by keyboard.
    pub fn on_order_change(
        mut self,
        handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_order_change = Some(Rc::new(handler));
        self
    }

    /// Gives every tab a close button. Leave the tab out when this is called with its id.
    pub fn on_close(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// Names the row of tabs. "Tabs" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = label.into();
        self
    }

    /// Names the close buttons, with the tab's own label for `{label}`. "Close {label}" by
    /// default.
    pub fn close_label(mut self, label: impl Into<SharedString>) -> Self {
        self.close_label = label.into();
        self
    }
}

impl Styled for MorphingTabs {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// How long a dropped tab waits for the others to arrive, after its own trip.
const PATIENCE: f64 = 0.5;
/// beUI hands `SPRING_GLIDE` to `animate()`, which without a type makes this of it.
const SETTLE: f32 = 0.3;
const PAPER: u32 = 0xfafaf8;

/// `motion`'s `useSpring`, which sets off a frame after its value is set.
fn follow(target: f32, window: &mut Window, cx: &mut App) -> f32 {
    if motion::reduced_motion(cx) {
        return target;
    }
    let now = motion::now(cx);
    // The target, when it was set, and the one before.
    let state = window.use_keyed_state("heading", cx, |_, _| (target, now, target));
    let (set, before) = state.update(cx, |state, _| {
        if state.0 != target {
            *state = (target, now, state.0);
        }
        (state.1, state.2)
    });
    let heading = if now > set { target } else { before };
    if heading != target {
        window.request_animation_frame();
    }
    animated("left", heading, motion::SPRING_GLIDE, window, cx)
}

impl RenderOnce for MorphingTabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id, |window| self.render_in_scope(window, cx))
    }
}

/// What all tabs of one frame share.
struct Rail {
    state: Entity<State>,
    slots: Slots,
    /// Ids in order with their focus, for the arrow keys. `None` is a disabled tab.
    stops: Rc<Vec<(SharedString, Option<FocusHandle>)>>,
    pick: OnTab,
    on_order_change: Option<OnOrder>,
    on_close: Option<OnTab>,
    close_label: SharedString,
}

impl MorphingTabs {
    fn render_in_scope(mut self, window: &mut Window, cx: &mut App) -> AnyElement {
        let reduce = motion::reduced_motion(cx);
        let first = self.tabs.iter().find(|tab| !tab.disabled);
        let first = first.or(self.tabs.first()).map(|tab| tab.id.clone());
        let seed = self.default_value.take().or(first);
        let state = window.use_keyed_state("state", cx, |_, _| State {
            order: Vec::new(),
            value: seed,
            drag: None,
            drags: 0,
            drops: HashMap::new(),
            contents: HashMap::new(),
            replaced: None,
        });
        state.update(cx, |state, _| state.sync(&self.tabs));
        let (order, drag) = {
            let state = state.read(cx);
            (state.order.clone(), state.drag.clone())
        };
        self.tabs
            .sort_by_key(|tab| order.iter().position(|id| *id == tab.id));
        let current = match &self.value {
            Some(value) => value.clone(),
            None => state.read(cx).value.clone(),
        };

        let own = self.value.is_none().then(|| state.clone());
        let on_change = self.on_change.clone();
        let pick: OnTab = Rc::new(move |id, window, cx| {
            if let Some(own) = &own {
                own.update(cx, |state, cx| {
                    state.value = Some(id.clone());
                    cx.notify();
                });
            }
            if let Some(on_change) = &on_change {
                on_change(id, window, cx);
            }
        });

        let enabled = |tab: &MorphingTab| !tab.disabled;
        let present = self
            .tabs
            .iter()
            .position(|tab| enabled(tab) && current.as_ref() == Some(&tab.id));
        let active = present
            .or_else(|| self.tabs.iter().position(enabled))
            .unwrap_or(0);
        let Some(active_id) = self.tabs.get(active).map(|tab| tab.id.clone()) else {
            return gpui::Empty.into_any_element();
        };
        let missing = (present.is_none() && current.as_ref() != Some(&active_id))
            .then(|| (current, active_id.clone()));
        let report = missing.is_some() && state.read(cx).replaced != missing;
        state.update(cx, |state, _| state.replaced = missing);
        if report {
            let (pick, id) = (pick.clone(), active_id.clone());
            window.defer(cx, move |window, cx| pick(&id, window, cx));
        }

        // Tailwind's `md:gap-4`. As in beUI the tabs start from where they would be with the
        // small gap and at full width, and spring into place.
        let bounds = bounds_tracker("bounds", window, cx);
        let width = bounds.get(cx).map(|bounds| f32::from(bounds.size.width));
        let wide = window.viewport_size().width >= px(768.);
        let gap = if wide && width.is_some() { 16. } else { 12. };
        let count = self.tabs.len();
        let slots = Slots::new(width, count, gap);

        let dragged = drag.filter(|drag| drag.moved);
        let shift = dragged.as_ref().map(|drag| (drag.from, drag.to));
        let mut lefts: Vec<f32> = Vec::with_capacity(count);
        for (index, tab) in self.tabs.iter().enumerate() {
            let drops = state.read(cx).drops.get(&tab.id).copied();
            let target = slots.left(shifted(index, shift));
            lefts.push(window.with_id(tab.id.clone(), |window| {
                window.with_id(("spring", drops.unwrap_or(0)), |window| {
                    follow(target, window, cx)
                })
            }));
        }
        let settle = if reduce {
            Transition::NONE
        } else {
            Transition::tween(SETTLE, Ease::CSS_OUT)
        };
        if let Some(drag) = &dragged {
            let end = slots.left(drag.to);
            let (target, transition) = match drag.released {
                Some(_) => (end, settle),
                None => (drag.left, Transition::NONE),
            };
            let left = animated(("drag", drag.nth), target, transition, window, cx);
            lefts[drag.from] = left;
            if let Some(released) = drag.released
                && left == end
            {
                let others = lefts
                    .iter()
                    .enumerate()
                    .all(|(index, left)| (left - slots.left(shifted(index, shift))).abs() < 0.5);
                let late = motion::now(cx) - released > f64::from(SETTLE) + PATIENCE;
                if others || late {
                    self.commit(drag.nth, &state, window, cx);
                } else {
                    window.request_animation_frame();
                }
            }
        }
        // While a tab is held, the shape goes with the active one.
        let (surface, transition) = if dragged.is_some() {
            (lefts[active], Transition::NONE)
        } else {
            (slots.left(active), settle)
        };
        let surface = animated_from("surface", INSET, surface, transition, window, cx);
        let shape = width.map(|width| {
            drawing(move |bounds, window, _| {
                let at = Placement::at(bounds.origin, 1.);
                outline(surface, width, slots.width).fill(at, rgb(PAPER), window);
            })
            .absolute()
            .left_0()
            .right_0()
            .top_0()
            .h(px(RAIL_HEIGHT + PANEL_RADIUS))
        });
        let holds_active = shift.is_some_and(|(from, _)| from == active);
        let (over, under) = if holds_active {
            (shape, None)
        } else {
            (None, shape)
        };

        let label = self.tabs[active].label.clone();
        if let Some(content) = &self.tabs[active].content {
            let content = content.clone();
            let id = active_id.clone();
            state.update(cx, |state, _| state.contents.insert(id, content));
        }
        let panel = panel(&state, active_id, label, reduce, window, cx);

        let stops = self.tabs.iter().map(|tab| {
            let focus = window.with_id(tab.id.clone(), |window| {
                let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
                focus.read(cx).clone()
            });
            (tab.id.clone(), (!tab.disabled).then_some(focus))
        });
        let rail = Rail {
            stops: Rc::new(stops.collect()),
            state,
            slots,
            pick,
            on_order_change: self.on_order_change,
            on_close: self.on_close,
            close_label: self.close_label,
        };
        let mut tabs: Vec<_> = self
            .tabs
            .into_iter()
            .enumerate()
            .map(|(index, tab)| {
                let held = shift.is_some_and(|(from, _)| from == index);
                let layer = (held, index == active);
                let place = Place {
                    index,
                    left: lefts[index],
                    active: index == active,
                    held,
                };
                (layer, rail.tab(tab, place, window, cx))
            })
            .collect();
        // The held tab is over the active one, and that over the rest.
        tabs.sort_by_key(|(layer, _)| *layer);

        let mut root = div()
            .id("tabs")
            .relative()
            .min_w_0()
            .flex()
            .flex_col()
            .rounded(px(32.))
            .bg(rgb(0x292929))
            .text_color(white());
        root.style().refine(&self.style);
        root.child(bounds.probe())
            .children(under)
            .child(div().flex_none().h(px(RAIL_HEIGHT)))
            .child(panel)
            .children(over)
            // Unmeasured tabs would show in the wrong place for a frame.
            .when(width.is_some(), |this| {
                this.child(
                    div()
                        .id("rail")
                        .absolute()
                        .left_0()
                        .right_0()
                        .top_0()
                        .h(px(RAIL_HEIGHT))
                        .tab_group()
                        .role(Role::TabList)
                        .aria_label(self.aria_label)
                        .aria_orientation(Orientation::Horizontal)
                        .children(tabs.into_iter().map(|(_, tab)| tab)),
                )
            })
            .into_any_element()
    }

    fn commit(&self, nth: usize, state: &Entity<State>, window: &mut Window, cx: &mut App) {
        let (state, on_order_change) = (state.clone(), self.on_order_change.clone());
        window.defer(cx, move |window, cx| {
            let order = state.update(cx, |state, cx| {
                cx.notify();
                state.drop(nth)
            });
            if let Some((order, report)) = order.zip(on_order_change) {
                report(&order, window, cx);
            }
        });
    }
}

struct Place {
    index: usize,
    left: f32,
    active: bool,
    held: bool,
}

impl Rail {
    fn tab(&self, tab: MorphingTab, place: Place, window: &mut Window, cx: &mut App) -> AnyElement {
        window.with_id(tab.id.clone(), |window| {
            let Place {
                index,
                left,
                active,
                held,
            } = place;
            let hover = pointer("hover", window, cx);
            let highlight = (!active).then(|| {
                let color = if held {
                    rgb(0x3a3a3a).into()
                } else if hover.hovered {
                    alpha(white(), 0.06)
                } else {
                    gpui::transparent_black()
                };
                let fade = Transition::css(0.2, Ease::TAILWIND);
                let color = animated("highlight", color, fade, window, cx);
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top_0()
                    .bottom_2()
                    .rounded(px(20.))
                    .bg(color)
            });
            let on_close_button = pointer("close-hover", window, cx);
            // The close button lies on the tab's own button, but isn't part of it.
            let beside = !on_close_button.hovered;
            let close = self.on_close.clone().map(|on_close| {
                let label = self.close_label.replace("{label}", &tab.label);
                let id = tab.id.clone();
                close_button(label.into(), index, active, on_close_button, window, cx)
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(move |_, window, cx| on_close(&id, window, cx))
            });
            let (id, disabled) = (tab.id.clone(), tab.disabled);
            let element = hover
                .track(div().id(tab.id.clone()))
                .absolute()
                .top_0()
                .left(px(left))
                .w(px(self.slots.width))
                .h(px(RAIL_HEIGHT))
                // One tab may pass over another, which is not hovered then.
                .block_mouse_except_scroll()
                .map(|this| match (disabled, held) {
                    (true, _) => this.cursor_not_allowed(),
                    (_, true) => this.cursor_grabbing(),
                    _ => this.cursor_grab(),
                })
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .top(px(RAIL_HEIGHT - TAB_HEIGHT))
                        .h(px(TAB_HEIGHT))
                        .children(highlight)
                        .child(self.button(tab, &place, beside, window, cx))
                        .children(close),
                );
            if disabled {
                return element.into_any_element();
            }
            let (state, slots) = (self.state.clone(), self.slots);
            draggable("drag", element, window, cx, move |event, _, cx| {
                let now = motion::now(cx);
                state.update(cx, |state, cx| {
                    let changed = match event.phase {
                        DragPhase::Start => {
                            state.press(&id, slots);
                            false
                        }
                        DragPhase::Move => state.drag(&id, f32::from(event.offset.x), slots),
                        DragPhase::End => {
                            state.release(&id, now);
                            true
                        }
                    };
                    if changed {
                        cx.notify();
                    }
                });
            })
            .into_any_element()
        })
    }

    fn button(
        &self,
        tab: MorphingTab,
        place: &Place,
        hoverable: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let Place {
            index,
            active,
            held,
            ..
        } = *place;
        let hover = pointer("button-hover", window, cx);
        let color: Hsla = if active {
            rgb(0x181818).into()
        } else if hover.hovered && hoverable {
            white()
        } else {
            alpha(white(), 0.7)
        };
        let color = animated("color", color, Transition::CSS, window, cx);
        let focus = self.stops[index].1.clone();
        let ringed = focus
            .as_ref()
            .is_some_and(|focus| focus_visible("ring", focus, window, cx));
        let ring = if ringed { 1. } else { 0. };
        let ring = animated("ring-opacity", ring, Transition::CSS, window, cx);
        let ring = (ring > 0.).then(|| {
            let line = div().absolute().left_1().right_1().top_1();
            if active {
                line.bottom_0()
                    .rounded_t(px(20.))
                    .border_x_2()
                    .border_t_2()
                    .border_color(alpha(black(), 0.2 * ring))
            } else {
                line.bottom_2()
                    .rounded(px(16.))
                    .border_2()
                    .border_color(alpha(white(), 0.6 * ring))
            }
        });
        let icon = tab.icon.map(|icon| {
            div()
                .size_8()
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .child(icon)
        });
        let button = hover
            .track(div().id("button"))
            .relative()
            .size_full()
            .flex()
            .items_center()
            .gap_2()
            .px_3()
            .when(!active, |this| this.pb_2())
            .text_color(color)
            .role(Role::Tab)
            .aria_label(tab.label.clone())
            .aria_selected(active)
            .aria_position_in_set(index + 1)
            .aria_size_of_set(self.stops.len())
            .children(ring)
            .children(icon)
            .child(
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .type_px(16., 16.)
                    .medium()
                    .child(text(tab.label).tracking(tracking::TIGHT).truncate()),
            );
        let Some(focus) = focus else {
            return button;
        };
        let (state, pick, id) = (self.state.clone(), self.pick.clone(), tab.id.clone());
        let button = button
            .track_focus(&focus.tab_index(2 * index as isize).tab_stop(active))
            .when(!held, |this| this.cursor_pointer())
            .on_click(move |_, window, cx| {
                // The release at the end of a drag is no click.
                let dragged = state.read(cx).drag.as_ref();
                if dragged.is_none_or(|drag| drag.id != id || !drag.moved) {
                    pick(&id, window, cx);
                }
            });
        let (state, pick, stops) = (self.state.clone(), self.pick.clone(), self.stops.clone());
        let id = tab.id;
        let on_order_change = self.on_order_change.clone();
        button.on_key_down(move |event, window, cx| {
            let right = match event.keystroke.key.as_str() {
                "left" => false,
                "right" => true,
                _ => return,
            };
            cx.stop_propagation();
            if !event.keystroke.modifiers.alt {
                if let Some((id, focus)) = neighbour(&stops, index, right) {
                    pick(id, window, cx);
                    focus.focus(window, cx);
                }
                return;
            }
            let order = state.update(cx, |state, cx| {
                cx.notify();
                state.step(&id, right)
            });
            if let Some((order, report)) = order.zip(on_order_change.as_ref()) {
                report(&order, window, cx);
            }
        })
    }
}

/// The next enabled tab to one side, going round.
fn neighbour<T>(
    stops: &[(SharedString, Option<T>)],
    from: usize,
    right: bool,
) -> Option<(&SharedString, &T)> {
    let count = stops.len();
    (1..count).find_map(|step| {
        let step = if right { step } else { count - step };
        let (id, stop) = &stops[(from + step) % count];
        stop.as_ref().map(|stop| (id, stop))
    })
}

fn close_button(
    label: SharedString,
    index: usize,
    active: bool,
    hover: PointerTracker,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let focus = window.use_keyed_state("close-focus", cx, |_, cx| cx.focus_handle());
    let focus = focus.read(cx).clone();
    let ringed = focus_visible("close-ring", &focus, window, cx);
    let clear = gpui::transparent_black();
    let (background, color): (Hsla, Hsla) = match (active, hover.hovered) {
        (true, false) => (clear, rgb(0x9aa0a8).into()),
        (true, true) => (alpha(black(), 0.06), rgb(0x4b5563).into()),
        (false, false) => (clear, alpha(white(), 0.45)),
        (false, true) => (alpha(white(), 0.08), alpha(white(), 0.8)),
    };
    let background = animated("close-background", background, Transition::CSS, window, cx);
    let color = animated("close-color", color, Transition::CSS, window, cx);
    hover
        .track(div().id("close"))
        .absolute()
        .right_2()
        .top(px(if active { 16. } else { 12. }))
        .size_6()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(background)
        .text_color(color)
        .cursor_pointer()
        .role(Role::Button)
        .aria_label(label)
        .track_focus(&focus.tab_index(2 * index as isize + 1).tab_stop(true))
        .when(ringed, |this| {
            this.child(box_shadow(px(12.), [ring(2., color)]))
        })
        .child(lucide::X.size_3p5().stroke_width(1.5))
}

/// The active tab's content, and the one it takes over from while that fades.
fn panel(
    state: &Entity<State>,
    active: SharedString,
    label: SharedString,
    reduce: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let (enter, exit) = if reduce {
        let fade = |seconds| Transition::tween(seconds, Ease::OUT);
        (fade(0.12), fade(0.08))
    } else {
        (motion::SPRING_PRESS, Transition::tween(0.12, Ease::OUT))
    };
    let present = presence_list("panels", &[active], enter, exit, window, cx);
    let contents = state.update(cx, |state, _| {
        state
            .contents
            .retain(|id, _| present.iter().any(|item| item.key == *id));
        state.contents.clone()
    });
    let layers: Vec<_> = present
        .into_iter()
        .map(|item| {
            window.with_id(item.key.clone(), |window| {
                let open = item.presence.open;
                let transition = if open { enter } else { exit };
                let mut value = |id: &'static str, from: f32, shown: f32, to: f32| {
                    let from = if item.initial { shown } else { from };
                    let target = if open { shown } else { to };
                    animated_from(id, from, target, transition, window, cx)
                };
                let opacity = value("opacity", 0., 1., 0.);
                let (y, blur) = if reduce {
                    (0., 0.)
                } else {
                    (value("y", 8., 0., -5.), value("blur", 6., 0., 5.))
                };
                let content = contents.get(&item.key).map(|content| content(window, cx));
                let content = div()
                    .w_full()
                    .min_h(px(256.))
                    .children(content)
                    // Leaving content takes no more clicks.
                    .when(!open, |this| {
                        this.relative().child(div().id("inert").cover().occlude())
                    });
                let layer = effect(content)
                    .opacity(opacity)
                    .blur(blur.max(0.))
                    .transform(Transform::new().translate(0., y));
                div()
                    .w_full()
                    .when(!open, |this| this.absolute().top_0().left_0())
                    .child(layer)
            })
        })
        .collect();
    let surface = div()
        .id("panel")
        .relative()
        .min_h(px(256.))
        .rounded(px(PANEL_RADIUS))
        .bg(rgb(PAPER))
        .text_color(rgb(0x181818))
        .role(Role::TabPanel)
        .aria_label(label)
        .children(layers);
    div()
        .mx(px(INSET))
        .child(effect(surface).rounded(px(PANEL_RADIUS)).clip())
}

#[cfg(test)]
mod tests;

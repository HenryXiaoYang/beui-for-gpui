//! Reaction picker.

use crate::{
    Transform,
    interaction::focus_visible,
    number::{DigitSwap, DigitSwapDirection},
    overlay::overlay,
    palette,
    prelude::*,
    vector::{Placement, SvgPath, drawing},
};
use gpui::{ClickEvent, CursorStyle, Entity, FocusHandle, Role, accesskit::HasPopup};
use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};

type Draw = Rc<dyn Fn() -> AnyElement>;
type OnChange = Rc<dyn Fn(Option<&SharedString>, &mut Window, &mut App)>;

/// One choice of a [`ReactionPicker`].
///
/// ```
/// # use beui::{prelude::*, reaction_picker::Reaction};
/// Reaction::new("rocket", "Rocket", || div().type_px(20., 20.).child(text("🚀")));
/// ```
#[derive(Clone)]
pub struct Reaction {
    id: SharedString,
    label: SharedString,
    icon: Draw,
    color: Option<Hsla>,
    tint: Option<Tint>,
}

/// The colours of the button once a reaction is picked.
#[derive(Clone, Copy)]
struct Tint {
    border: Hsla,
    background: Hsla,
    text: Hsla,
}

impl Reaction {
    /// `label` shows above the reaction on hover, and `icon` draws it, 20 pixels large.
    pub fn new<E: IntoElement>(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        icon: impl Fn() -> E + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: Rc::new(move || icon().into_any_element()),
            color: None,
            tint: None,
        }
    }

    /// The colour of the icon in the tray and of the sparks as it lands.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// The colours of the button once this is picked.
    pub fn tint(
        mut self,
        border: impl Into<Hsla>,
        background: impl Into<Hsla>,
        text: impl Into<Hsla>,
    ) -> Self {
        self.tint = Some(Tint {
            border: border.into(),
            background: background.into(),
            text: text.into(),
        });
        self
    }
}

/// A reaction button. Pressing it grows a tray out of it with each reaction rising in turn;
/// hovering one lifts it and shows its name. The one that is picked arcs down onto the button,
/// which catches it with a burst as the count rolls. Picking it again takes it back.
///
/// It keeps its own value unless [`value`](Self::value) is given.
///
/// ```
/// # use beui::{prelude::*, reaction_picker::ReactionPicker};
/// ReactionPicker::new("react")
///     .count(24)
///     .on_change(|reaction, _, _| println!("reacted with {reaction:?}"));
/// ```
#[derive(IntoElement)]
pub struct ReactionPicker {
    id: ElementId,
    reactions: Option<Vec<Reaction>>,
    value: Option<Option<SharedString>>,
    default_value: Option<SharedString>,
    on_change: Option<OnChange>,
    count: u64,
    labels: ReactionPickerLabels,
    sound: bool,
    handle: Option<ReactionPickerHandle>,
    style: StyleRefinement,
}

/// The words of a [`ReactionPicker`].
#[derive(Clone, Debug, PartialEq)]
pub struct ReactionPickerLabels {
    /// The button's name for assistive technology before a pick, "Add reaction" by default.
    pub react: SharedString,
    /// The button's name for assistive technology after a pick, "Reacted with {reaction}" by
    /// default.
    pub reacted: SharedString,
    /// The tray's name for assistive technology, "Reactions" by default.
    pub reactions: SharedString,
    /// Name of the default thumb up, "Like" by default. As the next four, it only counts without
    /// [`ReactionPicker::reactions`].
    pub like: SharedString,
    /// Name of the default heart, "Love" by default.
    pub love: SharedString,
    /// Name of the default laughing face, "Haha" by default.
    pub haha: SharedString,
    /// Name of the default flame, "Fire" by default.
    pub fire: SharedString,
    /// Name of the default party popper, "Party" by default.
    pub party: SharedString,
}

impl Default for ReactionPickerLabels {
    fn default() -> Self {
        Self {
            react: "Add reaction".into(),
            reacted: "Reacted with {reaction}".into(),
            reactions: "Reactions".into(),
            like: "Like".into(),
            love: "Love".into(),
            haha: "Haha".into(),
            fire: "Fire".into(),
            party: "Party".into(),
        }
    }
}

/// Works a [`ReactionPicker`] from code. Keep it with your state and give it to
/// [`ReactionPicker::handle`].
#[derive(Clone, Default)]
pub struct ReactionPickerHandle(Rc<RefCell<Weak<Picker>>>);

impl ReactionPickerHandle {
    /// `None` when it is not there.
    fn picker(&self) -> Option<Rc<Picker>> {
        self.0.borrow().upgrade()
    }

    /// Opens the tray, or closes it when it is open.
    pub fn toggle(&self, window: &mut Window, cx: &mut App) {
        if let Some(picker) = self.picker() {
            picker.toggle(window, cx);
        }
    }

    /// Whether the tray is open.
    pub fn is_open(&self, cx: &App) -> bool {
        self.picker().is_some_and(|p| p.state.read(cx).open)
    }

    /// Picks a reaction from the open tray. Returns whether there was one to pick.
    pub fn pick(&self, id: &str, window: &mut Window, cx: &mut App) -> bool {
        let Some(picker) = self.picker() else {
            return false;
        };
        let index = picker.reactions.iter().position(|r| r.id == id);
        let index = index.filter(|_| picker.state.read(cx).open);
        if let Some(index) = index {
            picker.pick(index, window, cx);
        }
        index.is_some()
    }
}

impl ReactionPicker {
    /// `id` is unique among its siblings: the picked reaction is kept under it. It has five
    /// reactions and a count of 0.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            reactions: None,
            value: None,
            default_value: None,
            on_change: None,
            count: 0,
            labels: ReactionPickerLabels::default(),
            sound: false,
            handle: None,
            style: StyleRefinement::default(),
        }
    }

    /// Adds one choice. The first one takes the place of the five default ones.
    pub fn reaction(self, reaction: Reaction) -> Self {
        self.reactions([reaction])
    }

    /// Adds choices in order, in place of the default like, love, haha, fire and party. Their ids
    /// must differ.
    pub fn reactions(mut self, reactions: impl IntoIterator<Item = Reaction>) -> Self {
        self.reactions.get_or_insert_default().extend(reactions);
        self
    }

    /// The id of the viewer's reaction, when the caller keeps it. `None` for no reaction.
    pub fn value(mut self, value: Option<impl Into<SharedString>>) -> Self {
        self.value = Some(value.map(Into::into));
        self
    }

    /// The id of the reaction it starts with, when it keeps its own value.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// Called with the id of the picked reaction, or `None` when the same one is picked again.
    pub fn on_change(
        mut self,
        handler: impl Fn(Option<&SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Reactions from everyone else. The viewer's own is added to it.
    pub fn count(mut self, count: u64) -> Self {
        self.count = count;
        self
    }

    /// The button's texts and the names of the default reactions in another language. English by
    /// default.
    pub fn labels(mut self, labels: ReactionPickerLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Plays swishes as the tray opens and closes, and a select on a pick.
    pub fn sound(mut self, sound: bool) -> Self {
        self.sound = sound;
        self
    }

    /// Lets code open the tray and pick, with a handle that you keep.
    pub fn handle(mut self, handle: &ReactionPickerHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }
}

impl Styled for ReactionPicker {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Each reaction rises into the tray a beat after the one before it.
const STAGGER: f32 = 0.035;
const RISE: f32 = 12.;
const SPRING_RISE: Transition = Transition::spring(520., 22., 0.6);
const SPRING_HOVER: Transition = Transition::spring(600., 26., 0.5);
const OUT: Transition = Transition::tween(0.14, Ease::OUT);
const FADE_IN: Transition = Transition::tween(0.12, Ease::OUT);
const SPRING_REVEAL: Transition = Transition::spring(340., 32., 0.8);
const SPRING_BLOB: Transition = Transition::spring(520., 34., 0.6);
const SPRING_JELLY: Transition = Transition::spring(620., 14., 0.6);
const FLIGHT_SECONDS: f32 = 0.46;
const LIFT_SCALE: f32 = 1.25;
/// It lands a touch large and squashed, and settles from there.
const LAND_SCALE: f32 = 1.15;
const SQUASH: [f32; 2] = [1.3, 0.78];
const SPARK_SECONDS: f32 = 0.5;
const SPARK_DELAY: f32 = 0.04;

const TRAY_HEIGHT: f32 = 46.;
/// A reaction's button, and the way from one to the next.
const OPTION: f32 = 36.;
const SLOT: f32 = 38.;
/// From the tray's edge to its first button: border and padding.
const TRAY_INSET: f32 = 5.;
const TRAY_GAP: f32 = 8.;
/// The middle of the button's icon, from the button's top left corner.
const ICON: [f32; 2] = [21., 18.];

/// A reaction in the air, and what the button showed before it was picked.
#[derive(Clone)]
struct Flight {
    reaction: Reaction,
    previous: Option<Reaction>,
    from: [f32; 2],
    scale: f32,
    at: f64,
}

/// Where the reaction is, its scale and its degrees, `seconds` into a flight.
fn flight_pose(from: [f32; 2], scale: f32, seconds: f32) -> ([f32; 2], f32, f32) {
    let t = (seconds / FLIGHT_SECONDS).clamp(0., 1.);
    // Up slowing into the peak, and down speeding out of it.
    let arc = |[start, peak, end]: [f32; 3], down: Ease| {
        if t < 0.4 {
            start + (peak - start) * Ease::OUT.at(t / 0.4)
        } else {
            peak + (end - peak) * down.at((t - 0.4) / 0.6)
        }
    };
    let x = from[0] + (ICON[0] - from[0]) * Ease::IN_OUT.at(t);
    let y = arc([from[1], from[1].min(ICON[1]) - 18., ICON[1]], Ease::IN);
    (
        [x, y],
        arc([scale, 1.4, LAND_SCALE], Ease::IN),
        arc([0., -12., 0.], Ease::IN_OUT),
    )
}

struct State {
    /// Its own value, when the caller doesn't keep it.
    own: Option<SharedString>,
    open: bool,
    /// The hovered or focused reaction.
    active: Option<usize>,
    /// The one that had focus in the last frame.
    focused: Option<usize>,
    flight: Option<Flight>,
    /// Counts landings, and when the last one was.
    catches: usize,
    caught_at: f64,
    /// Whose icon is in the air, so the tray leaves without it.
    hidden: Option<usize>,
    /// Where each icon was drawn in the last frame, from the button's top left corner.
    centres: Vec<[f32; 2]>,
    /// Where the hover blob was in the last frame, when that was, and its speed.
    blob: (f32, f64, f32),
    trigger: FocusHandle,
    options: Vec<FocusHandle>,
}

impl State {
    /// The reaction that is lifted, given which one has focus now.
    fn follow_focus(&mut self, focused: Option<usize>) {
        if self.focused != focused {
            if focused.is_some() {
                self.active = focused;
            } else if self.active == self.focused {
                self.active = None;
            }
            self.focused = focused;
        }
    }
}

/// What the picker does, for the handlers and the handle.
#[derive(Clone)]
struct Picker {
    state: Entity<State>,
    reactions: Rc<[Reaction]>,
    chosen: Option<usize>,
    controlled: bool,
    sound: bool,
    on_change: Option<OnChange>,
}

impl Picker {
    fn open(&self, cx: &mut App) {
        if self.sound {
            crate::sounds::OPEN.play(cx);
        }
        self.state.update(cx, |state, cx| {
            state.open = true;
            state.hidden = None;
            cx.notify();
        });
    }

    /// Closes and hands focus back to the button when it was in the tray.
    fn close(&self, window: &mut Window, cx: &mut App) {
        let state = self.state.read(cx);
        if state.options.iter().any(|option| option.is_focused(window)) {
            let trigger = state.trigger.clone();
            window.focus(&trigger, cx);
        }
        self.state.update(cx, |state, cx| {
            state.open = false;
            state.active = None;
            cx.notify();
        });
    }

    /// Closes without a pick.
    fn dismiss(&self, window: &mut Window, cx: &mut App) {
        if self.sound {
            crate::sounds::CLOSE.play(cx);
        }
        self.close(window, cx);
    }

    fn toggle(&self, window: &mut Window, cx: &mut App) {
        if self.state.read(cx).open {
            self.dismiss(window, cx);
        } else {
            self.open(cx);
        }
    }

    /// Opens the tray with the focus on the current reaction, or the first.
    fn open_focused(&self, window: &mut Window, cx: &mut App) {
        self.open(cx);
        let start = self.chosen.unwrap_or(0);
        if let Some(option) = self.state.read(cx).options.get(start).cloned() {
            window.focus(&option, cx);
        }
    }

    fn pick(&self, index: usize, window: &mut Window, cx: &mut App) {
        let Some(reaction) = self.reactions.get(index) else {
            return;
        };
        // A second press can come before the tray that it closes has been drawn.
        if !self.state.read(cx).open {
            return;
        }
        let picked = self.chosen != Some(index);
        if self.sound {
            crate::sounds::SELECT.play_with(1., if picked { 1.1 } else { 0.85 }, cx);
        }
        let next = picked.then(|| reaction.id.clone());
        let (now, reduce) = (motion::now(cx), motion::reduced_motion(cx));
        self.state.update(cx, |state, cx| {
            if picked && reduce {
                state.catches += 1;
            } else if picked && let Some(from) = state.centres.get(index) {
                state.flight = Some(Flight {
                    reaction: reaction.clone(),
                    previous: self.chosen.map(|chosen| self.reactions[chosen].clone()),
                    from: *from,
                    scale: if state.active == Some(index) {
                        LIFT_SCALE
                    } else {
                        1.
                    },
                    at: now,
                });
                state.hidden = Some(index);
            }
            if !self.controlled {
                state.own = next.clone();
            }
            cx.notify();
        });
        if let Some(on_change) = &self.on_change {
            on_change(next.as_ref(), window, cx);
        }
        self.close(window, cx);
    }
}

impl RenderOnce for ReactionPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| self.render_in_scope(window, cx).id(id))
    }
}

impl ReactionPicker {
    fn render_in_scope(self, window: &mut Window, cx: &mut App) -> gpui::Div {
        let reduce = motion::reduced_motion(cx);
        let reactions: Rc<[Reaction]> = match self.reactions {
            Some(reactions) => reactions.into(),
            None => defaults(&self.labels, cx.theme().dark).into(),
        };
        let state = window.use_keyed_state("state", cx, |_, cx| State {
            own: self.default_value.clone(),
            open: false,
            active: None,
            focused: None,
            flight: None,
            catches: 0,
            caught_at: f64::NEG_INFINITY,
            hidden: None,
            centres: Vec::new(),
            blob: (0., 0., 0.),
            trigger: cx.focus_handle(),
            options: Vec::new(),
        });
        let now = motion::now(cx);
        let controlled = self.value.is_some();
        let (value, flight) = state.update(cx, |state, cx| {
            while state.options.len() < reactions.len() {
                state.options.push(cx.focus_handle());
            }
            let focused = state.options.iter().position(|o| o.is_focused(window));
            state.follow_focus(focused.filter(|_| state.open));
            let landed = |flight: &mut Flight| (now - flight.at) as f32 >= FLIGHT_SECONDS;
            if state.flight.take_if(landed).is_some() {
                state.catches += 1;
                state.caught_at = now;
            }
            let value = self.value.unwrap_or_else(|| state.own.clone());
            (value, state.flight.clone())
        });
        let chosen = reactions.iter().position(|r| Some(&r.id) == value.as_ref());
        // The button on screen owns it, so the handle's is gone together with that.
        let picker = Rc::new(Picker {
            state,
            reactions,
            chosen,
            controlled,
            sound: self.sound,
            on_change: self.on_change,
        });
        if let Some(handle) = &self.handle {
            *handle.0.borrow_mut() = Rc::downgrade(&picker);
        }
        let total = self.count + u64::from(value.is_some());
        let place = bounds_tracker("place", window, cx);
        let origin = place.get(cx).map(|bounds| bounds.origin);
        let trigger = picker.trigger(flight.as_ref(), total, &self.labels, reduce, window, cx);
        let tray = picker.tray(self.labels.reactions.clone(), reduce, window, cx);
        let tray = tray.zip(origin).map(|(tray, origin)| {
            let panel = bounds_tracker("panel", window, cx);
            let layer = overlay(
                "tray",
                div()
                    .absolute()
                    .left(origin.x)
                    .top(origin.y - px(TRAY_GAP + TRAY_HEIGHT))
                    .child(panel.probe())
                    .child(tray),
            );
            if picker.state.read(cx).open {
                let picker = picker.clone();
                layer
                    .panel(&panel)
                    .ignore(&place)
                    .on_dismiss(move |_, window, cx| picker.dismiss(window, cx))
            } else {
                layer
            }
        });
        let flight = flight.zip(origin).map(|(flight, origin)| {
            window.request_animation_frame();
            let seconds = (now - flight.at) as f32;
            let ([x, y], scale, degrees) = flight_pose(flight.from, flight.scale, seconds);
            let transform = Transform::new()
                .translate(x, y)
                .scale(scale)
                .rotate(degrees);
            let icon = div()
                .absolute()
                .left(origin.x - px(10.))
                .top(origin.y - px(10.))
                .size_5()
                .flex()
                .items_center()
                .justify_center()
                .when_some(flight.reaction.color, |this, color| this.text_color(color))
                .child((flight.reaction.icon)());
            overlay("flight", effect(icon).transform(transform))
        });
        let mut root = div()
            .relative()
            .flex()
            .flex_none()
            .child(place.probe())
            .child(trigger)
            .children(tray)
            .children(flight);
        root.style().refine(&self.style);
        root
    }
}

impl Picker {
    fn trigger(
        self: &Rc<Self>,
        flight: Option<&Flight>,
        total: u64,
        labels: &ReactionPickerLabels,
        reduce: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let (open, catches, caught_at, focus) = {
            let state = self.state.read(cx);
            (
                state.open,
                state.catches,
                state.caught_at,
                state.trigger.clone(),
            )
        };
        let chosen = self.chosen.map(|chosen| &self.reactions[chosen]);
        // While a reaction is in the air the button still shows what it had.
        let shown = match flight {
            Some(flight) => flight.previous.as_ref(),
            None => chosen,
        };
        let pointer = pointer("pointer", window, cx);
        let tint = shown.and_then(|shown| shown.tint).unwrap_or(Tint {
            border: theme.border,
            background: if pointer.hovered {
                alpha(theme.muted, 0.6)
            } else {
                gpui::transparent_black()
            },
            text: if pointer.hovered {
                theme.foreground
            } else {
                theme.muted_foreground
            },
        });
        let fade = Transition::css(0.2, Ease::TAILWIND);
        let border = animated("border", tint.border, fade, window, cx);
        let background = animated("background", tint.background, fade, window, cx);
        let color = animated("color", tint.text, fade, window, cx);
        let scale = if pointer.pressed && !reduce { 0.94 } else { 1. };
        let scale = animated("scale", scale, motion::SPRING_PRESS, window, cx);

        let since = (motion::now(cx) - caught_at) as f32;
        let sparks = chosen
            .filter(|_| since < SPARK_SECONDS + SPARK_DELAY && !reduce)
            .map(|chosen| {
                window.request_animation_frame();
                sparks(since, chosen.color.unwrap_or(color))
            });
        let icon = icon(shown, catches, reduce, window, cx);
        let label = match chosen {
            Some(chosen) => labels.reacted.replace("{reaction}", &chosen.label).into(),
            None => labels.react.clone(),
        };
        let ringed = focus_visible("ringed", &focus, window, cx);
        let (press, key) = (self.clone(), self.clone());
        let button = div()
            .id("trigger")
            .relative()
            .flex()
            .flex_none()
            .h_9()
            .items_center()
            .gap_1p5()
            .rounded_full()
            .border_1()
            .border_color(border)
            .pr_3p5()
            .pl_2p5()
            .type_sm()
            .medium()
            .text_color(color)
            .bg(background)
            .role(Role::Button)
            .aria_label(label)
            .aria_expanded(open)
            .aria(|node| node.set_has_popup(HasPopup::Menu))
            .when(ringed, |this| {
                let ring = ring(2., alpha(theme.ring, 0.5));
                this.child(box_shadow(px(18.), [ring]).border(1.))
            })
            .child(
                div()
                    .relative()
                    .flex_none()
                    .size_5()
                    .children(sparks)
                    .child(icon),
            )
            .when(total > 0, |this| {
                this.child(DigitSwap::new("count", total.to_string()).direction(
                    if chosen.is_some() {
                        DigitSwapDirection::Up
                    } else {
                        DigitSwapDirection::Down
                    },
                ))
            });
        let button = pointer
            .track(button)
            .track_focus(&focus.tab_stop(true))
            .cursor(CursorStyle::PointingHand)
            .on_key_down(move |event, window, cx| {
                if event.keystroke.key == "up" && !key.state.read(cx).open {
                    key.open_focused(window, cx);
                    cx.stop_propagation();
                }
            })
            .on_click(move |event, window, cx| {
                if matches!(event, ClickEvent::Keyboard(_)) && !press.state.read(cx).open {
                    press.open_focused(window, cx);
                } else {
                    press.toggle(window, cx);
                }
            });
        effect(button).transform(Transform::new().scale(scale))
    }

    /// `None` once it has left.
    fn tray(
        &self,
        label: SharedString,
        reduce: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<impl IntoElement + use<>> {
        let theme = *cx.theme();
        let (open, active, hidden) = {
            let state = self.state.read(cx);
            (state.open, state.active, state.hidden)
        };
        // 1 is a circle over the button's icon, 0 is fully open.
        let reveal = match open {
            _ if reduce => 0.,
            true => animated("reveal", 0., SPRING_REVEAL, window, cx),
            false => animated("reveal", 1., OUT, window, cx),
        };
        let fade = motion::presence("open", open, FADE_IN, OUT, window, cx)?;
        window.with_id("tray", |window| {
            let go = if open { motion::SPRING_PANEL } else { OUT };
            let y = animated_from("y", 8., if open { 0. } else { 6. }, go, window, cx);
            let scale = if open { 1. } else { 0.85 };
            let scale = animated_from("scale", 0.85, scale, go, window, cx);
            let (y, scale) = if reduce { (0., 1.) } else { (y, scale) };
            let blob = self.blob(active, reduce, theme.muted, window, cx);

            let mut centres = Vec::new();
            let mut chips = Vec::new();
            let mut options = Vec::new();
            for index in 0..self.reactions.len() {
                let lifted = active == Some(index) && !reduce;
                let near = active.is_some_and(|active| active.abs_diff(index) == 1) && !reduce;
                let left = TRAY_INSET + SLOT * index as f32;
                window.with_id(("option", index), |window| {
                    let delay = if reduce { 0. } else { index as f32 * STAGGER };
                    let there = FADE_IN.delay(delay);
                    let opacity = animated_from("opacity", 0., 1., there, window, cx);
                    let start = if reduce { 0. } else { RISE };
                    let rise =
                        animated_from("rise", start, 0., SPRING_RISE.delay(delay), window, cx);
                    let (up, size) = match (lifted, near) {
                        (true, _) => (-6., LIFT_SCALE),
                        (_, true) => (-2., 1.08),
                        _ => (0., 1.),
                    };
                    let up = animated("up", up, SPRING_HOVER, window, cx);
                    let size = animated("size", size, SPRING_HOVER, window, cx);
                    // As the tray's transform moves it, around the middle of the button's icon.
                    let [x, middle] = [left + 18., -TRAY_GAP - TRAY_INSET - 18. + rise + up];
                    centres.push([20. + (x - 20.) * scale, 18. + (middle - 18.) * scale + y]);
                    let icon = div()
                        .size_5()
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(hidden != Some(index), |this| {
                            this.child((self.reactions[index].icon)())
                        });
                    let icon =
                        effect(icon).transform(Transform::new().translate(0., up).scale(size));
                    let option = self.option(index, open, icon.into_any_element(), window, cx);
                    options.push(
                        effect(option)
                            .transform(Transform::new().translate(0., rise))
                            .opacity(opacity),
                    );
                    let chip = motion::presence("chip", lifted, SPRING_HOVER, OUT, window, cx);
                    chips.extend(chip.map(|chip| {
                        let y = 4. * (1. - chip.progress) + rise;
                        let label = self.reactions[index].label.clone();
                        let chip = effect(name_chip(label, cx))
                            .transform(Transform::new().translate(0., y))
                            .opacity(chip.progress.clamp(0., 1.) * opacity);
                        div()
                            .absolute()
                            .left(px(left))
                            .w(px(OPTION))
                            .bottom(px(TRAY_HEIGHT - TRAY_INSET + 10.))
                            .flex()
                            .justify_center()
                            .child(chip)
                    }));
                });
            }
            self.state.update(cx, |state, _| state.centres = centres);

            let (leave, keys) = (self.state.clone(), self.state.clone());
            let count = self.reactions.len();
            let mut pill = div()
                .id("pill")
                .relative()
                .flex()
                .flex_none()
                .h(px(TRAY_HEIGHT))
                .items_center()
                .gap_0p5()
                .rounded_full()
                .border_1()
                .border_color(theme.border)
                .bg(theme.background)
                .p_1()
                .children(blob)
                .children(options);
            if open {
                pill = pill
                    .role(Role::Group)
                    .aria_label(label)
                    .occlude()
                    .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
                    .on_hover(move |inside, _, cx| {
                        if !inside {
                            leave.update(cx, |state, cx| {
                                state.active = None;
                                cx.notify();
                            });
                        }
                    })
                    .on_key_down(move |event, window, cx| {
                        let step = match event.keystroke.key.as_str() {
                            "right" => 1,
                            "left" => count.saturating_sub(1),
                            _ => return,
                        };
                        let state = keys.read(cx);
                        let focused = state.options.iter().position(|o| o.is_focused(window));
                        if let Some(focused) = focused {
                            let next = state.options[(focused + step) % count].clone();
                            window.focus(&next, cx);
                            cx.stop_propagation();
                        }
                    });
            }
            let mut pill = effect(pill);
            if reveal > 0. {
                pill = pill.mask(
                    drawing(move |bounds, window, _| {
                        let size = bounds.size;
                        let width =
                            f32::from(size.width) - f32::from(size.width - size.height) * reveal;
                        capsule(width, size.height.into()).fill(
                            Placement::at(bounds.origin, 1.),
                            gpui::black(),
                            window,
                        );
                    })
                    .size_full(),
                );
            }
            // It rises out of the button's icon and sinks back into it.
            let width = 2. * TRAY_INSET + SLOT * count as f32 - (SLOT - OPTION);
            Some(
                effect(div().relative().child(pill).children(chips))
                    .origin(20. / width, (TRAY_HEIGHT + 26.) / TRAY_HEIGHT)
                    .transform(Transform::new().translate(0., y).scale(scale))
                    .opacity(fade.progress),
            )
        })
    }

    fn option(
        &self,
        index: usize,
        open: bool,
        icon: AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let reaction = &self.reactions[index];
        let picked = self.chosen == Some(index);
        let focus = self.state.read(cx).options[index].clone();
        let ringed = focus_visible("ringed", &focus, window, cx);
        let background = if picked {
            theme.muted
        } else {
            gpui::transparent_black()
        };
        let background = animated("background", background, Transition::CSS, window, cx);
        let option = div()
            .id(("option", index))
            .relative()
            .flex()
            .flex_none()
            .size_9()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(background)
            .when_some(reaction.color, |this, color| this.text_color(color))
            .role(Role::Button)
            .aria_label(reaction.label.clone())
            .aria_toggled(picked.into())
            .when(ringed && open, |this| {
                let ring = ring(2., alpha(theme.ring, 0.5));
                this.child(box_shadow(px(18.), [ring]))
            })
            .child(icon);
        if !open {
            return option;
        }
        let (hover, pick) = (self.state.clone(), self.clone());
        // Arrow keys reach the others.
        let stop = index == self.chosen.unwrap_or(0);
        option
            .track_focus(&focus.tab_stop(stop))
            .cursor(CursorStyle::PointingHand)
            .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
            .on_hover(move |inside, _, cx| {
                if *inside {
                    hover.update(cx, |state, cx| {
                        state.active = Some(index);
                        cx.notify();
                    });
                }
            })
            .on_click(move |_, window, cx| pick.pick(index, window, cx))
    }

    /// The blob that glides under whichever reaction is lifted, stretching with its speed.
    fn blob(
        &self,
        active: Option<usize>,
        reduce: bool,
        color: Hsla,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<impl IntoElement + use<>> {
        let last = window.use_keyed_state("blob-at", cx, |_, _| (None, 0, 0usize));
        let (before, index, nth) = *last.read(cx);
        let index = active.unwrap_or(index);
        // It appears in place, then glides.
        let jumps = active.is_some() && before.is_none() || reduce;
        let nth = nth + usize::from(jumps);
        last.update(cx, |last, _| *last = (active, index, nth));
        let x = index as f32 * SLOT;
        let x = if reduce {
            x
        } else {
            motion::follow(("blob-x", nth), x, SPRING_BLOB, window, cx)
        };
        let shown = if active.is_some() { 1. } else { 0. };
        let opacity = animated("blob-opacity", shown, OUT, window, cx);
        let now = motion::now(cx);
        let speed = self.state.update(cx, |state, _| {
            let (from, at, speed) = state.blob;
            let speed = match now - at {
                _ if jumps => 0.,
                // Rendered again within a frame.
                passed if passed <= 0. => speed,
                passed => (x - from) / passed as f32,
            };
            state.blob = (x, now, speed);
            speed
        });
        let stretch = (speed.abs() / 2200.).min(0.45);
        (opacity > 0.).then(|| {
            div().absolute().top_1().left_1().child(
                effect(div().size_9().rounded_full().bg(color))
                    .transform(
                        Transform::new()
                            .translate(x, 0.)
                            .scale_xy(1. + stretch, 1. - stretch * 0.35),
                    )
                    .opacity(opacity),
            )
        })
    }
}

/// The name that rides above the lifted reaction.
fn name_chip(label: SharedString, cx: &App) -> gpui::Div {
    let theme = cx.theme();
    div()
        .flex_none()
        .rounded_full()
        .border_1()
        .border_color(theme.border)
        .bg(theme.background)
        .px_2()
        .py_0p5()
        .type_px(11., 16.5)
        .medium()
        .text_color(theme.foreground)
        .child(text(label).nowrap())
}

/// The button's icon. A caught reaction takes over from the flying one at its size and wobbles
/// back into shape.
fn icon(
    shown: Option<&Reaction>,
    catches: usize,
    reduce: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let key = shown.map(|shown| (shown.id.clone(), catches));
    let present = motion::presence_list("icons", &[key], OUT, OUT, window, cx);
    let icons = present.into_iter().map(|item| {
        let id = match &item.key {
            Some((id, catches)) => format!("{id}-{catches}"),
            None => "none".to_string(),
        };
        window.with_id(SharedString::from(id), |window| {
            let open = item.presence.open;
            // One that leaves may be gone from the props.
            let draw = window.use_keyed_state("draw", cx, |_, _| None::<Draw>);
            if open {
                draw.update(cx, |draw, _| *draw = shown.map(|shown| shown.icon.clone()));
            }
            let draw = draw.read(cx).clone();
            let caught = item.key.is_some();
            let enter = if caught {
                SPRING_JELLY
            } else {
                motion::SPRING_PRESS
            };
            let go = if open { enter } else { OUT };
            let start = match caught {
                _ if item.initial => [1., 1., 1., 0.],
                true if !reduce => [1., LAND_SCALE * SQUASH[0], LAND_SCALE * SQUASH[1], 0.],
                _ => [0., 0.5, 0.5, -6.],
            };
            let end = if open {
                [1., 1., 1., 0.]
            } else {
                [0., 0.8, 0.8, 6.]
            };
            let names = ["opacity", "width", "height", "y"];
            let mut now = [0.; 4];
            for (index, name) in names.into_iter().enumerate() {
                now[index] = animated_from(name, start[index], end[index], go, window, cx);
            }
            let [opacity, width, height, y] = now;
            let transform = if reduce {
                Transform::new()
            } else {
                Transform::new().translate(0., y).scale_xy(width, height)
            };
            let icon = match draw {
                Some(draw) => draw(),
                None => lucide::SMILE_PLUS.px(20.).into_any_element(),
            };
            let icon = div()
                .cover()
                .flex()
                .items_center()
                .justify_center()
                .child(icon);
            effect(icon)
                .transform(transform)
                .opacity(opacity.clamp(0., 1.))
        })
    });
    let icons: Vec<_> = icons.collect();
    div().cover().children(icons)
}

/// Eight sparks flying off, near and far in turn.
fn sparks(seconds: f32, color: Hsla) -> impl IntoElement {
    drawing(move |bounds, window, _| {
        for index in 0..8 {
            let (distance, size, delay) = if index % 2 == 0 {
                (18., 4., 0.)
            } else {
                (13., 3., SPARK_DELAY)
            };
            let t = ((seconds - delay) / SPARK_SECONDS).clamp(0., 1.);
            let angle = std::f32::consts::TAU * index as f32 / 8.;
            let reach = distance * Ease::OUT.at(t);
            let opacity = motion::keyframes(&[0., 1., 0.], &[], Ease::LINEAR, Ease::OUT.at(t));
            let middle = bounds.center() + point(px(angle.cos() * reach), px(angle.sin() * reach));
            SvgPath::parse("M-1 0a1 1 0 1 0 2 0a1 1 0 1 0-2 0Z").fill(
                Placement::at(middle, size / 2.),
                alpha(color, opacity),
                window,
            );
        }
    })
    .cover()
}

/// A box with round ends.
fn capsule(width: f32, height: f32) -> SvgPath {
    let r = height / 2.;
    SvgPath::builder()
        .move_to(r, 0.)
        .line_to(width - r, 0.)
        .arc_to(r, r, false, true, [width - r, height])
        .line_to(r, height)
        .arc_to(r, r, false, true, [r, 0.])
        .close()
        .build()
}

fn defaults(labels: &ReactionPickerLabels, dark: bool) -> Vec<Reaction> {
    use palette::*;
    let reaction = |id: &'static str, label: &SharedString, icon: Icon, shades: [gpui::Rgba; 3]| {
        let [light, base, deep] = shades;
        Reaction::new(id, label.clone(), move || icon.px(20.))
            .color(base)
            .tint(
                alpha(base, 0.3),
                alpha(base, 0.1),
                if dark { light } else { deep },
            )
    };
    vec![
        reaction(
            "like",
            &labels.like,
            lucide::THUMBS_UP,
            [SKY_400, SKY_500, SKY_600],
        ),
        reaction(
            "love",
            &labels.love,
            lucide::HEART,
            [ROSE_400, ROSE_500, ROSE_600],
        ),
        reaction(
            "haha",
            &labels.haha,
            lucide::LAUGH,
            [AMBER_400, AMBER_500, AMBER_600],
        ),
        reaction(
            "fire",
            &labels.fire,
            lucide::FLAME,
            [ORANGE_400, ORANGE_500, ORANGE_600],
        ),
        reaction(
            "party",
            &labels.party,
            lucide::PARTY_POPPER,
            [EMERALD_400, EMERALD_500, EMERALD_600],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{MouseButton, TestAppContext, VisualTestContext};
    use std::time::Duration;

    type Log<T> = Rc<RefCell<Vec<T>>>;

    struct Stage(Box<dyn Fn() -> AnyElement>);

    impl gpui::Render for Stage {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            div().size_full().pt(px(100.)).child((self.0)())
        }
    }

    fn open(
        draw: impl Fn() -> AnyElement + 'static,
        cx: &mut TestAppContext,
    ) -> &mut VisualTestContext {
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Stage(Box::new(draw)));
        cx.update(|window, _| window.activate_window());
        frames(cx, 2);
        cx
    }

    /// Returns in how many of the frames something waited for the next one.
    fn frames(cx: &mut VisualTestContext, count: usize) -> usize {
        let mut busy = 0;
        for _ in 0..count {
            cx.executor().advance_clock(Duration::from_millis(16));
            busy += usize::from(cx.update(|window, cx| window.simulate_next_frame(cx)) > 0);
            cx.run_until_parked();
        }
        busy
    }

    /// Presses twice before anything is drawn again.
    fn double_click(cx: &mut VisualTestContext, x: f32, y: f32) {
        cx.update(|window, cx| {
            let (button, position) = (MouseButton::Left, point(px(x), px(y)));
            for _ in 0..2 {
                let down = gpui::MouseDownEvent {
                    button,
                    position,
                    click_count: 1,
                    ..Default::default()
                };
                window.dispatch_event(gpui::PlatformInput::MouseDown(down), cx);
                let up = gpui::MouseUpEvent {
                    button,
                    position,
                    click_count: 1,
                    ..Default::default()
                };
                window.dispatch_event(gpui::PlatformInput::MouseUp(up), cx);
            }
        });
        cx.run_until_parked();
    }

    fn press(key: &'static str, cx: &mut VisualTestContext) {
        cx.simulate_keystrokes(key);
        let keystroke = gpui::Keystroke::parse(key).unwrap();
        cx.simulate_event(gpui::KeyUpEvent { keystroke });
        frames(cx, 2);
    }

    #[gpui::test]
    fn it_opens_picks_once_and_gives_focus_back(cx: &mut TestAppContext) {
        let heard: Log<Option<SharedString>> = Rc::default();
        let log = heard.clone();
        let draw = move || {
            let log = log.clone();
            ReactionPicker::new("react")
                .on_change(move |value, _, _| log.borrow_mut().push(value.cloned()))
                .into_any_element()
        };
        let cx = open(draw, cx);
        cx.simulate_click(point(px(20.), px(118.)), Default::default());
        frames(cx, 40);
        double_click(cx, 23. + 38., 69.);
        assert_eq!(heard.take(), [Some("love".into())]);
        frames(cx, 60);
        // The focus is on the button again, and the tray opens on the picked one.
        cx.update(|window, cx| window.focus_next(cx));
        press("up", cx);
        frames(cx, 40);
        press("left", cx);
        press("left", cx);
        press("enter", cx);
        assert_eq!(heard.take(), [Some("party".into())]);
        press("up", cx);
        press("escape", cx);
        press("enter", cx);
        frames(cx, 40);
        press("enter", cx);
        assert_eq!(heard.take(), [None]);
        frames(cx, 100);
        assert_eq!(frames(cx, 10), 0, "it rests");
    }

    #[test]
    fn a_flight_arcs_from_the_tray_onto_the_icon() {
        let from = [61., -31.];
        assert_eq!(flight_pose(from, 1.25, 0.), (from, 1.25, 0.));
        let ([_, y], scale, degrees) = flight_pose(from, 1.25, FLIGHT_SECONDS * 0.4);
        assert!(
            (y + 49.).abs() < 0.01 && (scale - 1.4).abs() < 0.01 && (degrees + 12.).abs() < 0.1
        );
        assert_eq!(flight_pose(from, 1.25, 9.), (ICON, LAND_SCALE, 0.));
    }

    #[gpui::test]
    fn a_handle_lets_go_of_one_that_is_gone(cx: &mut TestAppContext) {
        let handle = ReactionPickerHandle::default();
        let gone = Rc::new(std::cell::Cell::new(false));
        let (own, off) = (handle.clone(), gone.clone());
        let draw = move || {
            let button = ReactionPicker::new("button").handle(&own);
            div()
                .children((!off.get()).then_some(button))
                .into_any_element()
        };
        let cx = open(draw, cx);
        assert!(handle.picker().is_some());
        gone.set(true);
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        frames(cx, 2);
        assert!(!handle.picker().is_some());
    }
}

//! The add menu, the model menu and the send button.

use super::{OnStop, OnValue, PromptAction, PromptModel, Submit};
use crate::{
    Transform,
    button::{Button, ButtonSize, ButtonVariant},
    dropdown_menu::{DropdownMenu, MenuItem, MenuRadioGroup, MenuRadioItem, MenuTrigger},
    in_sight::in_sight,
    interaction::focus_visible,
    motion::SPRING_SWAP,
    overlay::Side,
    prelude::*,
    tooltip::Tooltip,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{Entity, Role, accesskit::HasPopup};

/// Turns with the spring that icons change with.
fn turn(id: &'static str, degrees: f32, window: &mut Window, cx: &mut App) -> f32 {
    let transition = if motion::reduced_motion(cx) {
        Transition::NONE
    } else {
        SPRING_SWAP
    };
    animated(id, degrees, transition, window, cx)
}

/// The plus with the menu of actions.
pub(super) fn add_menu(
    actions: &[PromptAction],
    on_action: Option<OnValue>,
    open: Entity<bool>,
    label: SharedString,
    disabled: bool,
    cx: &App,
) -> DropdownMenu {
    let muted = cx.theme().muted_foreground;
    let name = label.clone();
    let rows = actions.iter().map(|action| {
        let (on_action, value) = (on_action.clone(), action.value.clone());
        let icon = action.icon.as_ref().map(|icon| {
            div()
                .mt_0p5()
                .flex()
                .flex_none()
                .text_color(muted)
                .child(icon.element(16.))
        });
        let description = action.description.clone().map(|description| {
            div()
                .type_px(12., 16.)
                .text_color(muted)
                .child(text(description).truncate())
        });
        MenuItem::new(action.value.clone())
            .text_value(action.label.clone())
            .disabled(action.disabled)
            .items_start()
            .children(icon)
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .child(text(action.label.clone()).truncate())
                    .children(description),
            )
            .on_select(move |window, cx| {
                if let Some(on_action) = &on_action {
                    on_action(&value, window, cx);
                }
            })
    });
    DropdownMenu::new("add")
        .disabled(disabled)
        .aria_label(label)
        .side(Side::Top)
        .side_offset(px(8.))
        .w_72()
        .entries(rows.collect::<Vec<_>>())
        .trigger(move |trigger, window, cx| add_button(trigger, name, disabled, window, cx))
        .on_open_change(move |now, _, cx| open.write(cx, now))
}

/// The plus, which turns into a cross while the menu is open.
fn add_button(
    trigger: &MenuTrigger,
    label: SharedString,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let pointer = pointer("pointer", window, cx);
    let (background, color) = match (trigger.open, pointer.hovered && !disabled) {
        (true, _) => (alpha(theme.foreground, 0.06), theme.foreground),
        (_, true) => (alpha(theme.muted, 0.6), theme.foreground),
        _ => (gpui::transparent_black(), theme.muted_foreground),
    };
    let background = animated("background", background, Transition::CSS, window, cx);
    let color = animated("color", color, Transition::CSS, window, cx);
    let degrees = turn("turn", if trigger.open { 45. } else { 0. }, window, cx);
    let button = Button::new("add")
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::Icon)
        .aria_label(label.clone())
        .disabled(disabled)
        .track_focus(&trigger.focus_handle)
        .opens(HasPopup::Menu, trigger.open)
        .bg(background)
        .text_color(color)
        .child(lucide::PLUS.size_4().rotate(degrees));
    let button = pointer.track(div().id("hover")).child(button);
    Tooltip::new("tip").label(label).child(button)
}

/// The menu of models, which opens from the name of the selected one.
pub(super) struct ModelMenu {
    pub models: Vec<PromptModel>,
    pub selected: Option<SharedString>,
    /// `None` when the caller keeps the state.
    pub own: Option<Entity<Option<SharedString>>>,
    pub on_change: Option<OnValue>,
    pub open: Entity<bool>,
    /// Shown while no model is selected.
    pub placeholder: SharedString,
    pub disabled: bool,
}

impl ModelMenu {
    pub(super) fn element(self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        // shortcut: a frame late when the input is resized, because the trigger of a
        // `DropdownMenu` can't be narrower than its content.
        let room = bounds_tracker("model-room", window, cx);
        let widest = room
            .get(cx)
            .map_or(px(208.), |room| room.size.width.min(px(208.)));
        let muted = cx.theme().muted_foreground;
        let current = self
            .models
            .iter()
            .find(|model| Some(&model.value) == self.selected.as_ref())
            .cloned();
        let rows = self.models.iter().map(|model| {
            let icon = model.icon.as_ref().map(|icon| {
                div()
                    .flex()
                    .flex_none()
                    .text_color(muted)
                    .child(icon.element(16.))
            });
            MenuRadioItem::new(model.value.clone())
                .text_value(model.label.clone())
                .disabled(model.disabled)
                .close_on_select(true)
                .children(icon)
                .child(div().min_w_0().child(text(model.label.clone()).truncate()))
        });
        let group = MenuRadioGroup::new(self.selected.unwrap_or_default())
            .items(rows)
            .on_change({
                let (own, on_change) = (self.own, self.on_change);
                move |value, window, cx| {
                    if let Some(own) = &own {
                        own.write(cx, Some(value.clone()));
                    }
                    if let Some(on_change) = &on_change {
                        on_change(value, window, cx);
                    }
                }
            });
        let (open, disabled, placeholder) = (self.open, self.disabled, self.placeholder);
        let menu = DropdownMenu::new("models")
            .disabled(disabled)
            .aria_label(placeholder.clone())
            .side(Side::Top)
            .side_offset(px(8.))
            .w_56()
            .entry(group)
            .trigger(move |trigger, window, cx| {
                model_button(trigger, current, placeholder, disabled, window, cx).max_w(widest)
            })
            .on_open_change(move |now, _, cx| open.write(cx, now));
        div()
            .relative()
            .min_w_0()
            .flex_1()
            .flex()
            .child(room.probe())
            .child(menu)
    }
}

fn model_button(
    trigger: &MenuTrigger,
    current: Option<PromptModel>,
    placeholder: SharedString,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Stateful<gpui::Div> {
    let theme = *cx.theme();
    let pointer = pointer("pointer", window, cx);
    let (background, color) = if trigger.open || pointer.hovered && !disabled {
        (alpha(theme.foreground, 0.06), theme.foreground)
    } else {
        (gpui::transparent_black(), theme.muted_foreground)
    };
    let background = animated("background", background, Transition::CSS, window, cx);
    let color = animated("color", color, Transition::CSS, window, cx);
    let degrees = turn("turn", if trigger.open { 180. } else { 0. }, window, cx);
    let ringed = focus_visible("ring", &trigger.focus_handle, window, cx) && !disabled;
    let label = current
        .as_ref()
        .map_or(placeholder, |model| model.label.clone());
    let icon = current.and_then(|model| model.icon).map(|icon| {
        div()
            .flex()
            .flex_none()
            .size_4()
            .items_center()
            .justify_center()
            .child(icon.element(14.))
    });
    let button = div()
        .id("model")
        .relative()
        .flex()
        .h_8()
        .min_w_0()
        .items_center()
        .gap_1p5()
        .rounded_full()
        .bg(background)
        .px_3()
        .type_xs()
        .text_color(color)
        .aria_label(label.clone())
        .when(ringed, |this| {
            this.child(box_shadow(px(16.), [ring(2., theme.ring)]))
        })
        .children(icon)
        .child(div().min_w_0().child(text(label).truncate()))
        .child(lucide::CHEVRON_DOWN.size_3p5().rotate(degrees));
    let focus = trigger.focus_handle.clone().tab_stop(!disabled);
    let button = pointer.track(trigger.attach(button)).track_focus(&focus);
    let button = button.aria(move |node| {
        node.set_has_popup(HasPopup::Menu);
        if disabled {
            node.set_disabled();
        }
    });
    if disabled {
        button
    } else {
        button.cursor_pointer()
    }
}

/// The button that sends the prompt, and stops the answer while there is one on its way.
pub(super) struct Send {
    /// There is something to send.
    pub ready: bool,
    pub loading: bool,
    pub submit: Submit,
    pub on_stop: Option<OnStop>,
    pub label: SharedString,
}

impl Send {
    pub(super) fn element(self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let loading = self.loading;
        let enabled = if loading {
            self.on_stop.is_some()
        } else {
            self.ready
        };
        // Not `Button`, which is dimmed while it is disabled. With nothing to send this is a quiet
        // gray chip instead, which lights up the moment there is a prompt.
        let button = window.with_id("send", |window| {
            let pointer = pointer("pointer", window, cx);
            let (background, color) = match (loading || self.ready, pointer.hovered && enabled) {
                (false, _) => (alpha(theme.foreground, 0.06), theme.muted_foreground),
                (_, true) => (alpha(theme.primary, 0.9), theme.primary_foreground),
                _ => (theme.primary, theme.primary_foreground),
            };
            let background = animated("background", background, Transition::CSS, window, cx);
            let color = animated("color", color, Transition::CSS, window, cx);
            let pressed = pointer.pressed && enabled && !motion::reduced_motion(cx);
            let scale = if pressed { 0.97 } else { 1. };
            let scale = animated("scale", scale, motion::SPRING_PRESS, window, cx);
            let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
            let focus = focus.read(cx).clone();
            let ringed = focus_visible("ring", &focus, window, cx) && enabled;
            if !enabled && focus.is_focused(window) {
                // As in a browser, a disabled button can't keep the focus.
                window.defer(cx, |window, cx| window.blur(cx));
            }
            let (submit, on_stop) = (self.submit, self.on_stop);
            let button = div()
                .id("send")
                .relative()
                .flex_none()
                .size_8()
                .rounded_full()
                .bg(background)
                .text_color(color)
                .role(Role::Button)
                .aria_label(self.label.clone())
                .aria_disabled(!enabled)
                .track_focus(&focus.tab_index(0).tab_stop(enabled))
                .when(ringed, |this| {
                    this.child(crate::shadow::browser_ring(px(9999.), 0.))
                })
                .children(icons(loading, color, window, cx))
                .when(enabled, |this| {
                    pointer
                        .track(this)
                        .cursor_pointer()
                        .on_click(move |_, window, cx| match &on_stop {
                            Some(on_stop) if loading => on_stop(window, cx),
                            _ => submit.run(window, cx),
                        })
                });
            effect(button)
                .transform(Transform::new().scale(scale))
                .opacity(if loading && !enabled { 0.5 } else { 1. })
        });
        div()
            .relative()
            .ml_auto()
            .flex()
            .flex_none()
            .child(Tooltip::new("send-tip").label(self.label).child(button))
            .children(working(loading, window, cx))
    }
}

/// The arrow and the square. A little blur melts one into the other, so the swap reads as one icon
/// changing rather than two crossing.
fn icons(loading: bool, color: Hsla, window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
    let reduce = motion::reduced_motion(cx);
    let transition = if reduce {
        Transition::NONE
    } else {
        SPRING_SWAP
    };
    let present = motion::presence_list("icons", &[loading], transition, transition, window, cx);
    let icons = present.into_iter().map(|icon| {
        let open = icon.presence.open;
        let first = icon.initial && open;
        let shown = if first { 1. } else { icon.presence.progress };
        let from = if first { 0. } else { 3. };
        let to = if open { 0. } else { -3. };
        let y = animated_from(
            if icon.key { "stop-y" } else { "send-y" },
            from,
            to,
            transition,
            window,
            cx,
        );
        let mark = if icon.key {
            lucide::SQUARE.size_3().filled(color)
        } else {
            lucide::ARROW_UP.size_4()
        };
        let slot = div()
            .cover()
            .flex()
            .items_center()
            .justify_center()
            .child(mark);
        effect(slot)
            .opacity(shown)
            .transform(Transform::new().translate(0., y).scale(0.8 + 0.2 * shown))
            .blur((2. * (1. - shown)).max(0.))
            .into_any_element()
    });
    icons.collect()
}

/// A thin arc that circles the button while the agent works.
fn working(loading: bool, window: &mut Window, cx: &mut App) -> Option<impl IntoElement + use<>> {
    let reduce = motion::reduced_motion(cx);
    let color = cx.theme().primary;
    let (enter, exit) = (
        Transition::tween(0.2, Ease::OUT),
        Transition::tween(0.15, Ease::OUT),
    );
    let shown = presence("working", loading, enter, exit, window, cx)?;
    window.with_id("arc", |window| {
        let from = if reduce { 1. } else { 0.9 };
        let scale = animated_from("grow", from, 1., enter, window, cx);
        let turns = if reduce {
            0.
        } else {
            motion::elapsed_exact("turn", (), Some(0.), window, cx).fract() as f32
        };
        let arc = drawing(move |bounds, window, _| {
            let circle = SvgPath::parse("M39 20a19 19 0 1 1-38 0a19 19 0 1 1 38 0");
            let at = Placement::fit(bounds, 40., 40.).rotated(360. * turns);
            circle.stroke(Stroke::new(1.5), at, alpha(color, 0.15), window);
            circle.stroke(Stroke::round(1.5).dash(30., 90., 0.), at, color, window);
        });
        let arc = effect(arc.size_full())
            .opacity(shown.progress)
            .transform(Transform::new().scale(scale));
        let place = div().absolute().left(px(-4.)).top(px(-4.)).size_10();
        Some(place.child(in_sight(!reduce, arc)))
    })
}

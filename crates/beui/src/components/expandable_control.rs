//! Controls that open up to show a little more.

mod surface;

use crate::{interaction::focus_visible, prelude::*};
use gpui::{ClickEvent, CursorStyle, FocusHandle, Role};
use std::rc::Rc;
use surface::{Moves, Surface};

const SPRING: Transition = Transition::spring(220., 17., 0.85);
/// The same as the browser plays it for opacity and filters: from rest, also when it interrupts
/// another trip.
const FADE: Transition = SPRING.from_rest();

type OnChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type OnClick = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type OnAction = Rc<dyn Fn(&mut Window, &mut App)>;

/// Whether a control is expanded, kept by the caller or by itself.
#[derive(Default)]
struct Expansion {
    value: Option<bool>,
    default: bool,
    on_change: Option<OnChange>,
}

impl Expansion {
    /// The present state, and what changes it.
    fn resolve(self, window: &mut Window, cx: &mut App) -> (bool, OnChange) {
        let own = window.use_keyed_state("expanded", cx, |_, _| self.default);
        let expanded = self.value.unwrap_or(*own.read(cx));
        let controlled = self.value.is_some();
        let on_change = self.on_change;
        let set = move |next: bool, window: &mut Window, cx: &mut App| {
            if !controlled {
                own.update(cx, |own, cx| {
                    *own = next;
                    cx.notify();
                });
            }
            if let Some(on_change) = &on_change {
                on_change(next, window, cx);
            }
        };
        (expanded, Rc::new(set))
    }
}

macro_rules! expansion {
    ($name:ident) => {
        impl $name {
            /// Makes it controlled: it is expanded exactly while this is `true`.
            pub fn expanded(mut self, expanded: bool) -> Self {
                self.expansion.value = Some(expanded);
                self
            }

            /// Whether it starts expanded.
            pub fn default_expanded(mut self, expanded: bool) -> Self {
                self.expansion.default = expanded;
                self
            }

            /// Called when it expands or collapses, or asks to when controlled.
            pub fn on_expanded_change(
                mut self,
                handler: impl Fn(bool, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.expansion.on_change = Some(Rc::new(handler));
                self
            }

            /// Fades it, and takes no presses and no focus from Tab. It stays expanded if it was.
            pub fn disabled(mut self, disabled: bool) -> Self {
                self.disabled = disabled;
                self
            }
        }

        /// Styles the surface.
        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.style
            }
        }
    };
}

fn focus_handle(id: &'static str, window: &mut Window, cx: &mut App) -> FocusHandle {
    window
        .use_keyed_state(id, cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone()
}

/// Fades and focuses what is revealed. Springs overshoot, which only the blur can show.
fn revealed(child: impl IntoElement, shown: f32, reduced: bool) -> crate::Effect {
    let blur = if reduced { 0. } else { 4. * (1. - shown) };
    effect(child).opacity(shown).blur(blur.max(0.))
}

/// A round icon button that opens up to show its label when pressed.
///
/// ```
/// # use beui::{expandable_control::ExpandableButton, prelude::*};
/// ExpandableButton::new("bell")
///     .icon(lucide::BELL)
///     .label("Notifications");
/// ```
#[derive(IntoElement)]
pub struct ExpandableButton {
    id: ElementId,
    icon: Option<AnyElement>,
    content: Option<AnyElement>,
    aria_label: Option<SharedString>,
    expansion: Expansion,
    disabled: bool,
    focus: Option<FocusHandle>,
    on_click: Option<OnClick>,
    style: StyleRefinement,
}

impl ExpandableButton {
    /// `id` is unique among its siblings: whether the button is expanded is kept under it. Add an
    /// [`icon`](Self::icon) and a [`label`](Self::label).
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            icon: None,
            content: None,
            aria_label: None,
            expansion: Expansion::default(),
            disabled: false,
            focus: None,
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    /// The icon in the round button, which shows whether it is expanded or not.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Text shown while expanded, which always names the button for screen readers.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        self.aria_label.get_or_insert_with(|| label.clone());
        self.content(text(label).nowrap())
    }

    /// Any content in place of a [`label`](Self::label), shown while expanded. Give the button an
    /// [`aria_label`](Self::aria_label) too.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Names the button for screen readers, in place of its [`label`](Self::label).
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Uses this handle instead of one of its own, to focus the button from code.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// Called for every press, before it expands or collapses.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

expansion!(ExpandableButton);

impl RenderOnce for ExpandableButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let Self {
            id,
            icon,
            content,
            aria_label,
            expansion,
            disabled,
            focus,
            on_click,
            style,
        } = self;
        window.with_id(id.clone(), |window| {
            let reduced = motion::reduced_motion(cx);
            let spring = if reduced { Transition::NONE } else { SPRING };
            let (expanded, set) = expansion.resolve(window, cx);
            let pointer = pointer("pointer", window, cx);
            let focus = focus.unwrap_or_else(|| focus_handle("focus", window, cx));
            let ringed = focus_visible("focus-visible", &focus, window, cx);
            let mut surface = Surface::new(expanded, spring, window, cx);
            let fade = if reduced { Transition::NONE } else { FADE };
            let shown = animated("shown", if expanded { 1. } else { 0. }, fade, window, cx);
            let pressed = pointer.pressed && !disabled && !reduced;
            let scale = animated("scale", if pressed { 0.97 } else { 1. }, spring, window, cx);

            let label = content.filter(|_| expanded || shown != 0.).map(|content| {
                surface.moving |= !expanded;
                let label = revealed(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .pr_3()
                        .child(content),
                    shown,
                    reduced,
                );
                if expanded {
                    return div().flex_none().child(surface.part(Moves::Not, label));
                }
                // It gives up its room at once, and leaves from where it was.
                div()
                    .absolute()
                    .left(px(40.))
                    .top_0()
                    .bottom_0()
                    .flex()
                    .items_center()
                    .child(surface.part(Moves::Along, label))
            });
            let mut button = div()
                .id(id)
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .h_11()
                .min_w_11()
                .rounded_full()
                .border_1()
                .p_1()
                .type_sm()
                .medium()
                .text_color(theme.foreground)
                .track_focus(&focus.tab_stop(!disabled))
                .role(Role::Button)
                .aria_expanded(expanded)
                .aria_disabled(disabled)
                .when_some(aria_label, |this, label| this.aria_label(label));
            button.style().refine(&style);
            // The surface draws its own outline.
            let border = button.style().border_color.take().unwrap_or(theme.border);
            if !disabled {
                button = pointer
                    .track(button)
                    .cursor(CursorStyle::PointingHand)
                    .on_click(move |event, window, cx| {
                        if let Some(on_click) = &on_click {
                            on_click(event, window, cx);
                        }
                        set(!expanded, window, cx);
                    });
            }
            let button = button
                .child(surface.outline(border, ringed.then_some(theme.ring)))
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .size_9()
                        .children(icon),
                )
                .children(label);
            show(surface, button, scale, disabled)
        })
    }
}

fn show(surface: Surface, child: impl IntoElement, scale: f32, disabled: bool) -> impl IntoElement {
    let mut child = effect(child)
        .transform(crate::Transform::new().scale(scale))
        .opacity(if disabled { 0.5 } else { 1. });
    if surface.moving {
        child = child.rounded(px(9999.)).clip();
    }
    surface.show(child)
}

/// A chip that opens up to show a button beside its label when pressed.
///
/// ```
/// # use beui::{expandable_control::ExpandableChip, prelude::*};
/// ExpandableChip::new("react")
///     .label("React")
///     .action(lucide::X.size_3p5(), "Remove React")
///     .on_action(|_, _| println!("removed"));
/// ```
#[derive(IntoElement)]
pub struct ExpandableChip {
    id: ElementId,
    label: Option<AnyElement>,
    aria_label: Option<SharedString>,
    icon: Option<AnyElement>,
    action_label: SharedString,
    on_action: Option<OnAction>,
    collapse_on_action: bool,
    expansion: Expansion,
    disabled: bool,
    style: StyleRefinement,
}

impl ExpandableChip {
    /// `id` is unique among its siblings: whether the chip is expanded is kept under it. Add a
    /// [`label`](Self::label) and an [`action`](Self::action).
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            aria_label: None,
            icon: None,
            action_label: SharedString::default(),
            on_action: None,
            collapse_on_action: true,
            expansion: Expansion::default(),
            disabled: false,
            style: StyleRefinement::default(),
        }
    }

    /// The chip's text, which always shows and names it for screen readers.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        self.aria_label = Some(label.clone());
        self.content(text(label).nowrap())
    }

    /// Any content in place of the text. Only [`label`](Self::label) names the chip for screen
    /// readers, so call that first.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.label = Some(content.into_any_element());
        self
    }

    /// Icon of the button shown while expanded, and its name for screen readers. Without it that
    /// button is empty.
    pub fn action(mut self, icon: impl IntoElement, label: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into_any_element());
        self.action_label = label.into();
        self
    }

    /// Called when the button beside the label is pressed, before the chip collapses.
    pub fn on_action(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_action = Some(Rc::new(handler));
        self
    }

    /// Whether the action collapses the chip and gives it back the focus. On by default.
    pub fn collapse_on_action(mut self, collapse: bool) -> Self {
        self.collapse_on_action = collapse;
        self
    }
}

expansion!(ExpandableChip);

impl RenderOnce for ExpandableChip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let Self {
            id,
            label,
            aria_label,
            icon,
            action_label,
            on_action,
            collapse_on_action,
            expansion,
            disabled,
            style,
        } = self;
        window.with_id(id.clone(), |window| {
            let reduced = motion::reduced_motion(cx);
            let spring = if reduced { Transition::NONE } else { SPRING };
            let (expanded, set) = expansion.resolve(window, cx);
            let focus = focus_handle("focus", window, cx);
            let action_focus = focus_handle("action-focus", window, cx);
            let ringed = focus_visible("focus-visible", &focus, window, cx)
                | focus_visible("action-focus-visible", &action_focus, window, cx);
            let surface = Surface::new(expanded, spring, window, cx);
            let fade = if reduced { Transition::NONE } else { FADE };
            let shown = animated("shown", if expanded { 1. } else { 0. }, fade, window, cx);

            let pointer = pointer("pointer", window, cx);
            let live = expanded && !disabled;
            let ink = if pointer.hovered && live {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            let ink = animated("ink", ink, Transition::CSS, window, cx);
            let pressed = pointer.pressed && live && !reduced;
            let scale = if pressed { 0.97 } else { 1. };
            let scale = animated("scale", scale, spring, window, cx);

            let toggle = set.clone();
            let trigger = div()
                .id("trigger")
                .flex()
                .flex_none()
                .items_center()
                .h_full()
                .pl_3()
                .map(|this| if expanded { this.pr_1() } else { this.pr_3() })
                .medium()
                .track_focus(&focus.clone().tab_stop(!disabled))
                .role(Role::Button)
                .aria_expanded(expanded)
                .aria_disabled(disabled)
                .when_some(aria_label, |this, label| this.aria_label(label))
                .when(!disabled, |this| {
                    this.cursor(CursorStyle::PointingHand)
                        .on_click(move |_, window, cx| toggle(!expanded, window, cx))
                })
                .children(label);
            let action = expanded.then(|| {
                let mut action = div()
                    .id("action")
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .h_10()
                    .w_8()
                    .text_color(ink)
                    .track_focus(&action_focus.tab_stop(live))
                    .role(Role::Button)
                    .aria_label(action_label)
                    .aria_disabled(disabled)
                    .children(icon);
                if live {
                    action = pointer
                        .track(action)
                        .cursor(CursorStyle::PointingHand)
                        .on_click(move |_, window, cx| {
                            if let Some(on_action) = &on_action {
                                on_action(window, cx);
                            }
                            if collapse_on_action {
                                set(false, window, cx);
                                window.focus(&focus, cx);
                            }
                        });
                }
                let action = effect(action)
                    .transform(crate::Transform::new().scale(scale))
                    .opacity(if disabled { 0.5 } else { 1. });
                surface.part(
                    Moves::Stretched,
                    revealed(div().flex_none().child(action), shown, reduced),
                )
            });
            let mut chip = div()
                .id(id)
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .h_10()
                .rounded_full()
                .border_1()
                .type_sm()
                .text_color(theme.foreground);
            chip.style().refine(&style);
            let border = chip.style().border_color.take().unwrap_or(theme.border);
            let chip = chip
                .child(surface.outline(border, ringed.then_some(theme.ring)))
                .child(effect(trigger).opacity(if disabled { 0.5 } else { 1. }))
                .children(action);
            show(surface, chip, 1., false)
        })
    }
}

#[cfg(test)]
mod tests;

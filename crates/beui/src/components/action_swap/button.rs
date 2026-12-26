use super::{
    ActionSwapIcon, ActionSwapText, SwapAnimation, SwapContent,
    glide::{Glide, Glided},
};
use crate::{interaction::focus_visible, prelude::*};
use gpui::{ClickEvent, CursorStyle, FocusHandle, Role};

/// Visual style of an [`ActionSwapButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ActionSwapButtonVariant {
    /// Filled with the primary color.
    Primary,
    /// A bordered card.
    #[default]
    Secondary,
    /// A border around nothing, tinted while it is hovered.
    Outline,
    /// Only its icon and label, in a muted color until it is hovered.
    Ghost,
}

/// Height, padding and text size of an [`ActionSwapButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ActionSwapButtonSize {
    /// 32px high.
    Sm,
    /// 40px high.
    #[default]
    Md,
    /// 48px high.
    Lg,
    /// A round button that shows only the icon.
    Icon,
}

/// One state of an [`ActionSwapButton`].
#[derive(Clone)]
pub struct ActionSwapItem {
    id: SharedString,
    label: SwapContent,
    icon: Option<SwapContent>,
    aria_label: Option<SharedString>,
}

impl ActionSwapItem {
    /// `id` is the button's value while this item is shown.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SwapContent>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            aria_label: None,
        }
    }

    /// Shown before the label, 16 pixels in size.
    pub fn icon(mut self, icon: impl Into<SwapContent>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Names the button for assistive technology while this item is shown. A string label does
    /// so by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }
}

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type OnChange = Box<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// A button that steps through its items as it is pressed, swapping label and icon while its
/// width glides to fit.
///
/// ```
/// # use beui::{action_swap::{ActionSwapButton, ActionSwapItem}, prelude::*};
/// ActionSwapButton::new("copy")
///     .item(ActionSwapItem::new("copy", "Copy link").icon(lucide::COPY))
///     .item(ActionSwapItem::new("copied", "Copied").icon(lucide::CHECK))
///     .on_change(|value, _, _| println!("now {value}"));
/// ```
#[derive(IntoElement)]
pub struct ActionSwapButton {
    id: ElementId,
    items: Vec<ActionSwapItem>,
    value: Option<SharedString>,
    default_value: Option<SharedString>,
    variant: ActionSwapButtonVariant,
    size: ActionSwapButtonSize,
    animation: SwapAnimation,
    icon_only: Option<bool>,
    cycle: bool,
    disabled: bool,
    focus: Option<FocusHandle>,
    on_change: Option<OnChange>,
    on_click: Option<OnClick>,
    style: StyleRefinement,
}

impl ActionSwapButton {
    /// `id` must be unique among its siblings. Nothing shows until it has an [`item`](Self::item).
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            value: None,
            default_value: None,
            variant: ActionSwapButtonVariant::default(),
            size: ActionSwapButtonSize::default(),
            animation: SwapAnimation::default(),
            icon_only: None,
            cycle: true,
            disabled: false,
            focus: None,
            on_change: None,
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    /// Adds a state after those it has. A press goes from one to the next.
    pub fn item(mut self, item: ActionSwapItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds states in the order in which presses go through them.
    pub fn items(mut self, items: impl IntoIterator<Item = ActionSwapItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// The id of the shown item. The caller changes it, usually from [`on_change`].
    ///
    /// [`on_change`]: Self::on_change
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// The item to start with when the button keeps its own value. The first by default.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// Its colors and border, [`ActionSwapButtonVariant::Secondary`] by default.
    pub fn variant(mut self, variant: ActionSwapButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Its height, [`ActionSwapButtonSize::Md`] by default.
    pub fn size(mut self, size: ActionSwapButtonSize) -> Self {
        self.size = size;
        self
    }

    /// How the old label and icon leave and the new ones arrive, [`SwapAnimation::Blur`] by
    /// default.
    pub fn animation(mut self, animation: SwapAnimation) -> Self {
        self.animation = animation;
        self
    }

    /// Rolls the old label and icon up and out while the new ones follow from below.
    pub fn roll(self) -> Self {
        self.animation(SwapAnimation::Roll)
    }

    /// Rolls the label one letter at a time, and the icon as a whole.
    pub fn cascade(self) -> Self {
        self.animation(SwapAnimation::Cascade)
    }

    /// Hides the label, which still names the button. On by default for
    /// [`ActionSwapButtonSize::Icon`].
    pub fn icon_only(mut self, icon_only: bool) -> Self {
        self.icon_only = Some(icon_only);
        self
    }

    /// Whether a press moves on to the next item, from the last to the first. On by default.
    pub fn cycle(mut self, cycle: bool) -> Self {
        self.cycle = cycle;
        self
    }

    /// Fades it, and takes no presses and no focus from Tab.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Uses this handle instead of one of its own, to focus the button from code.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// Called with the next item's id when a press moves on to it.
    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }

    /// Called for every press, before [`on_change`](Self::on_change).
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl Styled for ActionSwapButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The index of `value`, or of the first item if there is no such value.
fn index_of(items: &[ActionSwapItem], value: Option<&SharedString>) -> usize {
    value
        .and_then(|value| items.iter().position(|item| item.id == *value))
        .unwrap_or(0)
}

impl RenderOnce for ActionSwapButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let clear = gpui::transparent_black();
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let chosen = window.use_keyed_state("value", cx, |_, _| self.default_value.clone());
            let index = index_of(
                &self.items,
                self.value.as_ref().or(chosen.read(cx).as_ref()),
            );
            let Some(item) = self.items.get(index).cloned() else {
                return div().into_any_element();
            };
            let icon_only = self
                .icon_only
                .unwrap_or(self.size == ActionSwapButtonSize::Icon);
            let next = self
                .cycle
                .then(|| self.items[(index + 1) % self.items.len()].id.clone());

            let pointer = pointer("pointer", window, cx);
            let hovered = pointer.hovered && !self.disabled;
            let tint = if hovered {
                alpha(theme.muted, 0.6)
            } else {
                clear
            };
            let (background, color, border) = match self.variant {
                ActionSwapButtonVariant::Primary if hovered => {
                    (alpha(theme.primary, 0.9), theme.primary_foreground, false)
                }
                ActionSwapButtonVariant::Primary => {
                    (theme.primary, theme.primary_foreground, false)
                }
                ActionSwapButtonVariant::Secondary => (theme.card, theme.foreground, true),
                ActionSwapButtonVariant::Outline => (tint, theme.foreground, true),
                ActionSwapButtonVariant::Ghost if hovered => (tint, theme.foreground, false),
                ActionSwapButtonVariant::Ghost => (tint, theme.muted_foreground, false),
            };
            let background = animated("background", background, Transition::CSS, window, cx);
            let color = animated("color", color, Transition::CSS, window, cx);
            let pressed = pointer.pressed && !self.disabled && !motion::reduced_motion(cx);
            let scale = if pressed { 0.97 } else { 1. };
            let scale = animated("scale", scale, motion::SPRING_PRESS, window, cx);

            let mut button = div()
                .id(id)
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .medium()
                .rounded_full()
                .bg(background)
                .text_color(color)
                .role(Role::Button)
                .when_some(
                    item.aria_label.as_ref().or(item.label.as_text()).cloned(),
                    |this, label| this.aria_label(label),
                )
                .aria_disabled(self.disabled)
                .map(|this| match self.size {
                    ActionSwapButtonSize::Sm => this.h_8().px_3().type_xs().gap_1p5(),
                    ActionSwapButtonSize::Md => this.h_10().px_4().type_sm().gap_2(),
                    ActionSwapButtonSize::Lg => this.h_12().px_5().type_base().gap_2p5(),
                    ActionSwapButtonSize::Icon => this.size_10(),
                })
                .when(border, |this| this.border_1().border_color(theme.border));
            button.style().refine(&self.style);
            let focus = self.focus.unwrap_or_else(|| {
                let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
                focus.read(cx).clone()
            });
            let focus = focus.tab_index(0).tab_stop(!self.disabled);
            // A key press also brings up the ring of a button that the mouse has focused.
            let ring = focus_visible("focus-visible", &focus, window, cx)
                || focus.is_focused(window) && window.last_input_was_keyboard();
            button = button.track_focus(&focus);

            let surface = Glide::new("surface", &item.id, window, cx);
            button = surface.paint_behind(button, ring);
            if self.items.iter().any(|item| item.icon.is_some()) {
                let icon = item
                    .icon
                    .unwrap_or_else(|| SwapContent::new(|_, _| gpui::Empty));
                button = button.child(Glided {
                    child: div()
                        .flex()
                        .flex_none()
                        .child(
                            ActionSwapIcon::new("icon", item.id.clone(), icon)
                                .animation(self.animation)
                                .size_4(),
                        )
                        .into_any_element(),
                    glide: Glide::new("icon-place", &item.id, window, cx),
                    surface: surface.clone(),
                });
            }
            if !icon_only {
                button = button.child(Glided {
                    child: div()
                        .flex()
                        .min_w_0()
                        .max_w_full()
                        .child(
                            ActionSwapText::new("label", item.id.clone(), item.label)
                                .animation(self.animation),
                        )
                        .into_any_element(),
                    glide: Glide::new("label-place", &item.id, window, cx),
                    surface,
                });
            }
            if !self.disabled {
                let (value, on_change, on_click) = (self.value, self.on_change, self.on_click);
                button = pointer
                    .track(button)
                    .cursor(CursorStyle::PointingHand)
                    .on_click(move |event, window, cx| {
                        if let Some(on_click) = &on_click {
                            on_click(event, window, cx);
                        }
                        let Some(next) = &next else { return };
                        if value.is_none() {
                            chosen.update(cx, |chosen, cx| {
                                *chosen = Some(next.clone());
                                cx.notify();
                            });
                        }
                        if let Some(on_change) = &on_change {
                            on_change(next, window, cx);
                        }
                    });
            }
            effect(button)
                .transform(crate::Transform::new().scale(scale))
                .opacity(if self.disabled { 0.5 } else { 1. })
                .into_any_element()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_values_show_the_first_item() {
        let items = ["a", "b"].map(|id| ActionSwapItem::new(id, id));
        assert_eq!(index_of(&items, Some(&"b".into())), 1);
        assert_eq!(index_of(&items, Some(&"gone".into())), 0);
        assert_eq!(index_of(&items, None), 0);
    }
}

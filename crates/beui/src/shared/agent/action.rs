use super::{OnCopy, copy_state};
use crate::{
    Transform, interaction::focus_visible, motion::SPRING_PRESS, prelude::*, tooltip::Tooltip,
};
use gpui::{Role, Toggled};

/// A round 28px button with an icon, and a tooltip above it that says what it does.
pub(crate) struct Action {
    id: &'static str,
    label: SharedString,
    active: Option<bool>,
    /// Its background while hovered, instead of a tint of the foreground.
    hover: Option<Hsla>,
}

impl Action {
    pub(crate) fn new(id: &'static str, label: impl Into<SharedString>) -> Self {
        Self {
            id,
            label: label.into(),
            active: None,
            hover: None,
        }
    }

    /// Makes it a toggle. An active one keeps the hovered look.
    pub(crate) fn active(mut self, active: bool) -> Self {
        self.active = Some(active);
        self
    }

    pub(crate) fn render(
        self,
        icon: impl IntoElement,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let icon = icon.into_any_element();
        window.with_id(self.id, |window| {
            let focus =
                window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true));
            let focus = focus.read(cx).clone();
            let pointer = pointer("pointer", window, cx);
            let tint = self.hover.unwrap_or(alpha(theme.foreground, 0.06));
            let (background, color) = if pointer.hovered || self.active == Some(true) {
                (tint, theme.foreground)
            } else {
                (alpha(tint, 0.), theme.muted_foreground)
            };
            let background = animated("background", background, Transition::CSS, window, cx);
            let color = animated("color", color, Transition::CSS, window, cx);
            let pressed = pointer.pressed && !motion::reduced_motion(cx);
            let scale = if pressed { 0.95 } else { 1. };
            let scale = animated("scale", scale, SPRING_PRESS, window, cx);
            let ringed = focus_visible("ring", &focus, window, cx);
            let button = pointer
                .track(div().id("button"))
                .track_focus(&focus)
                .role(Role::Button)
                .aria_label(self.label.clone())
                .when_some(self.active, |this, active| {
                    this.aria_toggled(if active {
                        Toggled::True
                    } else {
                        Toggled::False
                    })
                })
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .size_7()
                .rounded_full()
                .bg(background)
                .text_color(color)
                .cursor_pointer()
                .on_click(move |_, window, cx| on_click(window, cx))
                .when(ringed, |this| {
                    this.child(box_shadow(px(14.), [ring(2., theme.ring)]))
                })
                .child(icon);
            let button = effect(button).transform(Transform::new().scale(scale));
            // The tooltip has the button's box, whatever is around it.
            div()
                .id(self.id)
                .flex_none()
                .child(Tooltip::new("tip").label(self.label).child(button))
                .into_any_element()
        })
    }
}

/// Runs `on_copy`, or else copies `text`, and says so for a moment. Without either there is no button.
/// `labels` are for before and after, and `hover` is the background while hovered, if not a tint of the foreground.
pub(crate) fn copy_button(
    text: Option<SharedString>,
    on_copy: Option<OnCopy>,
    labels: [&SharedString; 2],
    hover: Option<Hsla>,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    if text.is_none() && on_copy.is_none() {
        return None;
    }
    let state = copy_state(window, cx);
    let icon = state.icon("copy-icon", window, cx);
    let mut action = Action::new("copy", labels[usize::from(state.copied)].clone());
    action.hover = hover;
    let copy = move |window: &mut Window, cx: &mut App| {
        state.copy(text.as_ref(), on_copy.as_ref(), window, cx);
    };
    Some(action.render(icon, copy, window, cx))
}

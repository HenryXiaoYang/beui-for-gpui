//! Switch.

use crate::{
    interaction::{DragPhase, draggable, focus_visible},
    prelude::*,
};
use gpui::{CursorStyle, FocusHandle, Role, Toggled};
use std::rc::Rc;

type OnChange = Box<dyn Fn(bool, &mut Window, &mut App)>;

/// Heavy and deliberate: the high mass keeps the travel weighty without wobble.
const THUMB: Transition = Transition::spring(800., 80., 4.);
/// The same for the travel itself, which starts from a standstill also when it is interrupted, as
/// layout animations do.
const TRAVEL: Transition = THUMB.from_rest();
const SHAKE: [f32; 5] = [0., -2., 2., -1., 0.];

/// A switch with a weighty thumb. Clicking its label toggles it too.
///
/// It keeps its own state, starting from [`default_checked`](Self::default_checked). Pass
/// [`checked`](Self::checked) to keep the state yourself.
///
/// ```
/// # use beui::{switch::Switch, prelude::*};
/// Switch::new("notifications")
///     .label("Enable notifications")
///     .default_checked(true)
///     .on_change(|on, _, _| println!("notifications: {on}"));
/// ```
#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    checked: Option<bool>,
    default_checked: bool,
    disabled: bool,
    sound: bool,
    label: Option<SharedString>,
    aria_label: Option<SharedString>,
    focus: Option<FocusHandle>,
    on_change: Option<OnChange>,
    style: StyleRefinement,
}

impl Switch {
    /// A switch that is off and has no label. `id` is unique among its siblings, as its state is
    /// kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            checked: None,
            default_checked: false,
            disabled: false,
            sound: false,
            label: None,
            aria_label: None,
            focus: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Whether it is on, for controlled use: it then only changes when you pass another value.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Whether it starts on when it keeps its own state.
    pub fn default_checked(mut self, checked: bool) -> Self {
        self.default_checked = checked;
        self
    }

    /// Called with the new state when it is toggled, controlled or not.
    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }

    /// Dims the switch and stops it from toggling. Its thumb shakes when pressed.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Plays a rising blip on, and a falling one off.
    pub fn sound(mut self, sound: bool) -> Self {
        self.sound = sound;
        self
    }

    /// Text beside the switch, which also names it for assistive technology.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Names a switch that has no visible label.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Uses your focus handle, to focus the switch from code.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }
}

impl Styled for Switch {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Whether the pointer is down on the switch, which ends as it leaves, and how often it has been.
#[derive(Clone, Copy, Default, PartialEq)]
struct Press {
    down: bool,
    count: usize,
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let own = window.use_keyed_state("checked", cx, |_, _| self.default_checked);
            let checked = self.checked.unwrap_or(*own.read(cx));

            let focus = self.focus.unwrap_or_else(|| {
                let own = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
                own.read(cx).clone()
            });
            let focus_visible =
                focus_visible("focus-visible", &focus, window, cx) && !self.disabled;

            let press = window.use_keyed_state("press", cx, |_, _| Press::default());
            let Press { down, count } = *press.read(cx);
            let squish = down && !self.disabled && !reduce;
            let (settle, travel) = if reduce {
                (Transition::NONE, Transition::NONE)
            } else {
                (THUMB, TRAVEL)
            };
            let scale = if squish { 0.9 } else { 1. };
            let scale = animated("scale", scale, settle, window, cx);
            let left = if checked { 24. } else { 4. };
            let left = animated("left", left, travel, window, cx);
            let shake = if self.disabled && count > 0 && !reduce {
                let since = motion::elapsed("shake", count, Some(0.8), window, cx);
                motion::keyframes(&SHAKE, &[], Ease::CSS_OUT, (since - 0.2) / 0.6)
            } else {
                0.
            };
            let background = if checked {
                theme.primary
            } else {
                alpha(theme.muted_foreground, 0.6)
            };
            let fade = Transition::css(0.2, Ease::TAILWIND);
            let background = animated("background", background, fade, window, cx);

            let black = gpui::black();
            let thumb = div()
                .absolute()
                .left(px(left))
                .top_1()
                .size_5()
                .rounded_full()
                .bg(theme.background)
                .child(box_shadow(
                    px(10.),
                    [
                        shadow(0., 4., 6., -1., alpha(black, 0.1)),
                        shadow(0., 2., 4., -2., alpha(black, 0.1)),
                    ],
                ));
            let thumb = effect(thumb).transform(
                crate::Transform::new()
                    .translate(shake, 0.)
                    .then(crate::Transform::new().scale(scale)),
            );
            let bounds = bounds_tracker("bounds", window, cx);
            let track = div()
                .id("track")
                .relative()
                .flex_none()
                .w_12()
                .h_7()
                .rounded_full()
                .bg(background)
                .when(focus_visible, |this| {
                    let rings = [ring(2., theme.background), ring(4., theme.ring)];
                    this.child(box_shadow(px(14.), rings))
                })
                .child(bounds.probe())
                .child(thumb)
                // Also while disabled, so that Tab goes on from here if it had focus.
                .track_focus(&focus.clone().tab_index(0).tab_stop(!self.disabled))
                .role(Role::Switch)
                .aria_toggled(Toggled::from(checked))
                .aria_disabled(self.disabled)
                .when_some(self.aria_label.or(self.label.clone()), |this, name| {
                    this.aria_label(name)
                });
            let mut track = draggable("drag", track, window, cx, move |event, _, cx| {
                let inside = bounds
                    .get(cx)
                    .is_some_and(|bounds| bounds.contains(&event.position));
                press.update(cx, |press, cx| {
                    let before = *press;
                    press.down = match event.phase {
                        DragPhase::Start => true,
                        DragPhase::Move => press.down && inside,
                        DragPhase::End => false,
                    };
                    press.count += usize::from(press.down && !before.down);
                    if *press != before {
                        cx.notify();
                    }
                });
            });

            let toggle = Rc::new(move |window: &mut Window, cx: &mut App| {
                // A press can come before the last one has been drawn.
                let next = !self.checked.unwrap_or(*own.read(cx));
                if self.sound {
                    if next {
                        crate::sounds::TOGGLE_ON.play(cx);
                    } else {
                        crate::sounds::TOGGLE_OFF.play(cx);
                    }
                }
                if self.checked.is_none() {
                    own.write(cx, next);
                }
                if let Some(on_change) = &self.on_change {
                    on_change(next, window, cx);
                }
            });
            if self.disabled {
                track = track.cursor(CursorStyle::OperationNotAllowed);
            } else {
                let toggle = toggle.clone();
                track = track
                    .cursor(CursorStyle::PointingHand)
                    .on_click(move |_, window, cx| toggle(window, cx));
            }
            let label = self.label.map(|label| {
                div()
                    .id("label")
                    .cursor(CursorStyle::PointingHand)
                    .type_sm()
                    .text_color(theme.foreground)
                    .child(text(label))
                    .when(!self.disabled, |this| {
                        this.on_click(move |_, window, cx| {
                            window.focus(&focus, cx);
                            toggle(window, cx);
                        })
                    })
            });
            let mut root = div()
                .id(id)
                .flex()
                .items_center()
                .gap_3()
                .child(effect(track).opacity(if self.disabled { 0.6 } else { 1. }))
                .children(label);
            root.style().refine(&self.style);
            root
        })
    }
}

#[cfg(test)]
mod tests;

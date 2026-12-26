use super::{corner_radii, focus_handle, focus_ring};
use crate::{
    motion::SPRING_PRESS,
    palette::SKY_400,
    prelude::*,
    vector::{Placement, SvgPath, drawing},
};
use gpui::{CursorStyle, Entity, FocusHandle, HoverListenerMode, MouseButton, Role};
use std::{rc::Rc, time::Duration};

/// How a [`HoldActionButton`] fills up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HoldFill {
    /// Rises from the bottom.
    #[default]
    Vertical,
    /// Sweeps in from the left.
    Horizontal,
}

type OnComplete = Rc<dyn Fn(&mut Window, &mut App)>;

/// A button that acts once it has been held down for a while, for things that are hard to undo.
/// Letting go, leaving it or losing focus gives up. Space and Enter hold it too.
///
/// ```
/// # use beui::{expanding_arrow_button::HoldActionButton, prelude::*};
/// HoldActionButton::new("delete")
///     .label("Hold to delete")
///     .on_hold_complete(|_, _| println!("deleted"));
/// ```
#[derive(IntoElement)]
pub struct HoldActionButton {
    id: ElementId,
    aria_label: Option<SharedString>,
    fill: HoldFill,
    fill_color: Hsla,
    holding_label: SharedString,
    complete_label: SharedString,
    duration: Duration,
    disabled: bool,
    focus: Option<FocusHandle>,
    children: Vec<AnyElement>,
    on_complete: Option<OnComplete>,
    style: StyleRefinement,
}

impl HoldActionButton {
    /// `id` is unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            aria_label: None,
            fill: HoldFill::default(),
            fill_color: SKY_400.into(),
            holding_label: "Keep holding".into(),
            complete_label: "Done".into(),
            duration: Duration::from_millis(1600),
            disabled: false,
            focus: None,
            children: Vec::new(),
            on_complete: None,
            style: StyleRefinement::default(),
        }
    }

    /// Adds a text child, and names the button for assistive technology.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        self.aria_label.get_or_insert_with(|| label.clone());
        self.child(text(label).tracking(TRACKING).nowrap())
    }

    /// Names a button that has no [`label`](Self::label).
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Which way it fills up. [`HoldFill::Vertical`] by default.
    pub fn fill(mut self, fill: HoldFill) -> Self {
        self.fill = fill;
        self
    }

    /// The color that fills the button while it is held, sky blue by default.
    pub fn fill_color(mut self, color: impl Into<Hsla>) -> Self {
        self.fill_color = color.into();
        self
    }

    /// Text shown while the button is held, "Keep holding" by default.
    pub fn holding_label(mut self, label: impl Into<SharedString>) -> Self {
        self.holding_label = label.into();
        self
    }

    /// Text shown from completion until release, "Done" by default.
    pub fn complete_label(mut self, label: impl Into<SharedString>) -> Self {
        self.complete_label = label.into();
        self
    }

    /// How long it has to be held. 1.6 seconds by default.
    pub fn hold_duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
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

    /// Called once when it has been held for long enough.
    pub fn on_hold_complete(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_complete = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for HoldActionButton {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for HoldActionButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

const TRACKING: f32 = -0.01;
/// Seconds for the liquid's surface to pass by once.
const WAVE: f32 = 1.1;

#[derive(Default)]
struct Hold {
    holding: bool,
    completed: bool,
    /// The Enter key is down, which `motion` treats as a press.
    enter: bool,
    wave: Wave,
}

impl Hold {
    fn start(&mut self) {
        if !self.holding {
            self.holding = true;
            self.completed = false;
        }
    }

    fn cancel(&mut self) {
        self.holding = false;
        self.completed = false;
        self.enter = false;
    }
}

/// How far the liquid's surface has moved along, as a fraction of its own length.
#[derive(Default)]
struct Wave {
    running: bool,
    from: f32,
    since: f64,
}

impl Wave {
    /// Runs round and round while `running`, and back to its place afterwards. Also whether it is
    /// moving.
    fn at(&mut self, running: bool, now: f64) -> (f32, bool) {
        if running != self.running {
            self.from = self.offset(now).0;
            self.since = now;
            self.running = running;
        }
        self.offset(now)
    }

    fn offset(&self, now: f64) -> (f32, bool) {
        let turns = (now - self.since) as f32 / WAVE;
        if self.running {
            (self.from + (-0.5 - self.from) * turns.fract(), true)
        } else {
            let moving = self.from != 0. && turns < 1.;
            (self.from * (1. - turns.clamp(0., 1.)), moving)
        }
    }
}

/// The liquid and its surface, with the fill moved by `shift` of the button's size and the surface
/// by `wave` of its own.
fn liquid(fill: HoldFill, [w, h]: [f32; 2], shift: f32, wave: Option<f32>) -> SvgPath {
    // Drawn as if it rose, with the axes swapped for one that sweeps.
    let ((along, across), at) = match fill {
        HoldFill::Vertical => ((w, h), (|a, b| [a, b]) as fn(f32, f32) -> [f32; 2]),
        HoldFill::Horizontal => ((h, w), (|a, b| [b, a]) as fn(f32, f32) -> [f32; 2]),
    };
    // The far edge of the liquid, its surface, and which way is up.
    let (bottom, surface, up) = match fill {
        HoldFill::Vertical => (shift * across + across, shift * across, 1.),
        HoldFill::Horizontal => (shift * across, shift * across + across, -1.),
    };
    let mut path = SvgPath::builder();
    let line = |path: crate::vector::SvgPathBuilder, a, b| {
        let [x, y] = at(a, b);
        path.line_to(x, y)
    };
    let [x, y] = at(0., bottom);
    path = path.move_to(x, y);
    match wave {
        None => {
            path = line(path, 0., surface);
            path = line(path, along, surface);
        }
        Some(wave) => {
            // Four half waves of a 240 by 24 box that is twice as long as the button.
            let unit = along * 2. / 240.;
            let start = wave * along * 2.;
            let level = surface - 8. * up;
            let point = |a: f32, b: f32| at(start + a * unit, level + b);
            let [x, y] = point(0., 0.);
            path = path.line_to(x, y);
            for (nth, crest) in [-10., 10., -10., 10.].into_iter().enumerate() {
                let a = nth as f32 * 60.;
                path = path.cubic_to(
                    point(a + 20., crest),
                    point(a + 40., crest),
                    point(a + 60., 0.),
                );
            }
            path = line(path, start + along * 2., bottom);
        }
    }
    line(path, along, bottom).close().build()
}

impl RenderOnce for HoldActionButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let Self {
            id,
            aria_label,
            fill,
            fill_color,
            holding_label,
            complete_label,
            duration,
            disabled,
            focus,
            children,
            on_complete,
            style,
        } = self;
        window.with_id(id.clone(), |window| {
            let reduced = motion::reduced_motion(cx);
            let pointer = pointer("pointer", window, cx);
            let focus = focus_handle(focus, window, cx);
            let ringed =
                crate::interaction::focus_visible("focus-visible", &focus, window, cx) && !disabled;
            let state = window.use_keyed_state("hold", cx, |_, _| Hold::default());
            // The release would never be heard of here.
            let away = disabled || !focus.is_focused(window) || !window.is_window_active();
            let now = motion::now(cx);
            let (holding, completed, enter, (wave, waving)) = state.update(cx, |hold, _| {
                if away {
                    hold.cancel();
                }
                let wave = hold.wave.at(hold.holding, now);
                (hold.holding, hold.completed, hold.enter, wave)
            });

            let on = |yes: bool| if yes { 1. } else { 0. };
            let idle = match fill {
                _ if reduced => 1.,
                HoldFill::Vertical => 1.15,
                HoldFill::Horizontal => -1.,
            };
            let (target, transition) = if holding {
                let hold = Transition::tween(duration.as_secs_f32(), Ease::LINEAR);
                (0., hold)
            } else {
                let seconds = if reduced { 0.15 } else { 0.24 };
                (idle, Transition::tween(seconds, Ease::OUT))
            };
            let left = animated("fill", target, transition, window, cx);
            if holding && !completed && left == 0. {
                let state = state.clone();
                window.defer(cx, move |window, cx| {
                    let done = state.update(cx, |hold, cx| {
                        let done = hold.holding && !hold.completed;
                        hold.completed |= done;
                        cx.notify();
                        done
                    });
                    if let Some(on_complete) = on_complete.filter(|_| done) {
                        on_complete(window, cx);
                    }
                });
            }
            if waving && !reduced {
                window.request_animation_frame();
            }
            // With reduced motion the liquid fades in where it is.
            let (shift, wave, color) = if reduced {
                (0., None, alpha(fill_color, 1. - left))
            } else {
                (left, Some(wave), fill_color)
            };
            let liquid = drawing(move |bounds, window, _| {
                let size = [bounds.size.width.into(), bounds.size.height.into()];
                let path = liquid(fill, size, shift, wave);
                path.fill(Placement::at(bounds.origin, 1.), color, window);
            });

            let fade = Transition::tween(if reduced { 0. } else { 0.12 }, Ease::OUT);
            // beUI gives the hidden labels no starting state, so they show for a moment as it
            // mounts.
            let mut label = |name: &'static str, shown: bool, content: AnyElement| {
                let opacity = animated_from(name, 1., on(shown), fade, window, cx);
                effect(
                    div()
                        .col_start(1)
                        .row_start(1)
                        .flex()
                        .justify_center()
                        .child(content),
                )
                .opacity(opacity)
            };
            let caption = |caption: SharedString| {
                text(caption).tracking(TRACKING).nowrap().into_any_element()
            };
            let labels = [
                label(
                    "idle",
                    !holding,
                    div().children(children).into_any_element(),
                ),
                label("holding", holding && !completed, caption(holding_label)),
                label("completed", completed, caption(complete_label)),
            ];

            let pressed = (pointer.pressed || enter) && !disabled && !reduced;
            let scale = if pressed { 0.98 } else { 1. };
            let scale = animated("scale", scale, SPRING_PRESS, window, cx);
            let mut button = div()
                .id(id)
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .h_16()
                .min_w_72()
                .rounded_full()
                .bg(theme.primary)
                .px_8()
                .text_color(theme.primary_foreground)
                .track_focus(&focus.tab_stop(!disabled))
                .role(Role::Button)
                .aria_disabled(disabled)
                .when_some(aria_label, |this, label| this.aria_label(label));
            button.style().refine(&style);
            button = pointer.track(button);
            if !disabled {
                button = listen(button, &state).cursor(CursorStyle::PointingHand);
            }
            let radii = corner_radii(&style, px(9999.), window);
            let rings = ringed.then(|| focus_ring(cx)).into_iter().flatten();
            effect(
                button
                    .child(box_shadow(radii, rings))
                    .child(
                        div()
                            .cover()
                            .child(effect(liquid.size_full()).rounded(radii).clip()),
                    )
                    .child(
                        div()
                            .relative()
                            .grid()
                            .grid_cols(1)
                            .type_base()
                            .medium()
                            .children(labels),
                    )
                    // Leaving is heard on a child, because the button listens for hover already. In
                    // the usual mode a key press would count as leaving.
                    .child(
                        div()
                            .id("edge")
                            .cover()
                            .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
                            .on_hover(move |inside, _, cx| {
                                if !inside {
                                    change(&state, cx, Hold::cancel);
                                }
                            }),
                    ),
            )
            .transform(crate::Transform::new().scale(scale))
            .opacity(if disabled { 0.5 } else { 1. })
        })
    }
}

fn change(state: &Entity<Hold>, cx: &mut App, change: impl FnOnce(&mut Hold)) {
    state.update(cx, |hold, cx| {
        change(hold);
        cx.notify();
    });
}

fn listen(button: gpui::Stateful<gpui::Div>, state: &Entity<Hold>) -> gpui::Stateful<gpui::Div> {
    let [down, up, up_out, key_down, key_up] = std::array::from_fn(|_| state.clone());
    let is_hold = |key: &str| matches!(key, "space" | "enter");
    button
        .on_mouse_down(MouseButton::Left, move |_, _, cx| {
            change(&down, cx, Hold::start);
        })
        .on_mouse_up(MouseButton::Left, move |_, _, cx| {
            change(&up, cx, Hold::cancel);
        })
        .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
            change(&up_out, cx, Hold::cancel);
        })
        .on_key_down(move |event, _, cx| {
            let key = event.keystroke.key.as_str();
            if !is_hold(key) {
                return;
            }
            cx.stop_propagation();
            if !event.is_held {
                change(&key_down, cx, |hold| {
                    hold.start();
                    hold.enter |= key == "enter";
                });
            }
        })
        .on_key_up(move |event, _, cx| {
            if is_hold(event.keystroke.key.as_str()) {
                change(&key_up, cx, Hold::cancel);
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_surface_runs_round_and_then_home() {
        let mut wave = Wave::default();
        assert_eq!(wave.at(false, 5.), (0., false));
        wave.at(true, 5.);
        let half = f64::from(WAVE) / 2.;
        assert!((wave.at(true, 5. + half).0 + 0.25).abs() < 1e-3);
        // One round later it is back in the same place.
        assert!((wave.at(true, 5. + half * 3.).0 + 0.25).abs() < 1e-3);
        let turned = wave.at(false, 5. + half * 3.);
        assert!((turned.0 + 0.25).abs() < 1e-3 && turned.1);
        assert_eq!(wave.at(false, 99.), (0., false));
    }

    #[test]
    fn holding_again_starts_over() {
        let mut hold = Hold::default();
        hold.start();
        hold.completed = true;
        hold.start();
        assert!(hold.completed, "a second press changes nothing");
        hold.cancel();
        hold.start();
        assert!(hold.holding && !hold.completed);
    }
}

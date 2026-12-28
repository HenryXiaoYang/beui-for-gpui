//! What beUI's small pill buttons have in common.

mod handle;
pub use handle::{Action, ButtonHandle};

use crate::{
    Effect, Transform,
    interaction::{PointerTracker, focus_visible},
    motion::SPRING_PRESS,
    prelude::*,
    vector::Stroke,
};
use gpui::{CursorStyle, Div, FocusHandle, Role, Stateful};

/// The check they all draw, in a 24 unit box.
pub const CHECK: Icon = Icon::new(&["M4.5 12.5l5 5L19.5 7"]);
/// `motion` leaves a dot where a stroke with round ends will begin.
const DOT: f32 = 0.001;

/// How icons fade in, and how they leave, in the buttons that do something.
pub const FADE: Transition = Transition::tween(0.16, Ease::OUT);
pub const EXIT: Transition = Transition::tween(0.14, Ease::OUT);

/// A check of which `drawn` of 0 to 1 is there.
pub fn check(drawn: f32) -> crate::icon::IconElement {
    CHECK.size_4().stroke_width(2.5).trim(0., drawn.max(DOT))
}

/// A stroke with round ends of which `drawn` of 0 to 1 is there.
pub fn partly(width: f32, drawn: f32) -> Stroke {
    Stroke::round(width).trim(0., drawn.max(DOT))
}

/// `with_name` with `name` in it, or `without` when there is none.
pub fn named(
    name: Option<SharedString>,
    with_name: &SharedString,
    without: &SharedString,
) -> SharedString {
    match name {
        Some(name) => with_name.replace("{name}", &name).into(),
        None => without.clone(),
    }
}

/// What the caller can set on any of them.
pub struct Pill {
    pub id: ElementId,
    pub sound: bool,
    pub disabled: bool,
    busy: bool,
    pub focus: Option<FocusHandle>,
    pub style: StyleRefinement,
}

/// The builder methods for a component whose `pill` is a [`Pill`] and whose `labels` are `$labels`.
macro_rules! pill_button {
    ($name:ident, $labels:ident, $sound:literal) => {
        impl $name {
            #[doc = $sound]
            pub fn sound(mut self, sound: bool) -> Self {
                self.pill.sound = sound;
                self
            }

            /// Its words, for translation.
            pub fn labels(mut self, labels: $labels) -> Self {
                self.labels = labels;
                self
            }

            /// Dims it and takes it out of the Tab order. It can't be pressed.
            pub fn disabled(mut self, disabled: bool) -> Self {
                self.pill.disabled = disabled;
                self
            }

            /// Lets the app focus it, with a handle of the app's own.
            pub fn track_focus(mut self, focus: &gpui::FocusHandle) -> Self {
                self.pill.focus = Some(focus.clone());
                self
            }
        }

        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.pill.style
            }
        }
    };
}
pub(crate) use pill_button;

/// The colors of a pill, which fade into each other.
#[derive(Clone, Copy)]
pub struct Look {
    pub border: Hsla,
    pub background: Hsla,
    pub color: Hsla,
}

impl Look {
    /// Outlined and muted, until the pointer is on it.
    pub fn quiet(hovered: bool, cx: &App) -> Self {
        let theme = cx.theme();
        Self {
            border: theme.border,
            background: if hovered {
                alpha(theme.muted, 0.6)
            } else {
                gpui::transparent_black()
            },
            color: if hovered {
                theme.foreground
            } else {
                theme.muted_foreground
            },
        }
    }

    /// On, or done.
    pub fn tinted(cx: &App) -> Self {
        let primary = cx.theme().primary;
        Self {
            border: alpha(primary, 0.3),
            background: alpha(primary, 0.1),
            color: primary,
        }
    }

    /// Asking to be pressed.
    pub fn solid(hovered: bool, cx: &App) -> Self {
        let theme = cx.theme();
        Self {
            border: theme.primary,
            background: if hovered {
                alpha(theme.primary, 0.9)
            } else {
                theme.primary
            },
            color: theme.primary_foreground,
        }
    }
}

/// A pill in this frame.
pub struct Shape {
    pub height: f32,
    pub look: Look,
    /// Its scale while pressed.
    pub press: f32,
    /// Whether the focus ring keeps a gap to the pill.
    pub gap: bool,
}

impl Pill {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            sound: false,
            disabled: false,
            busy: false,
            focus: None,
            style: StyleRefinement::default(),
        }
    }

    /// Has assistive technology say that it is at work.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    pub fn hovered(&self, pointer: &PointerTracker) -> bool {
        pointer.hovered && !self.disabled
    }

    /// The button, with what `fill` puts in it.
    pub fn show(
        self,
        pointer: PointerTracker,
        shape: Shape,
        on_press: Action,
        window: &mut Window,
        cx: &mut App,
        fill: impl FnOnce(Stateful<Div>) -> Stateful<Div>,
    ) -> Effect {
        let theme = *cx.theme();
        let focus = self.focus.unwrap_or_else(|| {
            let own = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
            own.read(cx).clone()
        });
        let fade = Transition::css(0.2, Ease::TAILWIND);
        let Look {
            border,
            background,
            color,
        } = shape.look;
        let border = animated("border", border, fade, window, cx);
        let background = animated("background", background, fade, window, cx);
        let color = animated("color", color, fade, window, cx);
        let pressed = pointer.pressed && !self.disabled && !motion::reduced_motion(cx);
        let scale = if pressed { shape.press } else { 1. };
        let scale = animated("scale", scale, SPRING_PRESS, window, cx);
        let ringed = focus_visible("ringed", &focus, window, cx);

        let button = div()
            .id(self.id)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .h(px(shape.height))
            .rounded_full()
            .border_1()
            .border_color(border)
            .bg(background)
            .type_sm()
            .medium()
            .text_color(color)
            .role(Role::Button)
            .aria(move |node| {
                if self.disabled {
                    node.set_disabled();
                }
                if self.busy {
                    node.set_busy();
                }
            })
            .when(ringed, |this| {
                let rings = if shape.gap {
                    vec![ring(2., theme.background), ring(4., theme.ring)]
                } else {
                    vec![ring(2., alpha(theme.ring, 0.5))]
                };
                this.child(box_shadow(px(shape.height / 2.), rings).border(1.))
            });
        let mut button = pointer.track(fill(button));
        if !self.disabled {
            button = button
                .track_focus(&focus.tab_stop(true))
                .cursor(CursorStyle::PointingHand)
                .on_click(move |_, window, cx| on_press(window, cx));
        }
        button.style().refine(&self.style);
        effect(button)
            .transform(Transform::new().scale(scale))
            .opacity(if self.disabled { 0.5 } else { 1. })
    }
}

/// The word beside the icon.
// Back to Top has no word, and its feature doesn't bring the morph.
#[cfg(feature = "text-morph")]
pub fn word(word: SharedString) -> Div {
    let word = crate::text_morph::TextMorph::new("word", word).centered(true);
    div().flex_none().px_1p5().child(word)
}

/// Has assistive technology say what has just happened. Nothing of it is seen.
pub fn announcement(message: SharedString) -> Div {
    crate::aria::announcement("announcement", message)
}

/// An icon that takes turns with others in the same place.
pub struct Face<K> {
    pub key: K,
    /// `false` while it leaves.
    pub open: bool,
    /// It was there from the start, so it doesn't arrive.
    initial: bool,
    exit: Transition,
}

/// The icon for `key` and those that still leave, the way `exit` does.
pub fn faces<K: Clone + PartialEq + 'static>(
    key: K,
    exit: Transition,
    window: &mut Window,
    cx: &mut App,
) -> Vec<Face<K>> {
    motion::presence_list("faces", &[key], Transition::NONE, exit, window, cx)
        .into_iter()
        .map(|item| Face {
            key: item.key,
            open: item.presence.open,
            initial: item.initial,
            exit,
        })
        .collect()
}

impl<K> Face<K> {
    /// Where a value begins: at `from`, or at `home` if it was there from the start.
    pub fn start<T>(&self, from: T, home: T) -> T {
        if self.initial { home } else { from }
    }

    /// A value that starts at `from`, goes `home` and leaves for `to`.
    pub fn travel(
        &self,
        id: &'static str,
        [from, home, to]: [f32; 3],
        enter: Transition,
        window: &mut Window,
        cx: &mut App,
    ) -> f32 {
        let start = self.start(from, home);
        let (target, transition) = if self.open {
            (home, enter)
        } else {
            (to, self.exit)
        };
        animated_from(id, start, target, transition, window, cx)
    }
}

/// The check that takes over once a job is done, drawn as `draw` says.
pub fn done<K>(
    face: &Face<K>,
    draw: Transition,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<K> {
    let (scale, draw) = if motion::reduced_motion(cx) {
        ([1.; 3], Transition::NONE)
    } else {
        ([0.5, 1., 0.6], draw)
    };
    let opacity = face.travel("opacity", [0., 1., 0.], FADE, window, cx);
    let scale = face.travel("scale", scale, SPRING_PRESS, window, cx);
    let drawn = animated_from("draw", 0., 1., draw, window, cx);
    effect(check(drawn))
        .transform(Transform::new().scale(scale))
        .opacity(opacity)
}

#[cfg(all(test, feature = "all"))]
mod tests {
    use crate::testing::{Test, frames, keys, lines, log, set, stage};
    use crate::{
        bookmark_button::BookmarkButton, checkbox::Checkbox, context_meter::ContextMeter,
        delete_button::DeleteButton, download_button::DownloadButton, follow_button::FollowButton,
        lock_toggle::LockToggle, mute_toggle::MuteToggle, overlay::Side, pin_button::PinButton,
        prelude::*, refresh_button::RefreshButton, resend_button::ResendButton,
        send_button::SendButton, switch::Switch, task_check::TaskCheck, voice_note::VoiceNote,
    };
    use gpui::{MouseButton, MouseDownEvent, MouseUpEvent, PlatformInput, Task, TestAppContext};

    /// A name and what draws it.
    type Toggle = (&'static str, fn() -> AnyElement);

    fn said(on: bool, _: &mut Window, cx: &mut App) {
        log(cx, on);
    }

    /// Two that the app needs a slow frame to get at once.
    #[gpui::test]
    fn toggles_count_presses_before_they_are_drawn(cx: &mut TestAppContext) {
        let toggles: [Toggle; 8] = [
            ("switch", || any(Switch::new("it").on_change(said))),
            ("checkbox", || any(Checkbox::new("it").on_change(said))),
            ("task", || any(TaskCheck::new("it").on_change(said))),
            ("bookmark", || {
                any(BookmarkButton::new("it").on_saved_change(said))
            }),
            ("follow", || {
                any(FollowButton::new("it").on_following_change(said))
            }),
            ("lock", || {
                let lock = LockToggle::new("it").default_locked(false);
                any(lock.on_locked_change(said))
            }),
            ("mute", || any(MuteToggle::new("it").on_muted_change(said))),
            ("pin", || any(PinButton::new("it").on_pinned_change(said))),
        ];
        for (name, draw) in toggles {
            let cx = stage(move |_| draw(), cx);
            let (position, button) = (point(px(10.), px(10.)), MouseButton::Left);
            let down = MouseDownEvent {
                button,
                position,
                click_count: 1,
                ..Default::default()
            };
            let up = MouseUpEvent {
                button,
                position,
                click_count: 1,
                ..Default::default()
            };
            cx.update(|window, cx| {
                for _ in 0..2 {
                    window.dispatch_event(PlatformInput::MouseDown(down.clone()), cx);
                    window.dispatch_event(PlatformInput::MouseUp(up.clone()), cx);
                }
            });
            frames(cx, 1);
            assert_eq!(lines(cx), "true false", "{name}");
        }
    }

    #[gpui::test]
    fn work_nobody_sees_asks_for_no_frames(cx: &mut TestAppContext) {
        let buttons: [Toggle; 7] = [
            ("send", || any(SendButton::new("it").on_send(endless))),
            ("refresh", || {
                any(RefreshButton::new("it").on_refresh(endless))
            }),
            ("delete", || any(DeleteButton::new("it").on_delete(endless))),
            ("download", || {
                let download = DownloadButton::new("it");
                any(download.on_download(|_, window, cx| endless(window, cx)))
            }),
            ("resend", || {
                let resend = ResendButton::new("it").start_on_mount(false);
                any(resend.on_resend(endless))
            }),
            ("voice", || any(VoiceNote::new("it"))),
            ("context", || {
                // Pressed, it opens.
                let meter = ContextMeter::new("it", 100).side(Side::Bottom);
                any(meter.on_compact(|_, _| {}).compacting(true))
            }),
        ];
        for (name, draw) in buttons {
            let page = move |cx: &App| {
                let away = cx.global::<Test>().state as f32;
                let scrolled = div().absolute().top(px(-away)).child(draw());
                let list = div().relative().size(px(200.)).overflow_hidden();
                any(list.child(scrolled))
            };
            let cx = stage(page, cx);
            keys(cx, "tab enter");
            if name == "delete" {
                // It asks first, and has the focus on "Cancel".
                keys(cx, "tab enter");
            }
            frames(cx, 100);
            assert_eq!(frames(cx, 10), 10, "{name} in sight");
            set(cx, 400);
            // The pointer has left it, which fades.
            frames(cx, 20);
            assert_eq!(frames(cx, 10), 0, "{name} out of sight");
        }
    }

    fn endless(_: &mut Window, cx: &mut App) -> Task<Result<(), ()>> {
        cx.background_executor().spawn(std::future::pending())
    }

    fn any(element: impl IntoElement) -> AnyElement {
        element.into_any_element()
    }
}

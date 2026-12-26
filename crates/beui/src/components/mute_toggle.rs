//! Mute toggle.

use crate::{
    Transform,
    interaction::focus_visible,
    motion::{SPRING_PRESS, keyframes},
    prelude::*,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{Bounds, CursorStyle, FocusHandle, Role, Toggled};

type OnMutedChange = Box<dyn Fn(bool, &mut Window, &mut App)>;

/// A speaker that recoils when it is muted, folds its waves back in and is cut by a slash. Unmuting
/// lifts the slash and pumps the waves back out, followed by a ripple.
///
/// It keeps its own state unless [`muted`](Self::muted) is given.
///
/// ```
/// # use beui::{mute_toggle::MuteToggle, prelude::*};
/// MuteToggle::new("mute").on_muted_change(|muted, _, _| println!("muted: {muted}"));
/// ```
#[derive(IntoElement)]
pub struct MuteToggle {
    id: ElementId,
    muted: Option<bool>,
    default_muted: bool,
    on_muted_change: Option<OnMutedChange>,
    aria_label: SharedString,
    sound: bool,
    disabled: bool,
    focus: Option<FocusHandle>,
    style: StyleRefinement,
}

impl MuteToggle {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            muted: None,
            default_muted: false,
            on_muted_change: None,
            aria_label: "Mute".into(),
            sound: false,
            disabled: false,
            focus: None,
            style: StyleRefinement::default(),
        }
    }

    /// Whether sound is muted, when the caller keeps that.
    pub fn muted(mut self, muted: bool) -> Self {
        self.muted = Some(muted);
        self
    }

    /// Whether it starts muted, when it keeps its own state.
    pub fn default_muted(mut self, muted: bool) -> Self {
        self.default_muted = muted;
        self
    }

    /// Called with the new state on each press.
    pub fn on_muted_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_muted_change = Some(Box::new(handler));
        self
    }

    /// Its name for assistive technology, "Mute" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = label.into();
        self
    }

    /// Plays a falling snap on mute and a rising one on unmute.
    pub fn sound(mut self) -> Self {
        self.sound = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }
}

impl Styled for MuteToggle {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

const SPEAKER: &str = "M11 5L6 9H3v6h3l5 4V5z";
const INNER: &str = "M15.5 8.5a5 5 0 0 1 0 7";
const OUTER: &str = "M18.5 5.5a9.5 9.5 0 0 1 0 13";
const SLASH: &str = "M3 3l18 18";

/// Waves fold back into the speaker quickly.
const FOLD: Transition = Transition::tween(0.16, Ease::IN);
const CUT: Transition = Transition::tween(0.22, Ease::OUT);
const FADE: Transition = Transition::tween(0.16, Ease::OUT);
/// One wave waits for the next: the outer goes first and comes back last.
const STAGGER: f32 = 0.07;
/// The slash cuts once the waves have gone, and lifts before they return.
const CUT_DELAY: f32 = 0.12;
const RECOIL_SECONDS: f32 = 0.3;
const PUMP_SECONDS: f32 = 0.34;
const RIPPLE_SECONDS: f32 = 0.6;
const RIPPLE_DELAY: f32 = 0.2;

struct State {
    /// Its own state, when the caller doesn't keep it.
    own: bool,
    /// What it was in the last frame.
    seen: bool,
    changes: usize,
    /// Where the speaker is and how large, now and when the last change came.
    speaker: [f32; 2],
    interrupted: [f32; 2],
}

/// Everything that moves in the icon, in its 24 unit box.
#[derive(Clone, Copy)]
struct Picture {
    /// How far the speaker is moved, and its scale.
    speaker: [f32; 2],
    /// Scale and opacity.
    inner: [f32; 2],
    outer: [f32; 2],
    /// How far the ripple has come, and its opacity.
    ripple: Option<[f32; 2]>,
    slash: f32,
}

impl RenderOnce for MuteToggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let start = self.muted.unwrap_or(self.default_muted);
            let state = window.use_keyed_state("state", cx, |_, _| State {
                own: start,
                seen: start,
                changes: 0,
                speaker: [0., 1.],
                interrupted: [0., 1.],
            });
            let (muted, changes, interrupted) = state.update(cx, |state, _| {
                let muted = self.muted.unwrap_or(state.own);
                if state.seen != muted {
                    state.seen = muted;
                    state.changes += 1;
                    state.interrupted = state.speaker;
                }
                (muted, state.changes, state.interrupted)
            });
            let focus = self.focus.unwrap_or_else(|| {
                let own = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
                own.read(cx).clone()
            });

            let pointer = pointer("pointer", window, cx);
            let hovered = pointer.hovered && !self.disabled;
            let fade = Transition::css(0.2, Ease::TAILWIND);
            let color = if muted {
                theme.muted_foreground
            } else {
                theme.foreground
            };
            let color = animated("color", color, fade, window, cx);
            let background = if hovered {
                alpha(theme.muted, 0.6)
            } else {
                gpui::transparent_black()
            };
            let background = animated("background", background, fade, window, cx);
            let pressed = pointer.pressed && !self.disabled && !reduce;
            let scale = if pressed { 0.92 } else { 1. };
            let scale = animated("scale", scale, SPRING_PRESS, window, cx);

            let speaker = if changes == 0 || reduce {
                [0., 1.]
            } else {
                speaker(muted, changes, interrupted, window, cx)
            };
            state.update(cx, |state, _| state.speaker = speaker);
            let slash = match muted {
                _ if reduce => Transition::NONE,
                true => CUT.delay(CUT_DELAY),
                false => FOLD,
            };
            let slash = animated("slash", if muted { 1. } else { 0. }, slash, window, cx);
            let ripple = (changes > 0 && !muted && !reduce)
                .then(|| ripple(changes, window, cx))
                .flatten();
            let picture = Picture {
                speaker,
                inner: wave("inner", muted, usize::from(muted), reduce, window, cx),
                outer: wave("outer", muted, usize::from(!muted), reduce, window, cx),
                ripple,
                slash,
            };

            let ringed = focus_visible("ringed", &focus, window, cx);
            let mut button = div()
                .id(id)
                .relative()
                .flex_none()
                .size_10()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .border_1()
                .border_color(theme.border)
                .bg(background)
                .role(Role::Button)
                .aria_label(self.aria_label)
                .aria_toggled(Toggled::from(muted))
                .when(ringed, |this| {
                    let ring = ring(2., alpha(theme.ring, 0.5));
                    this.child(box_shadow(px(20.), [ring]).border(1.))
                })
                .child(picture.draw(color));
            if !self.disabled {
                let (sound, controlled) = (self.sound, self.muted.is_some());
                let on_muted_change = self.on_muted_change;
                button = pointer
                    .track(button)
                    .track_focus(&focus.tab_stop(true))
                    .cursor(CursorStyle::PointingHand)
                    .on_click(move |_, window, cx| {
                        let next = !muted;
                        if sound {
                            let sound = if next {
                                crate::sounds::TOGGLE_OFF
                            } else {
                                crate::sounds::TOGGLE_ON
                            };
                            sound.play(cx);
                        }
                        if !controlled {
                            state.update(cx, |state, cx| {
                                state.own = next;
                                cx.notify();
                            });
                        }
                        if let Some(on_muted_change) = &on_muted_change {
                            on_muted_change(next, window, cx);
                        }
                    });
            }
            button.style().refine(&self.style);
            effect(button)
                .transform(Transform::new().scale(scale))
                .opacity(if self.disabled { 0.5 } else { 1. })
        })
    }
}

/// The speaker recoils when the sound is cut, and pumps when it comes back. What the last change
/// interrupted finishes meanwhile.
fn speaker(
    muted: bool,
    nth: usize,
    [x, scale]: [f32; 2],
    window: &mut Window,
    cx: &mut App,
) -> [f32; 2] {
    let (seconds, delay) = if muted {
        (RECOIL_SECONDS, 0.)
    } else {
        (PUMP_SECONDS, CUT_DELAY)
    };
    let passed = motion::elapsed(("speaker", nth), (), Some(delay + seconds), window, cx);
    let t = ((passed - delay) / seconds).clamp(0., 1.);
    let rest = Ease::OUT.at(t);
    if muted {
        let recoil = keyframes(&[0., -1.5, 0.], &[], Ease::OUT, t);
        [recoil, scale + (1. - scale) * rest]
    } else {
        let pump = keyframes(&[1., 1.14, 1.], &[], Ease::OUT, t);
        [x * (1. - rest), pump]
    }
}

/// The scale and opacity of a wave, which shrinks toward the speaker as it goes back into it.
fn wave(
    id: &'static str,
    muted: bool,
    step: usize,
    reduce: bool,
    window: &mut Window,
    cx: &mut App,
) -> [f32; 2] {
    let wait = step as f32 * STAGGER;
    let (scale, opacity) = match (muted, reduce) {
        (true, false) => (FOLD.delay(wait), FOLD.delay(wait)),
        (true, true) => (Transition::NONE, FOLD.delay(wait)),
        (false, false) => (
            SPRING_PRESS.delay(CUT_DELAY + wait),
            FADE.delay(CUT_DELAY + wait),
        ),
        (false, true) => (Transition::NONE, FADE.delay(wait)),
    };
    let size = if muted && !reduce { 0.3 } else { 1. };
    let shown = if muted { 0. } else { 1. };
    window.with_id(id, |window| {
        [
            animated("scale", size, scale, window, cx),
            animated("opacity", shown, opacity, window, cx),
        ]
    })
}

/// `None` once it has faded.
fn ripple(nth: usize, window: &mut Window, cx: &mut App) -> Option<[f32; 2]> {
    let run_for = RIPPLE_DELAY + RIPPLE_SECONDS;
    let passed = motion::elapsed(("ripple", nth), (), Some(run_for), window, cx);
    let t = (passed - RIPPLE_DELAY) / RIPPLE_SECONDS;
    (t < 1.).then(|| {
        let t = t.max(0.);
        [
            Ease::OUT.at(t),
            keyframes(&[0., 0.5, 0.], &[], Ease::LINEAR, Ease::OUT.at(t)),
        ]
    })
}

/// A path of a 24 unit box shown at 20px in the middle of `bounds`, moved right by `x` and scaled
/// around `origin`, all in the box's units.
fn place(bounds: Bounds<Pixels>, x: f32, scale: f32, origin: [f32; 2]) -> Placement {
    const UNIT: f32 = 20. / 24.;
    let corner = |at: f32| px((at * (1. - scale) - 12.) * UNIT);
    let corner = point(corner(origin[0]) + px(x * UNIT), corner(origin[1]));
    Placement::at(bounds.center() + corner, UNIT * scale)
}

impl Picture {
    fn draw(self, color: Hsla) -> impl IntoElement {
        let sound = drawing(move |bounds, window, _| {
            let mut stroke = |path, x, scale, origin, opacity| {
                if opacity > 0. {
                    let at = place(bounds, x, scale, origin);
                    let color = alpha(color, opacity);
                    SvgPath::parse(path).stroke(Stroke::round(2.), at, color, window);
                }
            };
            let [x, scale] = self.speaker;
            stroke(SPEAKER, x, scale, [11., 12.], 1.);
            let [scale, opacity] = self.inner;
            stroke(INNER, 0., scale, [15.5, 12.], opacity);
            let [scale, opacity] = self.outer;
            stroke(OUTER, 0., scale, [18.5, 12.], opacity);
            if let Some([out, opacity]) = self.ripple {
                stroke(OUTER, 4. * out, 1. + 0.18 * out, [18.5, 12.], opacity);
            }
        });
        let sound = effect(sound.size_full());
        let sound = if self.slash > 0. {
            sound
                .mask(drawing(move |bounds, window, _| gap(bounds, self.slash, window)).size_full())
        } else {
            sound
        };
        let slash = drawing(move |bounds, window, _| {
            // Round ends show as a dot when there is nothing between them.
            let stroke = Stroke::round(2.).trim(0., self.slash.max(0.001));
            let at = place(bounds, 0., 1., [0., 0.]);
            SvgPath::parse(SLASH).stroke(stroke, at, color, window);
        });
        // The ripple leaves the icon's own box.
        div().relative().size_5().child(
            div()
                .absolute()
                .inset(px(-4.))
                .child(div().cover().child(sound))
                .child(slash.cover()),
        )
    }
}

/// Everything but the gap that the slash cuts through the speaker.
fn gap(bounds: Bounds<Pixels>, slash: f32, window: &mut Window) {
    const RADIUS: f32 = 5.5 / 2.;
    let end = 3. + 18. * slash;
    // Half the width, across the slash.
    let side = RADIUS * std::f32::consts::FRAC_1_SQRT_2;
    let arc =
        |path: crate::vector::SvgPathBuilder, to| path.arc_to(RADIUS, RADIUS, false, false, to);
    let path = SvgPath::builder()
        .move_to(-6., -6.)
        .line_to(30., -6.)
        .line_to(30., 30.)
        .line_to(-6., 30.)
        .close()
        .move_to(3. + side, 3. - side);
    // The other way around than the rectangle, which makes it a hole.
    let path = arc(path, [3. - side, 3. + side]).line_to(end - side, end + side);
    arc(path, [end + side, end - side]).close().build().fill(
        place(bounds, 0., 1., [0., 0.]),
        gpui::black(),
        window,
    );
}

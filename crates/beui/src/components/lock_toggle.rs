//! Lock toggle.

use crate::{
    motion::keyframes,
    prelude::*,
    shared::pill::{self, Action, Look, Pill, Shape, pill_button},
    vector::{Placement, Stroke, SvgPath, SvgPathBuilder, drawing},
};
use std::rc::Rc;

type OnLockedChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// A padlock toggle. Its shackle swings over and drops home with a knock, then the body fills
/// around the keyhole and the key turns. Unlocking pops the shackle up and open.
///
/// It keeps its own state unless [`locked`](Self::locked) is given.
///
/// ```
/// # use beui::{lock_toggle::LockToggle, prelude::*};
/// LockToggle::new("lock").on_locked_change(|locked, _, _| println!("locked: {locked}"));
/// ```
#[derive(IntoElement)]
pub struct LockToggle {
    pill: Pill,
    locked: Option<bool>,
    default_locked: bool,
    on_locked_change: Option<OnLockedChange>,
    icon_only: bool,
    labels: LockToggleLabels,
}

/// The words of a [`LockToggle`].
#[derive(Clone, Debug, PartialEq)]
pub struct LockToggleLabels {
    /// Names the button for assistive technology, locked or not. "Lock" by default.
    pub lock: SharedString,
    /// Stands beside the padlock while it is locked. "Locked" by default.
    pub locked: SharedString,
    /// Stands beside the padlock while it is open. "Unlocked" by default.
    pub unlocked: SharedString,
}

impl Default for LockToggleLabels {
    fn default() -> Self {
        Self {
            lock: "Lock".into(),
            locked: "Locked".into(),
            unlocked: "Unlocked".into(),
        }
    }
}

impl LockToggle {
    /// A locked padlock with a word beside it. `id` is unique among its siblings, and its own state
    /// is kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            pill: Pill::new(id),
            locked: None,
            default_locked: true,
            on_locked_change: None,
            icon_only: false,
            labels: LockToggleLabels::default(),
        }
    }

    /// Whether it is locked, when the caller keeps that.
    pub fn locked(mut self, locked: bool) -> Self {
        self.locked = Some(locked);
        self
    }

    /// Whether it starts locked, when it keeps its own state. It does by default.
    pub fn default_locked(mut self, locked: bool) -> Self {
        self.default_locked = locked;
        self
    }

    /// Called with the new state on each press.
    pub fn on_locked_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_locked_change = Some(Rc::new(handler));
        self
    }

    /// Leaves out the word beside the padlock, "Locked" or "Unlocked".
    pub fn icon_only(mut self, icon_only: bool) -> Self {
        self.icon_only = icon_only;
        self
    }
}

pill_button!(
    LockToggle,
    LockToggleLabels,
    "Plays a low press on lock and a light tap on unlock."
);

/// How far the shackle lifts clear of the body, how far it swings open on its right leg, and how
/// far it drops past its place.
const LIFT: f32 = -3.5;
const SWING: f32 = -34.;
const SEAT: f32 = 1.;
/// Locking: swing back over the body, drop in past home, settle.
const CLOSE_SECONDS: f32 = 0.5;
const CLOSE_TIMES: [f32; 4] = [0., 0.42, 0.7, 1.];
/// Unlocking: a short press down, pop up, then swing open.
const OPEN_SECONDS: f32 = 0.46;
const OPEN_TIMES: [f32; 4] = [0., 0.14, 0.42, 1.];
/// The body knocks down as the shackle seats.
const KNOCK_SECONDS: f32 = 0.5;
const KNOCK_TIMES: [f32; 4] = [0., 0.62, 0.78, 1.];
const TWIST_SECONDS: f32 = 0.34;
/// The body fills once the shackle has seated, and the key turns after.
const TWIST_DELAY: f32 = 0.34;
const FILL: Transition = Transition::tween(0.2, Ease::OUT);
const FILL_DELAY: f32 = 0.3;

struct State {
    /// Its own state, when the caller doesn't keep it.
    own: bool,
    /// What it was in the last frame.
    seen: bool,
    changes: usize,
}

impl RenderOnce for LockToggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.pill.id.clone();
        window.with_id(id, |window| {
            let start = self.locked.unwrap_or(self.default_locked);
            let state = window.use_keyed_state("state", cx, |_, _| State {
                own: start,
                seen: start,
                changes: 0,
            });
            let (locked, changes) = state.update(cx, |state, _| {
                let locked = self.locked.unwrap_or(state.own);
                state.changes += usize::from(state.seen != locked);
                state.seen = locked;
                (locked, state.changes)
            });
            let pointer = pointer("pointer", window, cx);
            let look = if locked {
                Look::tinted(cx)
            } else {
                Look::quiet(self.pill.hovered(&pointer), cx)
            };
            let icon = icon(locked, changes, window, cx);
            let labels = self.labels;
            let word = if locked {
                labels.locked
            } else {
                labels.unlocked
            };

            let (sound, controlled) = (self.pill.sound, self.locked.is_some());
            let on_locked_change = self.on_locked_change;
            let press: Action = Rc::new(move |window, cx| {
                // A press can come before the last one has been drawn.
                let locked = if controlled {
                    locked
                } else {
                    state.read(cx).own
                };
                let next = !locked;
                if sound && next {
                    crate::sounds::PRESS.play(cx);
                } else if sound {
                    crate::sounds::TAP.play(cx);
                }
                if !controlled {
                    state.update(cx, |state, cx| {
                        state.own = next;
                        cx.notify();
                    });
                }
                if let Some(on_locked_change) = &on_locked_change {
                    on_locked_change(next, window, cx);
                }
            });
            let shape = Shape {
                height: 36.,
                look,
                press: 0.95,
                gap: false,
            };
            let icon_only = self.icon_only;
            self.pill.show(pointer, shape, press, window, cx, |button| {
                let button = button
                    .aria_label(labels.lock)
                    .aria_toggled(locked.into())
                    .child(icon);
                if icon_only {
                    button.w_9().justify_center()
                } else {
                    button.pl_2p5().pr_2().child(pill::word(word))
                }
            })
        })
    }
}

/// Where the parts of the padlock are, in its 24 unit box.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pose {
    /// How far the shackle is moved down and turned about its right leg.
    shackle: [f32; 2],
    body: f32,
    /// How far the key is turned.
    key: f32,
}

impl Pose {
    fn resting(locked: bool) -> Self {
        Self {
            shackle: if locked { [0., 0.] } else { [LIFT, SWING] },
            body: 0.,
            key: 0.,
        }
    }

    /// `seconds` after it began to turn into `locked`.
    fn at(locked: bool, seconds: f32) -> Self {
        let (length, times, y, swing, wait, quarter) = if locked {
            let y = [LIFT, LIFT, SEAT, 0.];
            let swing = [SWING, 0., 0., 0.];
            (CLOSE_SECONDS, CLOSE_TIMES, y, swing, TWIST_DELAY, 90.)
        } else {
            let y = [0., 0.75, LIFT, LIFT];
            let swing = [0., 0., 0., SWING];
            (OPEN_SECONDS, OPEN_TIMES, y, swing, 0., -90.)
        };
        let step = |frames: &[f32; 4]| keyframes(frames, &times, Ease::OUT, seconds / length);
        let knock = if locked { 0.75 } else { 0. };
        let turned = (seconds - wait) / TWIST_SECONDS;
        Self {
            shackle: [step(&y), step(&swing)],
            body: keyframes(
                &[0., 0., knock, 0.],
                &KNOCK_TIMES,
                Ease::OUT,
                seconds / KNOCK_SECONDS,
            ),
            key: keyframes(&[0., quarter, 0.], &[], Ease::IN_OUT, turned),
        }
    }
}

fn icon(
    locked: bool,
    changes: usize,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let still = motion::reduced_motion(cx);
    let pose = if changes == 0 || still {
        let mut pose = Pose::resting(locked);
        if still {
            // It swings open where it stands.
            pose.shackle[0] = 0.;
        }
        pose
    } else {
        let run_for = if locked {
            TWIST_DELAY + TWIST_SECONDS
        } else {
            OPEN_SECONDS
        };
        let seconds = motion::elapsed(("change", changes), (), Some(run_for), window, cx);
        Pose::at(locked, seconds)
    };
    let wait = if locked && !still { FILL_DELAY } else { 0. };
    let target = f32::from(u8::from(locked));
    let filled = animated("filled", target, FILL.delay(wait), window, cx);
    drawing(move |bounds, window, _| pose.draw(filled, bounds, window))
        .flex_none()
        .size_4()
}

impl Pose {
    fn draw(self, filled: f32, bounds: gpui::Bounds<Pixels>, window: &mut Window) {
        let color = window.text_style().color;
        let [y, swing] = self.shackle;
        let mut at = Placement::fit(bounds, 24., 24.);
        let mut hinged = at.rotated(swing);
        hinged.pivot = [16., 11.];
        hinged.origin.y += px(y * at.scale);
        let shackle = SvgPath::parse("M8 11V7a4 4 0 0 1 8 0v4");
        shackle.stroke(Stroke::round(2.), hinged, color, window);

        at.origin.y += px(self.body * at.scale);
        if filled > 0. {
            let body = body(SvgPath::builder());
            let body = keyhole(body, self.key).build();
            body.fill(at, alpha(color, filled), window);
        }
        let outline = body(SvgPath::builder()).build();
        outline.stroke(Stroke::round(2.), at, color, window);
        if filled < 1. {
            // In ink while the body is empty.
            let keyhole = keyhole(SvgPath::builder(), self.key).build();
            keyhole.fill(at, alpha(color, 1. - filled), window);
        }
    }
}

/// A box of 15 by 10 with corners of 2, clockwise.
fn body(path: SvgPathBuilder) -> SvgPathBuilder {
    let corner = |path: SvgPathBuilder, to| path.arc_to(2., 2., false, true, to);
    let path = corner(path.move_to(6.5, 11.).line_to(17.5, 11.), [19.5, 13.]);
    let path = corner(path.line_to(19.5, 19.), [17.5, 21.]);
    let path = corner(path.line_to(6.5, 21.), [4.5, 19.]);
    corner(path.line_to(4.5, 13.), [6.5, 11.]).close()
}

/// A round head over a slot, turned by `degrees` about the head. It goes counterclockwise, which
/// cuts it out of the body.
fn keyhole(path: SvgPathBuilder, degrees: f32) -> SvgPathBuilder {
    const HEAD: f32 = 1.5;
    /// Half the slot's width.
    const SLOT: f32 = 0.8;
    const LENGTH: f32 = 2.5;
    let (sin, cos) = degrees.to_radians().sin_cos();
    let turned = |x: f32, y: f32| [12. + x * cos - y * sin, 15.25 + x * sin + y * cos];
    let neck = (HEAD * HEAD - SLOT * SLOT).sqrt();
    let [x, y] = turned(SLOT, neck);
    let path = path
        .move_to(x, y)
        .arc_to(HEAD, HEAD, true, false, turned(-SLOT, neck));
    let [x, y] = turned(-SLOT, LENGTH);
    let path = path.line_to(x, y);
    path.arc_to(SLOT, SLOT, false, false, turned(SLOT, LENGTH))
        .close()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_ways_end_at_rest() {
        for locked in [true, false] {
            assert_eq!(Pose::at(locked, 1.), Pose::resting(locked));
        }
        assert_eq!(Pose::at(true, 0.).shackle, Pose::resting(false).shackle);
    }
}

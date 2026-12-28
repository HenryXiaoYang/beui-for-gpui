//! Follow button.

use crate::{
    Transform,
    motion::SPRING_SWAP,
    prelude::*,
    shared::pill::{self, Action, Look, Pill, Shape, pill_button},
    text_morph::TextMorph,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{Context, Task};
use std::{rc::Rc, time::Duration};

type OnFollowingChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// A follow toggle in three beats: the pill closes into a circle with a spinner, a check draws
/// itself in, then it opens into Following. Pointing at that offers Unfollow.
///
/// It keeps its own state unless [`following`](Self::following) is given.
///
/// ```
/// # use beui::{follow_button::FollowButton, prelude::*};
/// FollowButton::new("follow")
///     .name("Ada Lovelace")
///     .on_following_change(|following, _, _| println!("following: {following}"));
/// ```
#[derive(IntoElement)]
pub struct FollowButton {
    pill: Pill,
    following: Option<bool>,
    default_following: bool,
    on_following_change: Option<OnFollowingChange>,
    name: Option<SharedString>,
    labels: FollowButtonLabels,
}

/// The words of a [`FollowButton`].
#[derive(Clone, Debug, PartialEq)]
pub struct FollowButtonLabels {
    /// Shown while the viewer isn't following, "Follow" by default. Also the button's name without
    /// a [`name`](FollowButton::name).
    pub follow: SharedString,
    /// Shown while the viewer is following, "Following" by default.
    pub following: SharedString,
    /// Shown in place of `following` while the pointer is on the button, "Unfollow" by default.
    pub unfollow: SharedString,
    /// Names the button for screen readers when it has a [`name`](FollowButton::name), "Follow
    /// {name}" by default.
    pub follow_name: SharedString,
}

impl Default for FollowButtonLabels {
    fn default() -> Self {
        Self {
            follow: "Follow".into(),
            following: "Following".into(),
            unfollow: "Unfollow".into(),
            follow_name: "Follow {name}".into(),
        }
    }
}

impl FollowButton {
    /// `id` is unique among its siblings: whether the viewer is following is kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            pill: Pill::new(id),
            following: None,
            default_following: false,
            on_following_change: None,
            name: None,
            labels: FollowButtonLabels::default(),
        }
    }

    /// Whether the viewer is following, when the caller keeps that.
    pub fn following(mut self, following: bool) -> Self {
        self.following = Some(following);
        self
    }

    /// Whether it starts as following, when it keeps its own state.
    pub fn default_following(mut self, following: bool) -> Self {
        self.default_following = following;
        self
    }

    /// Called with the new state on each press.
    pub fn on_following_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_following_change = Some(Rc::new(handler));
        self
    }

    /// Who is being followed. Only screen readers hear it, in the name of the button.
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }
}

pill_button!(
    FollowButton,
    FollowButtonLabels,
    "Plays a crisp select on follow, lower on unfollow."
);

/// The circle spins for a beat, then holds its check just long enough to read.
const LOADING: Duration = Duration::from_millis(700);
const CONFIRM: Duration = Duration::from_millis(480);
const EXIT: Transition = Transition::tween(0.12, Ease::OUT);
const DRAW: Transition = Transition::tween(0.26, Ease::OUT);
const DRAW_DELAY: f32 = 0.04;
/// The second stroke of the check waits for the first.
const DRAW_STAGGER: f32 = 0.08;
const SPIN_SECONDS: f32 = 0.8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Face {
    Follow,
    Loading,
    Confirm,
    Following,
    Unfollow,
}

/// Two strokes each, so that any of them morphs into any other.
type Glyph = [[f32; 4]; 2];
const PLUS: Glyph = [[12., 5., 12., 19.], [5., 12., 19., 12.]];
const TICK: Glyph = [[5., 12.5, 9.5, 17.], [9.5, 17., 19., 7.]];
const CROSS: Glyph = [[7., 7., 17., 17.], [17., 7., 7., 17.]];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Beat {
    Loading,
    Confirm,
}

struct State {
    /// Its own state, when the caller doesn't keep it.
    own: bool,
    /// What it was in the last frame.
    seen: bool,
    /// Where a fresh follow is, until it reads Following.
    beat: Option<Beat>,
    beats: Option<Task<()>>,
    hovered: bool,
    /// A fresh follow reads Following until the pointer leaves, so that the press which followed
    /// never shows Unfollow under the pointer.
    armed: bool,
}

impl State {
    fn new(following: bool) -> Self {
        Self {
            own: following,
            seen: following,
            beat: None,
            beats: None,
            hovered: false,
            armed: true,
        }
    }

    /// Whether this is a follow whose beats should play.
    fn update(&mut self, following: bool, hovered: bool, still: bool) -> bool {
        self.armed |= self.hovered && !hovered;
        self.hovered = hovered;
        if self.seen == following {
            return false;
        }
        self.seen = following;
        self.beats = None;
        self.beat = (following && !still).then_some(Beat::Loading);
        self.beat.is_some()
    }

    fn play(&mut self, cx: &mut Context<Self>) {
        self.beats = Some(cx.spawn(async move |this, cx| {
            for (beat, next) in [(LOADING, Some(Beat::Confirm)), (CONFIRM, None)] {
                cx.background_executor().timer(beat).await;
                let set = this.update(cx, |this, cx| {
                    this.beat = next;
                    cx.notify();
                });
                if set.is_err() {
                    break;
                }
            }
        }));
    }

    fn face(&self) -> Face {
        match self.beat {
            _ if !self.seen => Face::Follow,
            Some(Beat::Loading) => Face::Loading,
            Some(Beat::Confirm) => Face::Confirm,
            None if self.hovered && self.armed => Face::Unfollow,
            None => Face::Following,
        }
    }
}

impl RenderOnce for FollowButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.pill.id.clone();
        window.with_id(id, |window| {
            let start = self.following.unwrap_or(self.default_following);
            let state = window.use_keyed_state("state", cx, |_, _| State::new(start));
            let pointer = pointer("pointer", window, cx);
            let hovered = self.pill.hovered(&pointer);
            let still = motion::reduced_motion(cx);
            let (following, face) = state.update(cx, |state, cx| {
                let following = self.following.unwrap_or(state.own);
                if state.update(following, hovered, still) {
                    state.play(cx);
                }
                (following, state.face())
            });
            let labels = self.labels;
            let (look, word) = match face {
                Face::Follow => (Look::solid(hovered, cx), Some(&labels.follow)),
                Face::Loading | Face::Confirm => (Look::solid(hovered, cx), None),
                Face::Following => {
                    let look = Look {
                        border: theme.border,
                        background: gpui::transparent_black(),
                        color: theme.foreground,
                    };
                    (look, Some(&labels.following))
                }
                Face::Unfollow => {
                    let look = Look {
                        border: alpha(theme.destructive, 0.4),
                        background: alpha(theme.destructive, 0.05),
                        color: theme.destructive,
                    };
                    (look, Some(&labels.unfollow))
                }
            };
            // Spaces instead of padding: they morph with the letters, and without a word the pill
            // is a circle.
            let word = word.map_or(SharedString::default(), |word| format!(" {word} ").into());
            let name = pill::named(self.name, &labels.follow_name, &labels.follow);
            let icon = icon(face, window, cx);

            let (sound, controlled) = (self.pill.sound, self.following.is_some());
            let on_following_change = self.on_following_change;
            let press: Action = Rc::new(move |window, cx| {
                // A press can come before the last one has been drawn.
                let following = if controlled {
                    following
                } else {
                    state.read(cx).own
                };
                let next = !following;
                if sound {
                    crate::sounds::SELECT.play_with(1., if next { 1. } else { 0.8 }, cx);
                }
                state.update(cx, |state, cx| {
                    if !controlled {
                        state.own = next;
                    }
                    state.armed &= !next;
                    cx.notify();
                });
                if let Some(on_following_change) = &on_following_change {
                    on_following_change(next, window, cx);
                }
            });
            let shape = Shape {
                height: 32.,
                look,
                press: 0.95,
                gap: false,
            };
            let pill = self.pill.busy(face == Face::Loading);
            pill.show(pointer, shape, press, window, cx, |button| {
                button
                    .px_2()
                    .aria_label(name)
                    .aria_toggled(following.into())
                    .child(icon)
                    .child(TextMorph::new("word", word).centered(true))
            })
        })
    }
}

/// The spinner or the glyph, in and out of the same slot in the same way.
fn icon(shown: Face, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let mut slot = div().relative().flex_none().size_4();
    for face in pill::faces(shown == Face::Loading, EXIT, window, cx) {
        slot = slot.child(window.with_id(usize::from(face.key), |window| {
            let spring = SPRING_SWAP.from_rest();
            let opacity = face.travel("opacity", [0., 1., 0.], spring, window, cx);
            let scale = face.travel("scale", [0.6, 1., 0.6], SPRING_SWAP, window, cx);
            let blur = face.travel("blur", [3., 0., 3.], spring, window, cx);
            let icon = if face.key {
                spinner(window, cx).into_any_element()
            } else {
                mark(shown, window, cx).into_any_element()
            };
            div().cover().child(
                effect(icon)
                    .transform(Transform::new().scale(scale))
                    .opacity(opacity)
                    .blur(blur.max(0.)),
            )
        }));
    }
    slot
}

fn spinner(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let turns = motion::elapsed("spin", (), None, window, cx) / SPIN_SECONDS;
    drawing(move |bounds, window, _| {
        let color = window.text_style().color;
        let at = Placement::fit(bounds, 24., 24.).rotated(turns.fract() * 360.);
        let ring = SvgPath::parse("M4 12a8 8 0 1 0 16 0a8 8 0 1 0-16 0Z");
        ring.stroke(Stroke::round(2.5), at, alpha(color, 0.3), window);
        SvgPath::parse("M12 4a8 8 0 0 1 8 8").stroke(Stroke::round(2.5), at, color, window);
    })
    .size_full()
}

/// The plus, the check or the cross. Coming out of the spinner the check draws itself, and
/// otherwise the strokes of one turn into those of the next.
fn mark(face: Face, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let still = motion::reduced_motion(cx);
    let glyph = match face {
        // The plus stays a plus while it makes room for the spinner.
        Face::Follow | Face::Loading => PLUS,
        Face::Unfollow => CROSS,
        _ => TICK,
    };
    let from = if face == Face::Confirm && !still {
        0.
    } else {
        1.
    };
    let strokes: [_; 2] = std::array::from_fn(|index| {
        let spring = if still {
            Transition::NONE
        } else {
            SPRING_SWAP.from_rest()
        };
        let line = animated(("line", index), glyph[index], spring, window, cx);
        let draw = DRAW.delay(DRAW_DELAY + index as f32 * DRAW_STAGGER);
        let drawn = animated_from(("drawn", index), from, 1., draw, window, cx);
        (line, drawn)
    });
    drawing(move |bounds, window, _| {
        let color = window.text_style().color;
        let at = Placement::fit(bounds, 24., 24.);
        for ([x1, y1, x2, y2], drawn) in strokes {
            let line = SvgPath::builder().move_to(x1, y1).line_to(x2, y2).build();
            line.stroke(pill::partly(2.5, drawn), at, color, window);
        }
    })
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_follow_plays_its_beats_and_then_offers_the_way_back() {
        let mut state = State::new(false);
        assert_eq!(state.face(), Face::Follow);
        assert!(state.update(true, false, false));
        assert_eq!(state.face(), Face::Loading);
        assert!(!state.update(true, true, false));
        state.beat = Some(Beat::Confirm);
        assert_eq!(state.face(), Face::Confirm);
        state.beat = None;
        assert_eq!(state.face(), Face::Unfollow);
        assert!(!state.update(false, true, false));
        assert_eq!(state.face(), Face::Follow);
    }

    #[test]
    fn unfollow_waits_until_the_pointer_has_left_once() {
        let mut state = State::new(false);
        state.update(false, true, true);
        state.armed = false;
        state.update(true, true, true);
        assert_eq!(state.face(), Face::Following);
        state.update(true, false, true);
        state.update(true, true, true);
        assert_eq!(state.face(), Face::Unfollow);
    }

    #[test]
    fn a_change_of_mind_ends_the_beats() {
        let mut state = State::new(false);
        state.update(true, false, false);
        assert!(!state.update(false, false, false));
        assert_eq!((state.beat, state.face()), (None, Face::Follow));
    }
}

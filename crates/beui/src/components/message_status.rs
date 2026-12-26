//! Message status.

use crate::{
    motion::{SPRING_PRESS, SPRING_SWAP, keyframes},
    prelude::*,
    text_morph::TextMorph,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::Role;

/// How far a message has come.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageStatusValue {
    /// A ring that fills slowly and never quite closes.
    #[default]
    Sending,
    /// One badge with a check.
    Sent,
    /// Two badges with checks, one half behind the other.
    Delivered,
    /// Two badges in the primary color.
    Read,
}

/// The delivery state of a sent message as round badges. A ring fills while it sends and closes
/// into a check for Sent, a second badge slides out from behind it for Delivered, and both take
/// the primary color once it is read.
///
/// ```
/// # use beui::{message_status::{MessageStatus, MessageStatusValue}, prelude::*};
/// MessageStatus::new("status", MessageStatusValue::Delivered).show_label(true);
/// ```
#[derive(IntoElement)]
pub struct MessageStatus {
    id: ElementId,
    status: MessageStatusValue,
    show_label: bool,
    labels: MessageStatusLabels,
    style: StyleRefinement,
}

/// The words of a [`MessageStatus`].
#[derive(Clone, Debug, PartialEq)]
pub struct MessageStatusLabels {
    /// The word for a message that is being sent, which screen readers read also while it is
    /// hidden. "Sending" by default.
    pub sending: SharedString,
    /// The word for a message that was sent, which screen readers read also while it is hidden.
    /// "Sent" by default.
    pub sent: SharedString,
    /// The word for a message that was delivered, which screen readers read also while it is
    /// hidden. "Delivered" by default.
    pub delivered: SharedString,
    /// The word for a message that was read, which screen readers read also while it is hidden.
    /// "Read" by default.
    pub read: SharedString,
}

impl Default for MessageStatusLabels {
    fn default() -> Self {
        Self {
            sending: "Sending".into(),
            sent: "Sent".into(),
            delivered: "Delivered".into(),
            read: "Read".into(),
        }
    }
}

impl MessageStatus {
    /// `status` shows as badges without a word. `id` is unique among its siblings: a new status
    /// under the same one is animated.
    pub fn new(id: impl Into<ElementId>, status: MessageStatusValue) -> Self {
        Self {
            id: id.into(),
            status,
            show_label: false,
            labels: MessageStatusLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Shows the status as a word next to the badges.
    pub fn show_label(mut self, show_label: bool) -> Self {
        self.show_label = show_label;
        self
    }

    /// Its words, for translation.
    pub fn labels(mut self, labels: MessageStatusLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl Styled for MessageStatus {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

const FADE: Transition = Transition::tween(0.16, Ease::OUT);
const QUICK_OUT: Transition = Transition::tween(0.12, Ease::IN);
/// While it sends the ring creeps toward full and never quite gets there.
const PROGRESS_SECONDS: f32 = 2.4;
const PROGRESS: f32 = 0.85;
/// Once sent the ring closes, then the badge fills and the check draws.
const CLOSE: Transition = Transition::tween(0.18, Ease::OUT);
const FILL_DELAY: f32 = 0.14;
const DRAW: Transition = Transition::tween(0.24, Ease::OUT).delay(0.24);
const POP_SECONDS: f32 = 0.34;
/// For Read the colour lands on the back badge first, then the front.
const READ_STAGGER: f32 = 0.1;
const RECOLOR: Transition = Transition::css(0.3, Ease::TAILWIND);

/// Two badges that overlap by half once it is delivered.
const BADGE: f32 = 20.;
const WIDTH: f32 = 30.;
const CENTER: f32 = (WIDTH - BADGE) / 2.;
const FRONT: f32 = WIDTH - BADGE;

impl RenderOnce for MessageStatus {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let still = motion::reduced_motion(cx);
        let status = self.status;
        let word = match status {
            MessageStatusValue::Sending => self.labels.sending,
            MessageStatusValue::Sent => self.labels.sent,
            MessageStatusValue::Delivered => self.labels.delivered,
            MessageStatusValue::Read => self.labels.read,
        };
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let read = status == MessageStatusValue::Read;
            let double = read || status == MessageStatusValue::Delivered;
            // Tucked behind the front badge until delivered.
            let (tucked, small) = if still { (0., 1.) } else { (CENTER, 0.6) };
            let ([x, scale, shown], glide, fade) = match double {
                true if still => ([0., 1., 1.], FADE, FADE),
                true => ([0., 1., 1.], SPRING_SWAP, FADE),
                false => ([tucked, small, 0.], QUICK_OUT, QUICK_OUT),
            };
            let x = animated("back", x, glide, window, cx);
            let scale = animated("back scale", scale, glide, window, cx);
            let shown = animated("back shown", shown, fade, window, cx);
            // It keeps its colours up to date also while nothing shows.
            let back = Badge::new("back badge", status, false, window, cx);
            let back = (shown > 0.).then(|| {
                let badges = back.draw(x, scale, theme.background);
                div().cover().child(effect(badges).opacity(shown))
            });

            let glide = if still { Transition::NONE } else { SPRING_SWAP };
            let x = if double { FRONT } else { CENTER };
            let x = animated("front", x, glide, window, cx);
            let front = Badge::new("front badge", status, true, window, cx);
            let badges = div()
                .relative()
                .flex_none()
                .w(px(WIDTH))
                .h_5()
                .children(back)
                .child(div().cover().child(front.draw(x, 1., theme.background)));

            let color = tint(read, cx);
            let color = animated("color", color, RECOLOR, window, cx);
            let root = div()
                .flex()
                .flex_none()
                .items_center()
                .gap_1p5()
                .type_sm()
                .text_color(color)
                .id(id)
                .child(badges);
            let mut root = if self.show_label {
                root.child(TextMorph::new("word", word))
            } else {
                root.role(Role::Image).aria_label(word)
            };
            root.style().refine(&self.style);
            root
        })
    }
}

fn tint(read: bool, cx: &App) -> Hsla {
    let theme = cx.theme();
    if read {
        theme.primary
    } else {
        theme.muted_foreground
    }
}

/// One round badge as it is now: maybe a ring that shows progress, then a disc with a check.
#[derive(Clone, Copy)]
struct Badge {
    color: Hsla,
    scale: f32,
    /// How visible the ring's track is, and how much of the ring is there.
    ring: Option<[f32; 2]>,
    disc: f32,
    disc_shown: f32,
    check: f32,
}

impl Badge {
    /// The front badge has the ring. The back one is always filled.
    fn new(
        id: &'static str,
        status: MessageStatusValue,
        front: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        window.with_id(id, |window| {
            let still = motion::reduced_motion(cx);
            let read = status == MessageStatusValue::Read;
            let sending = front && status == MessageStatusValue::Sending;
            let delay = if front { READ_STAGGER } else { 0. };
            let recolor = if read { RECOLOR.delay(delay) } else { RECOLOR };
            let color = animated("color", tint(read, cx), recolor, window, cx);

            // A small pop as the colour lands, unless it was read from the start.
            let calm = window.use_keyed_state("calm", cx, |_, _| read);
            let calm = calm.update(cx, |calm, _| {
                *calm &= read;
                *calm
            });
            let (scale, settle) = if read && !calm && !still {
                let run_for = Some(delay + POP_SECONDS);
                let seconds = motion::elapsed("pop", (), run_for, window, cx) - delay;
                let pop = keyframes(&[1., 1.16, 1.], &[], Ease::OUT, seconds / POP_SECONDS);
                (pop, Transition::NONE)
            } else {
                (1., FADE)
            };
            let scale = animated("scale", scale, settle, window, cx);

            let ring = front.then(|| {
                let track = if sending { 0.25 } else { 0. };
                let track = animated("track", track, FADE, window, cx);
                let run_for = Some(if sending { PROGRESS_SECONDS } else { 0. });
                let seconds = motion::elapsed("sending", sending, run_for, window, cx);
                let (length, transition) = match sending {
                    true if still => (PROGRESS, Transition::NONE),
                    true => {
                        let crept = Ease::OUT.at(seconds / PROGRESS_SECONDS);
                        (PROGRESS * crept, Transition::NONE)
                    }
                    false if still => (1., Transition::NONE),
                    false => (1., CLOSE),
                };
                let length = animated_from("length", 0., length, transition, window, cx);
                [track, length]
            });

            let filled = f32::from(u8::from(!sending));
            let (grow, fade, draw) = if sending {
                (QUICK_OUT, QUICK_OUT, QUICK_OUT)
            } else {
                (SPRING_PRESS.delay(FILL_DELAY), FADE.delay(FILL_DELAY), DRAW)
            };
            let instant = |transition| if still { Transition::NONE } else { transition };
            let size = if still { 1. } else { filled };
            Self {
                color,
                scale,
                ring,
                disc: animated("disc", size, instant(grow), window, cx),
                disc_shown: animated("disc shown", filled, fade, window, cx),
                check: animated("check", filled, instant(draw), window, cx),
            }
        })
    }

    /// Draws it `x` pixels from the left of its parent, whose background is `paper`.
    fn draw(self, x: f32, scale: f32, paper: Hsla) -> gpui::Div {
        let scale = scale * self.scale;
        let place = move |bounds: gpui::Bounds<Pixels>, scale: f32| {
            let middle = bounds.origin + point(px(x + BADGE / 2.), px(BADGE / 2.));
            Placement::at(middle, scale)
        };
        let ring = self.ring.map(|[track, length]| {
            drawing(move |bounds, window, _| {
                // Clockwise from the top.
                let circle = SvgPath::parse("M0-8a8 8 0 0 1 0 16a8 8 0 0 1 0-16Z");
                let at = place(bounds, scale);
                let track = alpha(self.color, track);
                circle.stroke(Stroke::round(2.), at, track, window);
                let stroke = Stroke::round(2.).trim(0., length.max(0.001));
                circle.stroke(stroke, at, self.color, window);
            })
            .cover()
        });
        let disc = (self.disc_shown > 0.).then(|| {
            let disc = drawing(move |bounds, window, _| {
                let circle = SvgPath::parse("M-1 0a1 1 0 1 0 2 0a1 1 0 1 0-2 0Z");
                let scale = scale * self.disc.max(0.);
                // A halo in the page's colour, so that overlapping badges read as a stack.
                circle.fill(place(bounds, 11.5 * scale), paper, window);
                circle.fill(place(bounds, 9.5 * scale), self.color, window);
                let check = SvgPath::parse("M-3.6 0.3l2.4 2.4 4.8-5");
                let stroke = Stroke::round(2.).trim(0., self.check.max(0.001));
                check.stroke(stroke, place(bounds, scale), paper, window);
            });
            let disc = effect(disc.size_full()).opacity(self.disc_shown);
            div().cover().child(disc)
        });
        div().size_full().relative().children(ring).children(disc)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Render, TestAppContext, VisualTestContext};
    use std::time::Duration;

    struct Chat(MessageStatusValue);

    impl Render for Chat {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            MessageStatus::new("status", self.0).show_label(true)
        }
    }

    /// Runs the clock for `ms`, a frame at a time. Returns whether it still moves.
    fn pass(ms: u64, cx: &mut VisualTestContext) -> bool {
        let mut callbacks = 0;
        for _ in 0..ms.div_ceil(16) {
            cx.executor().advance_clock(Duration::from_millis(16));
            callbacks = cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
        }
        callbacks > 0
    }

    #[gpui::test]
    fn only_a_change_moves_it_and_then_it_rests(cx: &mut TestAppContext) {
        use MessageStatusValue::{Delivered, Read, Sending, Sent};
        cx.update(crate::init);
        let (chat, cx) = cx.add_window_view(|_, _| Chat(Read));
        // It was read before it was shown, so only the ring closes, under the badge.
        assert!(!pass(200, cx));
        for status in [Sending, Read, Sent, Delivered, Sending, Sent, Read] {
            chat.update(cx, |chat, cx| {
                chat.0 = status;
                cx.notify();
            });
            assert!(pass(48, cx), "{status:?}");
        }
        assert!(!pass(3000, cx));
    }
}

//! Resend code button.

pub use crate::shared::pill::ButtonHandle;

use crate::work::{Work, at_once, work};
use crate::{
    Transform,
    interaction::focus_visible,
    number::{DigitSwap, DigitSwapDirection},
    prelude::*,
    shared::pill::{self, Action},
    text_morph::TextMorph,
    vector::{Placement, SvgPath, drawing},
};
use gpui::{CursorStyle, Entity, FocusHandle, Role, Task};
use std::{fmt::Debug, rc::Rc, time::Duration};

type OnResend = Rc<dyn Fn(&mut Window, &mut App) -> Work>;

/// A resend code button that is its own timer. During the cooldown a tint charges across the pill
/// while the seconds roll down. Fully charged it turns solid, its arrow spins a full turn and the
/// label morphs. Pressing shows a spinner while the code sends, pops a check, then charges again.
///
/// ```
/// # use beui::{prelude::*, resend_button::ResendButton};
/// ResendButton::new("resend").seconds(60).on_resend(|_, cx| {
///     cx.background_spawn(async { std::fs::write("code.txt", "4096") })
/// });
/// ```
#[derive(IntoElement)]
pub struct ResendButton {
    id: ElementId,
    seconds: u32,
    on_resend: Option<OnResend>,
    start_on_mount: bool,
    on_available: Option<Action>,
    labels: ResendButtonLabels,
    sound: bool,
    disabled: bool,
    focus: Option<FocusHandle>,
    handle: Option<ButtonHandle>,
    style: StyleRefinement,
}

/// The words of a [`ResendButton`].
#[derive(Clone, Debug, PartialEq)]
pub struct ResendButtonLabels {
    /// The text when it can be pressed, "Resend code" by default. Also its name for assistive
    /// technology.
    pub resend: SharedString,
    /// The text during the cooldown, "Resend in {time}" by default. `{time}` is what is left, such
    /// as 0:30.
    pub cooldown: SharedString,
    /// The text while the code is sent, "Sending" by default.
    pub sending: SharedString,
    /// The text for 1.2 seconds after the code was sent, "Code sent" by default. It is also
    /// announced.
    pub sent: SharedString,
    /// What assistive technology reads during the cooldown, "Available in {time}" by default.
    pub wait: SharedString,
    /// Announced when the cooldown ends, "You can resend the code now" by default.
    pub available: SharedString,
}

impl Default for ResendButtonLabels {
    fn default() -> Self {
        Self {
            resend: "Resend code".into(),
            cooldown: "Resend in {time}".into(),
            sending: "Sending".into(),
            sent: "Code sent".into(),
            wait: "Available in {time}".into(),
            available: "You can resend the code now".into(),
        }
    }
}

impl ResendButton {
    /// `id` is unique among its siblings: the cooldown is kept under it. It starts in a cooldown of
    /// 30 seconds.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            seconds: 30,
            on_resend: None,
            start_on_mount: true,
            on_available: None,
            labels: ResendButtonLabels::default(),
            sound: false,
            disabled: false,
            focus: None,
            handle: None,
            style: StyleRefinement::default(),
        }
    }

    /// How long the cooldown takes. 30 seconds by default. A change counts from the next one.
    pub fn seconds(mut self, seconds: u32) -> Self {
        self.seconds = seconds;
        self
    }

    /// Sends the code again. Sending shows until the task is done; if it fails the button is ready
    /// again. The task goes on if the button disappears. `Task::ready(Ok::<_, ()>(()))` shows Code
    /// sent at once.
    pub fn on_resend<E: Debug + 'static>(
        mut self,
        handler: impl Fn(&mut Window, &mut App) -> Task<Result<(), E>> + 'static,
    ) -> Self {
        self.on_resend = Some(Rc::new(move |window, cx| work(handler(window, cx))));
        self
    }

    /// Whether it starts in the cooldown, as right after the first code was sent. On by default.
    pub fn start_on_mount(mut self, start: bool) -> Self {
        self.start_on_mount = start;
        self
    }

    /// Called once the cooldown ends and the button can be pressed again.
    pub fn on_available(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_available = Some(Rc::new(handler));
        self
    }

    /// The button's texts in another language. English by default.
    pub fn labels(mut self, labels: ResendButtonLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Plays a send on press and a ping once it can resend.
    pub fn sound(mut self, sound: bool) -> Self {
        self.sound = sound;
        self
    }

    /// Dims it and takes no presses and no focus from Tab. A cooldown runs on.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Uses this handle instead of one of its own, to focus the button from code.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// Lets code press the button, with a handle that you keep. See [`ButtonHandle`].
    pub fn handle(mut self, handle: &ButtonHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }
}

impl Styled for ResendButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// It looks at the clock this often, so a late timer never skips a digit.
const TICK: Duration = Duration::from_millis(200);
/// Sending shows at least this long, so a fast request still reads as one.
const SENDING: Duration = Duration::from_millis(500);
/// How long Code sent holds before the next cooldown.
const SENT: Duration = Duration::from_millis(1200);

const EXIT: Transition = Transition::tween(0.12, Ease::OUT);
const FADE: Transition = Transition::tween(0.16, Ease::OUT);
const RESIZE: Transition = Transition::tween(0.24, Ease::OUT);
const SPIN_SECONDS: f32 = 0.8;
const WAKE_SPRING: Transition = Transition::spring(300., 12., 0.8);
const POP_SPRING: Transition = Transition::spring(520., 14., 0.6);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Cooling,
    Ready,
    Sending,
    Sent,
}

struct State {
    phase: Phase,
    /// Seconds of the running cooldown, fixed when it starts.
    total: u32,
    remaining: u32,
    /// Counts cooldowns, so that each charge starts empty.
    cycle: usize,
    announcement: SharedString,
    latest: Latest,
    /// The clock of the cooldown, or what follows on Sending or Code sent.
    timer: Option<Task<()>>,
}

/// The props that timers need.
#[derive(Clone)]
struct Latest {
    seconds: u32,
    on_resend: Option<OnResend>,
    on_available: Option<Action>,
    labels: ResendButtonLabels,
    sound: bool,
}

/// Whole seconds until `end`, on a clock of milliseconds.
fn seconds_left(end: f64, now: f64) -> u32 {
    (((end - now) * 1000.).round() / 1000.).ceil().max(0.) as u32
}

fn format_time(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// Runs the clock of the cooldown that has just begun.
fn cool(state: &Entity<State>, window: &mut Window, cx: &mut App) {
    let end = motion::now(cx) + f64::from(state.read(cx).total);
    let weak = state.downgrade();
    let timer = window.spawn(cx, async move |cx| {
        loop {
            cx.background_executor().timer(TICK).await;
            let over = cx.update(|window, cx| {
                let state = weak.upgrade()?;
                let left = seconds_left(end, motion::now(cx));
                let latest = state.update(cx, |state, cx| {
                    if state.remaining != left {
                        state.remaining = left;
                        cx.notify();
                    }
                    (left == 0).then(|| {
                        state.phase = Phase::Ready;
                        state.announcement = state.latest.labels.available.clone();
                        cx.notify();
                        state.latest.clone()
                    })
                });
                if let Some(latest) = &latest {
                    if latest.sound {
                        crate::sounds::PING.play(cx);
                    }
                    if let Some(on_available) = &latest.on_available {
                        on_available(window, cx);
                    }
                }
                Some(latest.is_some())
            });
            if !matches!(over, Ok(Some(false))) {
                break;
            }
        }
    });
    state.update(cx, |state, _| state.timer = Some(timer));
}

/// Code sent holds a beat, then the next cooldown starts charging.
fn confirm_sent(state: &Entity<State>, window: &mut Window, cx: &mut App) {
    let weak = state.downgrade();
    let timer = window.spawn(cx, async move |cx| {
        cx.background_executor().timer(SENT).await;
        // It fails when the window is gone.
        let _ = cx.update(|window, cx| {
            let Some(state) = weak.upgrade() else {
                return;
            };
            state.update(cx, |state, cx| {
                state.total = state.latest.seconds;
                state.remaining = state.total;
                state.cycle += 1;
                state.phase = Phase::Cooling;
                cx.notify();
            });
            cool(&state, window, cx);
        });
    });
    state.update(cx, |state, cx| {
        state.phase = Phase::Sent;
        state.announcement = state.latest.labels.sent.clone();
        state.timer = Some(timer);
        cx.notify();
    });
}

fn resend(state: &Entity<State>, window: &mut Window, cx: &mut App) {
    if state.read(cx).phase != Phase::Ready {
        return;
    }
    let latest = state.update(cx, |state, _| {
        state.announcement = SharedString::default();
        state.latest.clone()
    });
    if latest.sound {
        crate::sounds::SEND.play(cx);
    }
    let Some(mut sending) = latest.on_resend.map(|resend| resend(window, cx)) else {
        return confirm_sent(state, window, cx);
    };
    match at_once(&mut sending) {
        Some(Ok(())) => return confirm_sent(state, window, cx),
        Some(Err(())) => return,
        None => {}
    }
    state.update(cx, |state, cx| {
        state.phase = Phase::Sending;
        cx.notify();
    });
    let weak = state.downgrade();
    let shown = cx.background_executor().timer(SENDING);
    window
        .spawn(cx, async move |cx| {
            let sent = sending.await.is_ok();
            if sent {
                shown.await;
            }
            // It fails when the window is gone.
            let _ = cx.update(|window, cx| {
                let Some(state) = weak.upgrade() else {
                    return;
                };
                if sent {
                    confirm_sent(&state, window, cx);
                } else {
                    state.update(cx, |state, cx| {
                        state.phase = Phase::Ready;
                        cx.notify();
                    });
                }
            });
        })
        .detach();
}

impl RenderOnce for ResendButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let latest = Latest {
                seconds: self.seconds,
                on_resend: self.on_resend,
                on_available: self.on_available,
                labels: self.labels.clone(),
                sound: self.sound,
            };
            let state = window.use_keyed_state("state", cx, |_, _| State {
                phase: if self.start_on_mount {
                    Phase::Cooling
                } else {
                    Phase::Ready
                },
                total: self.seconds,
                remaining: self.seconds,
                cycle: 0,
                announcement: SharedString::default(),
                latest: latest.clone(),
                timer: None,
            });
            let (starts, phase, total, remaining, cycle, announcement) =
                state.update(cx, |state, _| {
                    state.latest = latest;
                    (
                        state.phase == Phase::Cooling && state.timer.is_none(),
                        state.phase,
                        state.total,
                        state.remaining,
                        state.cycle,
                        state.announcement.clone(),
                    )
                });
            if starts {
                cool(&state, window, cx);
            }
            let press: Action = Rc::new(move |window, cx| resend(&state, window, cx));
            if let Some(handle) = &self.handle {
                let ready = phase == Phase::Ready && !self.disabled;
                handle.set(ready.then(|| press.clone()));
            }
            let focus = self.focus.unwrap_or_else(|| {
                window
                    .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
                    .read(cx)
                    .clone()
            });
            let pointer = pointer("pointer", window, cx);

            let cooling = phase == Phase::Cooling;
            let ready = phase == Phase::Ready;
            let (color, border, background) = if cooling {
                let track = alpha(theme.foreground, 0.04);
                (theme.muted_foreground, theme.border_strong, track)
            } else {
                let lit = ready && pointer.hovered && !self.disabled;
                let background = alpha(theme.primary, if lit { 0.9 } else { 1. });
                (theme.primary_foreground, theme.primary, background)
            };
            let fade = Transition::css(0.2, Ease::TAILWIND);
            let color = animated("color", color, fade, window, cx);
            let border = animated("border", border, fade, window, cx);
            let background = animated("background", background, fade, window, cx);
            let pressed = pointer.pressed && ready && !self.disabled && !reduce;
            let scale = if pressed { 0.95 } else { 1. };
            let scale = animated("scale", scale, motion::SPRING_PRESS, window, cx);

            let charge = Charge {
                cycle: cooling.then_some(cycle),
                total: total as f32,
                left: remaining as f32 / total.max(1) as f32,
                color: alpha(theme.primary, 0.15),
                reduce,
            };
            let charge = charge.element(window, cx);
            let icon = icon(phase, reduce, window, cx);
            let time = format_time(remaining);
            let (before, after) = match self.labels.cooldown.split_once("{time}") {
                Some((before, after)) => (before.to_string(), after.to_string()),
                None => (self.labels.cooldown.to_string(), String::new()),
            };
            let words: SharedString = match phase {
                Phase::Cooling => before.into(),
                Phase::Ready => self.labels.resend.clone(),
                Phase::Sending => self.labels.sending.clone(),
                Phase::Sent => self.labels.sent.clone(),
            };
            let countdown = countdown(
                cooling.then(|| (time.clone(), after)),
                theme.foreground,
                reduce,
                window,
                cx,
            );

            let ringed = focus_visible("ringed", &focus, window, cx) && !self.disabled;
            // A child, because GPUI paints an element's own border over its children, and the charge
            // passes over this one.
            let outline = div().cover().rounded_full().border_1().border_color(border);
            let mut button = div()
                .id("button")
                .relative()
                .flex()
                .flex_none()
                .h_10()
                .items_center()
                .gap_2()
                .rounded_full()
                .px(px(17.))
                .type_sm()
                .medium()
                .text_color(color)
                .bg(background)
                .role(Role::Button)
                .aria_label(self.labels.resend.clone())
                .aria({
                    let busy = phase == Phase::Sending;
                    let off = !ready || self.disabled;
                    move |node| {
                        if off {
                            node.set_disabled();
                        }
                        if busy {
                            node.set_busy();
                        }
                    }
                })
                .when(cooling, |this| {
                    this.aria_description(self.labels.wait.replace("{time}", &time))
                })
                .when(ringed, |this| {
                    let rings = [ring(2., theme.background), ring(4., theme.ring)];
                    this.child(box_shadow(px(20.), rings))
                })
                .child(outline)
                .children(charge)
                .child(icon)
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .child(TextMorph::new("words", words).tabular().centered(true))
                        .children(countdown),
                )
                .track_focus(&focus.tab_stop(!self.disabled));
            button = pointer.track(button);
            if !self.disabled {
                let cursor = if cooling {
                    CursorStyle::OperationNotAllowed
                } else {
                    CursorStyle::PointingHand
                };
                button = button
                    .cursor(cursor)
                    .on_click(move |_, window, cx| press(window, cx));
            }
            button.style().refine(&self.style);
            let button = effect(button)
                .transform(Transform::new().scale(scale))
                .opacity(if self.disabled { 0.5 } else { 1. });
            div()
                .id(id)
                .relative()
                .flex()
                .flex_none()
                .child(button)
                // Speaks when the button wakes up and when a code is sent, never on each second.
                .child(pill::announcement(announcement))
        })
    }
}

/// The tint that fills the pill as the cooldown runs.
struct Charge {
    /// Which cooldown is running.
    cycle: Option<usize>,
    total: f32,
    /// The part of the time that is left, which reduced motion shows instead.
    left: f32,
    color: Hsla,
    reduce: bool,
}

impl Charge {
    fn element(self, window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
        let present = motion::presence_list(
            "charges",
            self.cycle.as_slice(),
            Transition::NONE,
            FADE,
            window,
            cx,
        );
        present
            .into_iter()
            .map(|item| {
                let charging = if self.reduce {
                    Transition::NONE
                } else {
                    Transition::tween(self.total, Ease::LINEAR)
                };
                let filled = window.with_id(("charge", item.key), |window| {
                    let filled = animated_from("filled", 0., 1., charging, window, cx);
                    if self.reduce && item.presence.open {
                        1. - (self.left * 100.).round() / 100.
                    } else {
                        filled
                    }
                });
                let pill = div().cover().rounded_full().bg(self.color);
                effect(pill)
                    .opacity(item.presence.progress)
                    // By hand, because a box would stop at whole device pixels.
                    .mask(
                        drawing(move |bounds, window, _| {
                            let height = bounds.size.height.into();
                            let right = f32::from(bounds.size.width) * filled;
                            SvgPath::builder()
                                .move_to(0., 0.)
                                .line_to(right, 0.)
                                .line_to(right, height)
                                .line_to(0., height)
                                .close()
                                .build()
                                .fill(Placement::at(bounds.origin, 1.), gpui::black(), window);
                        })
                        .size_full(),
                    )
                    .into_any_element()
            })
            .collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Glyph {
    Arrow,
    Spinner,
    Check,
}

/// Arrow, spinner and check trade places in one slot. The arrow stays from cooldown to ready, so
/// that it can wake up.
fn icon(phase: Phase, reduce: bool, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let glyph = match phase {
        Phase::Cooling | Phase::Ready => Glyph::Arrow,
        Phase::Sending => Glyph::Spinner,
        Phase::Sent => Glyph::Check,
    };
    let present = motion::presence_list("glyphs", &[glyph], motion::SPRING_SWAP, EXIT, window, cx);
    let glyphs = present.into_iter().map(|item| {
        let (id, icon, stroke) = match item.key {
            Glyph::Arrow => ("arrow", lucide::ROTATE_CW, 2.25),
            Glyph::Spinner => ("spinner", lucide::LOADER_CIRCLE, 2.25),
            Glyph::Check => ("check", lucide::CHECK, 2.75),
        };
        window.with_id(id, |window| {
            let open = item.presence.open;
            let cooling = phase == Phase::Cooling;
            let popping = item.key == Glyph::Check && !reduce;
            let swap = if reduce { FADE } else { motion::SPRING_SWAP };
            let go = |enter| if open { enter } else { EXIT };
            let shown = match open {
                false => 0.,
                true if item.key == Glyph::Arrow && cooling => 0.5,
                true => 1.,
            };
            let start = if item.initial { shown } else { 0. };
            let fade = go(if popping { FADE } else { swap.from_rest() });
            let opacity = animated_from("opacity", start, shown, fade, window, cx);
            let hidden = if popping { 0.3 } else { 0.5 };
            let start = if item.initial { 1. } else { hidden };
            let scale = if open { 1. } else { 0.5 };
            let spring = go(if popping { POP_SPRING } else { swap });
            let scale = animated_from("scale", start, scale, spring, window, cx);
            let scale = if reduce { 1. } else { scale };
            let degrees = match item.key {
                _ if reduce => 0.,
                Glyph::Arrow => {
                    let wake = if cooling {
                        Transition::NONE
                    } else {
                        WAKE_SPRING
                    };
                    let turn = if cooling { 0. } else { 360. };
                    animated("turn", turn, wake, window, cx)
                }
                Glyph::Spinner => {
                    let seconds = motion::elapsed("spin", (), None, window, cx);
                    seconds / SPIN_SECONDS * 360. % 360.
                }
                Glyph::Check => animated_from("turn", -45., 0., POP_SPRING, window, cx),
            };
            div().cover().child(
                effect(icon.size_4().stroke_width(stroke).rotate(degrees))
                    .transform(Transform::new().scale(scale))
                    .opacity(opacity.clamp(0., 1.)),
            )
        })
    });
    let glyphs: Vec<_> = glyphs.collect();
    div().relative().flex_none().size_4().children(glyphs)
}

/// The time beside the label, with the words after it, which grows in and out.
fn countdown(
    time: Option<(String, String)>,
    color: Hsla,
    reduce: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<impl IntoElement + use<>> {
    let present = motion::presence_list(
        "times",
        time.as_ref().map(|_| ()).as_slice(),
        RESIZE,
        RESIZE,
        window,
        cx,
    );
    let item = present.into_iter().next()?;
    Some(window.with_id("time", |window| {
        let open = item.presence.open;
        // While it leaves it still shows what it had.
        let last = window.use_keyed_state("last", cx, |_, _| Default::default());
        if let Some(time) = time {
            last.update(cx, |last, _| *last = time);
        }
        let (time, after) = last.read(cx).clone();
        let there = if open { 1. } else { 0. };
        let start = if item.initial { 1. } else { 0. };
        let transition = match open {
            _ if !reduce => RESIZE,
            true => FADE,
            false => EXIT,
        };
        let grown = animated_from("grown", start, there, transition, window, cx);
        let bounds = bounds_tracker("bounds", window, cx);
        let natural = bounds.get(cx).map_or(px(0.), |bounds| bounds.size.width);
        let content = div()
            .relative()
            .flex()
            .flex_none()
            .h_5()
            .items_center()
            .child(bounds.probe())
            .child(DigitSwap::new("digits", time).direction(DigitSwapDirection::Down))
            .when(!after.is_empty(), |this| {
                this.child(text(after).tabular().nowrap())
            });
        div()
            .flex()
            .flex_none()
            .overflow_hidden()
            .text_color(color)
            .opacity(grown)
            .when(grown < 1., |this| this.w(natural * grown))
            .child(content)
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Modifiers, TestAppContext, VisualTestContext};
    use std::cell::RefCell;

    type Log<T> = Rc<RefCell<Vec<T>>>;

    struct Stage(Box<dyn Fn() -> AnyElement>);

    impl gpui::Render for Stage {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            div().size_full().pt(px(100.)).child((self.0)())
        }
    }

    fn open(
        draw: impl Fn() -> AnyElement + 'static,
        cx: &mut TestAppContext,
    ) -> &mut VisualTestContext {
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Stage(Box::new(draw)));
        cx.update(|window, _| window.activate_window());
        frames(cx, 2);
        cx
    }

    /// Returns in how many of the frames something waited for the next one.
    fn frames(cx: &mut VisualTestContext, count: usize) -> usize {
        let mut busy = 0;
        for _ in 0..count {
            cx.executor().advance_clock(Duration::from_millis(16));
            busy += usize::from(cx.update(|window, cx| window.simulate_next_frame(cx)) > 0);
            cx.run_until_parked();
        }
        busy
    }

    #[gpui::test]
    fn it_cools_down_sends_and_recovers_from_a_failure(cx: &mut TestAppContext) {
        let heard: Log<&'static str> = Rc::default();
        let log = heard.clone();
        let draw = move || {
            let [sent, available] = [log.clone(), log.clone()];
            ResendButton::new("resend")
                .seconds(2)
                .on_resend(move |_, cx| {
                    let nth = sent.borrow().len();
                    sent.borrow_mut().push("sent");
                    let timer = cx.background_executor().timer(Duration::from_secs(1));
                    cx.background_spawn(async move {
                        timer.await;
                        if nth == 1 { Err("no signal") } else { Ok(()) }
                    })
                })
                .on_available(move |_, _| available.borrow_mut().push("available"))
                .into_any_element()
        };
        let cx = open(draw, cx);
        let click = |cx: &mut VisualTestContext| {
            cx.simulate_click(point(px(40.), px(120.)), Modifiers::default());
            cx.run_until_parked();
        };
        click(cx);
        frames(cx, 70);
        assert_eq!(heard.borrow().len(), 0);
        frames(cx, 70);
        assert_eq!(heard.take(), ["available"]);
        // Twice, of which only the first counts.
        heard.borrow_mut().push("");
        click(cx);
        click(cx);
        // It failed, and can be pressed again at once.
        frames(cx, 70);
        click(cx);
        assert_eq!(heard.take(), ["", "sent", "sent"]);
        // Sent after a second, held for 1.2, and cooled for 2.
        frames(cx, 260);
        assert_eq!(heard.take(), [""; 0]);
        frames(cx, 20);
        assert_eq!(heard.take(), ["available"]);
        frames(cx, 100);
        assert_eq!(frames(cx, 10), 0, "it rests");
    }

    #[test]
    fn time_is_minutes_and_seconds() {
        assert_eq!(format_time(0), "0:00");
        assert_eq!(format_time(65), "1:05");
        assert_eq!(format_time(3600), "60:00");
    }

    #[test]
    fn seconds_round_up_until_none_are_left() {
        assert_eq!(seconds_left(5., 0.), 5);
        assert_eq!(seconds_left(5., 0.2), 5);
        // What binary fractions add doesn't count as another second.
        assert_eq!(seconds_left(5.1 + 0.2, 4.3), 1);
        assert_eq!(seconds_left(5., 4.999), 1);
        assert_eq!(seconds_left(5., 5.), 0);
        assert_eq!(seconds_left(5., 9.), 0);
    }

    #[gpui::test]
    fn a_handle_lets_go_of_one_that_is_gone(cx: &mut TestAppContext) {
        let handle = ButtonHandle::default();
        let gone = Rc::new(std::cell::Cell::new(false));
        let (own, off) = (handle.clone(), gone.clone());
        let draw = move || {
            let button = ResendButton::new("button")
                .start_on_mount(false)
                .handle(&own);
            div()
                .children((!off.get()).then_some(button))
                .into_any_element()
        };
        let cx = open(draw, cx);
        assert!(handle.is_ready());
        gone.set(true);
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        frames(cx, 2);
        assert!(!handle.is_ready());
    }
}

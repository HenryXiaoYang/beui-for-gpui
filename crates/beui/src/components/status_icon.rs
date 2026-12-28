//! One icon for the state of some work.

use crate::{
    in_sight::in_sight,
    motion::SPRING_SWAP,
    palette,
    prelude::*,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::Role;

/// The state of some work, for a [`StatusIcon`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Status {
    /// A faint ring.
    #[default]
    Idle,
    /// A turning arc.
    Syncing,
    /// A check on green.
    Success,
    /// An exclamation mark on amber.
    Warning,
    /// A cross on red.
    Error,
}

impl Status {
    /// What assistive technology is told unless [`StatusIcon::aria_label`] says otherwise.
    pub fn label(self) -> &'static str {
        match self {
            Self::Idle => "Idle",
            Self::Syncing => "Syncing",
            Self::Success => "Done",
            Self::Warning => "Needs attention",
            Self::Error => "Failed",
        }
    }

    fn settled(self) -> bool {
        matches!(self, Self::Success | Self::Warning | Self::Error)
    }
}

/// Degrees per second at full spin.
const SPEED: f32 = 420.;
const SPIN_UP: Transition = Transition::tween(0.4, Ease::OUT);
/// The wheel coasts to rest over `COAST_S` seconds. This curve starts at twice its average speed,
/// so half the distance it would cover at full speed makes the hand-over seamless.
const COAST_S: f32 = 0.42;
const COAST_EASE: Ease = Ease(0.5, 1., 0.89, 1.);
/// How long the arc takes from short to long, or back.
const BREATH: f64 = 1.4;
const ARC_SHORT: f32 = 0.16;
const ARC_LONG: f32 = 0.62;
const OPEN: f32 = 0.3;
const OUT: Transition = Transition::tween(0.14, Ease::OUT);
/// The longest step the wheel takes in one frame.
const MAX_FRAME: f32 = 0.05;

/// An icon that morphs from one [`Status`] to the next. While syncing an arc turns and breathes.
/// When the work settles the arc sweeps on from where it is to close the ring, which fills with
/// the result's color as a check, exclamation mark or cross draws in.
///
/// ```
/// # use beui::{prelude::*, status_icon::{Status, StatusIcon}};
/// StatusIcon::new("sync", Status::Syncing).size(24.);
/// ```
#[derive(IntoElement)]
pub struct StatusIcon {
    id: ElementId,
    status: Status,
    size: f32,
    decorative: bool,
    label: Option<SharedString>,
    style: StyleRefinement,
}

impl StatusIcon {
    /// `id` is unique among its siblings, and stays the same when the status changes: that is what
    /// the icon morphs by. It shows at once in its first status.
    pub fn new(id: impl Into<ElementId>, status: Status) -> Self {
        Self {
            id: id.into(),
            status,
            size: 20.,
            decorative: false,
            label: None,
            style: StyleRefinement::default(),
        }
    }

    /// Width and height in pixels, 20 by default.
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = f32::from(size.into());
        self
    }

    /// Hides the icon from assistive technology, for when text next to it says the same.
    pub fn decorative(mut self, decorative: bool) -> Self {
        self.decorative = decorative;
        self
    }

    /// Replaces [`Status::label`], such as with a translation.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl Styled for StatusIcon {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Idle,
    Syncing,
    Settled,
}

/// The turning arc. Every change starts from where it is and how fast it really turns.
struct Wheel {
    phase: Phase,
    /// When the phase began, on the app's clock.
    since: f64,
    last: f64,
    /// Degrees.
    angle: f32,
    /// Degrees per second.
    speed: f32,
    /// Speed as it started to spin up, or the angle as it started to coast.
    from: f32,
    /// How far the coast goes.
    coast: f32,
    length: f32,
    /// The length as the phase began.
    length_from: f32,
    /// Whether it is still in the phase that it began with.
    fresh: bool,
    /// When it started breathing.
    breathing: Option<f64>,
}

impl Wheel {
    fn new(phase: Phase, now: f64) -> Self {
        let length = if phase == Phase::Settled {
            1.
        } else {
            ARC_SHORT
        };
        Self {
            phase,
            since: now,
            last: now,
            angle: 0.,
            speed: 0.,
            from: 0.,
            coast: 0.,
            length,
            length_from: length,
            fresh: true,
            breathing: (phase == Phase::Syncing).then_some(now),
        }
    }

    /// Advances to `now`. Returns whether there is more to come.
    fn step(&mut self, phase: Phase, now: f64) -> bool {
        let moving = self.advance(now);
        if phase == self.phase {
            return moving;
        }
        let spinning = std::mem::replace(&mut self.phase, phase) == Phase::Syncing;
        self.since = now;
        self.length_from = self.length;
        self.breathing = None;
        self.fresh = false;
        if phase == Phase::Syncing {
            self.from = self.speed;
            // An arc that is short already doesn't have to open first.
            self.breathing = (self.length == ARC_SHORT).then_some(now);
        } else {
            self.from = self.angle;
            // Only a wheel that was driven coasts. One that coasts already stops where it is,
            // which its closed ring hides.
            self.coast = if spinning {
                self.speed * COAST_S / 2.
            } else {
                0.
            };
        }
        true
    }

    fn advance(&mut self, now: f64) -> bool {
        let t = (now - self.since) as f32;
        let frame = (now - self.last) as f32;
        self.last = now;
        if self.phase == Phase::Syncing {
            let Transition::Tween { duration, ease, .. } = SPIN_UP else {
                return true;
            };
            let before = self.speed;
            self.speed = self.from + (SPEED - self.from) * ease.at(t / duration);
            // beUI turns the wheel before it speeds it up, except the first time.
            let speed = if self.fresh { self.speed } else { before };
            // Not beyond a turn, or it gets too large to be exact.
            self.angle = (self.angle + speed * frame.min(MAX_FRAME)) % 360.;
            if self.breathing.is_none() && t >= OPEN {
                self.breathing = Some(now);
            }
            self.length = match self.breathing {
                Some(since) => {
                    let breaths = ((now - since) / BREATH % 2.) as f32;
                    let t = if breaths > 1. { 2. - breaths } else { breaths };
                    ARC_SHORT + (ARC_LONG - ARC_SHORT) * Ease::IN_OUT.at(t)
                }
                None => self.length_from + (ARC_SHORT - self.length_from) * Ease::OUT.at(t / OPEN),
            };
            return true;
        }
        let angle = self.from + self.coast * COAST_EASE.at(t / COAST_S);
        if frame > 0. {
            self.speed = (angle - self.angle) / frame;
        }
        self.angle = angle;
        t < COAST_S
    }
}

const CHECK: &str = "M7.8 12.3l2.8 2.8 5.6-5.8";
const EXCLAMATION: &str = "M12 7.4v5.2";
const DOT: &str = "M12 16.3v.01";
const CROSS: &str = "M9.2 9.2l5.6 5.6M14.8 9.2l-5.6 5.6";
/// Clockwise from the top.
const RING: &str = "M12 2.5a9.5 9.5 0 0 1 0 19a9.5 9.5 0 0 1 0-19";

/// How far a mark is drawn, and its opacity.
fn mark(
    id: &'static str,
    shown: bool,
    reduced: bool,
    window: &mut Window,
    cx: &mut App,
) -> [f32; 2] {
    let target = if shown { 1. } else { 0. };
    let transition = if reduced {
        Transition::tween(0.12, Ease::CSS_OUT)
    } else if shown {
        Transition::tween(0.24, Ease::OUT).delay(0.18)
    } else {
        OUT
    };
    let drawn = if reduced { 1. } else { target };
    animated(id, [drawn, target], transition, window, cx)
}

impl RenderOnce for StatusIcon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            status,
            size,
            decorative,
            label,
            style,
        } = self;
        let muted = cx.theme().muted_foreground;
        let foreground = cx.theme().foreground;
        let reduced = motion::reduced_motion(cx);
        let settled = status.settled();
        let mut root = div()
            .id(id.clone())
            .flex_none()
            .size(px(size))
            .when(!decorative, |this| {
                let label = label.unwrap_or_else(|| status.label().into());
                this.role(Role::Image).aria_label(label)
            });
        root.style().refine(&style);
        window.with_id(id, |window| {
            let phase = match status {
                Status::Idle => Phase::Idle,
                Status::Syncing => Phase::Syncing,
                _ => Phase::Settled,
            };
            let now = motion::now(cx);
            let wheel = window.use_keyed_state("wheel", cx, |_, _| Wheel::new(phase, now));
            let (angle, open, moving) = wheel.update(cx, |wheel, _| {
                if reduced {
                    let last = wheel.length;
                    *wheel = Wheel::new(phase, now);
                    wheel.length = match phase {
                        Phase::Idle => last,
                        Phase::Syncing => 0.3,
                        Phase::Settled => 1.,
                    };
                    return (0., wheel.length, false);
                }
                let moving = wheel.step(phase, now);
                (wheel.angle, wheel.length, moving)
            });
            let endless = moving && phase == Phase::Syncing;
            if moving && !endless {
                window.request_animation_frame();
            }
            // The close is a spring, which starts from the length the arc had.
            let close = Transition::spring_for(0.5, 0.);
            let length = if settled && !reduced {
                animated_from("length", open, 1., close, window, cx)
            } else {
                animated("length", open, Transition::NONE, window, cx)
            };
            wheel.update(cx, |wheel, _| wheel.length = length);

            let color: Hsla = match status {
                Status::Idle => alpha(muted, 0.45),
                Status::Syncing => foreground,
                Status::Success => palette::EMERALD_500.into(),
                Status::Warning => palette::AMBER_500.into(),
                Status::Error => palette::ROSE_500.into(),
            };
            let fade = Transition::css(0.2, Ease::TAILWIND);
            let color = animated("color", color, fade, window, cx);
            let color = style.text.color.unwrap_or(color);

            let target = |shown| if shown { 1. } else { 0. };
            let arc = target(status != Status::Idle);
            let arc = animated("arc", arc, OUT, window, cx);
            let ring = 0.9 * target(status == Status::Idle);
            let ring = animated("ring", ring, OUT, window, cx);
            let filling = match (settled, reduced) {
                (true, true) => Transition::tween(0.15, Ease::CSS_OUT),
                (true, false) => SPRING_SWAP.delay(0.1),
                (false, _) => OUT,
            };
            let fill = animated("fill", target(settled), filling, window, cx);
            let scale = if settled || reduced { 1. } else { 0.6 };
            let scale = animated("scale", scale, filling, window, cx);
            let check = mark("check", status == Status::Success, reduced, window, cx);
            let exclamation = mark(
                "exclamation",
                status == Status::Warning,
                reduced,
                window,
                cx,
            );
            let cross = mark("cross", status == Status::Error, reduced, window, cx);

            root.child(in_sight(
                endless,
                drawing(move |bounds, window, _| {
                    let at = Placement::fit(bounds, 24., 24.);
                    let circle = SvgPath::parse(RING);
                    if arc > 0. {
                        let stroke = Stroke::round(2.).trim(0., length);
                        circle.stroke(stroke, at.rotated(angle), alpha(color, arc), window);
                    }
                    if ring > 0. {
                        circle.stroke(Stroke::new(2.), at, alpha(color, ring), window);
                    }
                    if fill > 0. {
                        let r = 10.5 * scale;
                        let disc = SvgPath::builder()
                            .move_to(12., 12. - r)
                            .arc_to(r, r, false, true, [12., 12. + r])
                            .arc_to(r, r, false, true, [12., 12. - r])
                            .close()
                            .build();
                        disc.fill(at, alpha(color, fill.min(1.)), window);
                    }
                    // A dash pattern starts over on every stroke, and its lengths are parts of
                    // the whole path, so both strokes of the cross are done halfway.
                    let marks = [
                        (CHECK, 2.2, 1., check),
                        (EXCLAMATION, 2.2, 1., exclamation),
                        (DOT, 2.6, 1., exclamation),
                        (CROSS, 2.2, 2., cross),
                    ];
                    for (path, width, strokes, [drawn, opacity]) in marks {
                        if opacity > 0. {
                            let stroke = Stroke::round(width).trim(0., drawn * strokes);
                            let white = alpha(gpui::white(), opacity);
                            SvgPath::parse(path).stroke(stroke, at, white, window);
                        }
                    }
                })
                .size_full(),
            ))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn it_turns_only_while_in_sight(cx: &mut gpui::TestAppContext) {
        for (top, moving) in [(0., 10), (900., 0)] {
            let page = move |_: &App| {
                let icon = StatusIcon::new("icon", Status::Syncing);
                div().pt(px(top)).child(icon).into_any_element()
            };
            let cx = crate::testing::stage(page, cx);
            assert_eq!(crate::testing::frames(cx, 10), moving);
        }
    }

    const FRAME: f64 = 1. / 60.;

    fn run(wheel: &mut Wheel, phase: Phase, from: f64, frames: usize) -> f64 {
        let times = (0..=frames).map(|i| from + i as f64 * FRAME);
        times.fold(from, |_, now| {
            wheel.step(phase, now);
            now
        })
    }

    #[test]
    fn the_wheel_never_jolts() {
        let mut wheel = Wheel::new(Phase::Idle, 0.);
        let mut last = wheel.angle;
        let mut speed = 0.;
        let phases = [Phase::Syncing, Phase::Settled, Phase::Syncing, Phase::Idle];
        for i in 1..240 {
            wheel.step(phases[i / 60], i as f64 * FRAME);
            // One that turned back would be almost a whole turn ahead.
            let now = (wheel.angle - last).rem_euclid(360.) / FRAME as f32;
            assert!((now - speed).abs() < 130., "from {speed} to {now} at {i}");
            (last, speed) = (wheel.angle, now);
        }
    }

    #[test]
    fn it_turns_and_breathes_in_every_frame_after_days() {
        let mut wheel = Wheel::new(Phase::Syncing, 0.);
        run(&mut wheel, Phase::Syncing, 0., 60);
        assert!(wheel.angle < 360.);
        let now = 4. * 24. * 3600.;
        wheel.step(Phase::Syncing, now);
        for i in 1..=20 {
            let before = wheel.length;
            wheel.step(Phase::Syncing, now + i as f64 * FRAME);
            assert_ne!(wheel.length, before, "{i}");
        }
    }

    #[test]
    fn it_coasts_to_rest() {
        let mut wheel = Wheel::new(Phase::Syncing, 0.);
        let now = run(&mut wheel, Phase::Syncing, 0., 60);
        assert_eq!(wheel.speed, SPEED);
        let angle = wheel.angle;
        run(&mut wheel, Phase::Settled, now, 30);
        assert!((wheel.angle - angle - SPEED * COAST_S / 2.).abs() < 0.01);
        assert_eq!(wheel.speed, 0.);
        assert!(!wheel.step(Phase::Settled, now + 1.));
    }

    #[test]
    fn a_closed_ring_opens_before_it_breathes() {
        let mut wheel = Wheel::new(Phase::Settled, 0.);
        let now = run(&mut wheel, Phase::Syncing, 0., 19);
        assert!((wheel.length - ARC_SHORT).abs() < 1e-3);
        run(&mut wheel, Phase::Syncing, now, 84);
        assert!((wheel.length - ARC_LONG).abs() < 0.01);
    }
}

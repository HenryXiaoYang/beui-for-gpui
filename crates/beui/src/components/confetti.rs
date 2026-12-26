//! Confetti.

use crate::{
    env,
    interaction::BoundsTracker,
    prelude::*,
    vector::{Placement, SvgPath, drawing},
};
use gpui::{Global, Point, Size, Task, WeakEntity, WindowId, anchored, deferred};
use std::{
    f32::consts::TAU,
    future::poll_fn,
    task::{Poll, Waker},
};

/// Confetti for success moments. [`throw`](Self::throw) it from any handler, as often as you like.
///
/// It is drawn by the window's [`confetti_layer`], which you add to your root view once. With
/// reduced motion nothing is thrown.
///
/// ```
/// # use beui::{confetti::Confetti, prelude::*};
/// div().id("done").on_click(|event, window, cx| {
///     Confetti::new()
///         .origin(event.position())
///         .throw(window, cx)
///         .detach();
/// });
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Confetti {
    origin: Option<Point<Pixels>>,
    count: usize,
    colors: Vec<Hsla>,
    angle: f32,
    spread: f32,
    power: f32,
}

impl Default for Confetti {
    fn default() -> Self {
        Self::new()
    }
}

/// Paper physics, per frame at 60 frames a second. Strong air drag turns the launch into a quick
/// pop that slows at once, and with gravity it caps the fall at a gentle speed.
const GRAVITY: f32 = 0.22;
const DRAG: f32 = 0.94;
/// Launch speed in pixels a frame.
const SPEED_MIN: f32 = 11.;
const SPEED_RANGE: f32 = 9.;
/// Pieces leave over this many seconds, so that the burst blooms.
const STAGGER: f32 = 0.07;
const FADE: f32 = 0.6;
const ACCENTS: [u32; 5] = [0xf97316, 0xfacc15, 0x22c55e, 0x38bdf8, 0xf43f5e];

impl Confetti {
    /// 80 pieces thrown upwards from the centre of the window. Nothing happens until
    /// [`throw`](Self::throw).
    pub fn new() -> Self {
        Self {
            origin: None,
            count: 80,
            colors: Vec::new(),
            angle: 90.,
            spread: 70.,
            power: 1.,
        }
    }

    /// Where the burst starts, in window coordinates. The centre of the window by default.
    pub fn origin(mut self, origin: Point<Pixels>) -> Self {
        self.origin = Some(origin);
        self
    }

    /// Starts the burst from the centre of an element.
    pub fn from_element(mut self, element: &BoundsTracker, cx: &App) -> Self {
        self.origin = element.get(cx).map(|bounds| bounds.center());
        self
    }

    /// How many pieces to throw, 80 by default.
    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    /// The pieces' colors, in turn. The theme's primary color and five accents by default.
    pub fn colors(mut self, colors: impl IntoIterator<Item = impl Into<Hsla>>) -> Self {
        self.colors = colors.into_iter().map(Into::into).collect();
        self
    }

    /// Where to throw in degrees: 90, the default, is straight up and 0 is right.
    pub fn angle(mut self, degrees: f32) -> Self {
        self.angle = degrees;
        self
    }

    /// How wide the throw fans out around its angle, 70 degrees by default.
    pub fn spread(mut self, degrees: f32) -> Self {
        self.spread = degrees;
        self
    }

    /// Multiplies the launch speed: 0.5 is a small pop, 1.5 a big one.
    pub fn power(mut self, power: f32) -> Self {
        self.power = power;
        self
    }

    /// Throws a burst. The task is done when the last piece in the window has gone; dropping it
    /// doesn't stop the burst. Does nothing in a window without a [`confetti_layer`].
    pub fn throw(self, window: &mut Window, cx: &mut App) -> Task<()> {
        if motion::reduced_motion(cx) {
            return Task::ready(());
        }
        let id = window.window_handle().window_id();
        let Some(air) = layer_of(id, cx).and_then(|air| air.upgrade()) else {
            #[cfg(debug_assertions)]
            eprintln!("beui: confetti needs a confetti_layer() in the window's root view");
            return Task::ready(());
        };
        let start = self.origin.unwrap_or_else(|| {
            let size = window.viewport_size();
            point(size.width / 2., size.height / 2.)
        });
        let colors = if self.colors.is_empty() {
            let accents = ACCENTS.map(|color| rgb(color).into());
            [cx.theme().primary].into_iter().chain(accents).collect()
        } else {
            self.colors.clone()
        };
        let now = motion::now(cx);
        let start = [start.x, start.y].map(f32::from);
        let pieces: Vec<_> = (0..self.count)
            .map(|index| {
                let color = colors[index % colors.len()];
                self.piece(start, color, now, || env::random(cx))
            })
            .collect();
        air.update(cx, |air, cx| {
            if air.pieces.is_empty() {
                air.last = now;
            }
            air.pieces.extend(pieces);
            cx.notify();
        });
        let air = air.downgrade();
        cx.spawn(async move |cx| {
            poll_fn(|task| {
                let flying = air.update(cx, |air, _| {
                    let flying = !air.pieces.is_empty();
                    if flying {
                        air.waiting.push(task.waker().clone());
                    }
                    flying
                });
                // An error means that the layer is gone, and the pieces with it.
                if flying.unwrap_or(false) {
                    Poll::Pending
                } else {
                    Poll::Ready(())
                }
            })
            .await;
        })
    }

    /// Draws its chances in the same order as beUI.
    fn piece(
        &self,
        [x, y]: [f32; 2],
        color: Hsla,
        now: f64,
        mut random: impl FnMut() -> f32,
    ) -> Piece {
        let direction = (self.angle + (random() - 0.5) * self.spread).to_radians();
        let speed = (SPEED_MIN + random() * SPEED_RANGE) * self.power;
        let width = 5. + random() * 5.;
        Piece {
            // A few pixels of scatter, so that they don't all leave from one.
            x: x + (random() - 0.5) * 8.,
            y: y + (random() - 0.5) * 8.,
            vx: direction.cos() * speed,
            vy: -direction.sin() * speed,
            rotation: random() * TAU,
            spin: (random() - 0.5) * 0.24,
            flip: random() * TAU / 2.,
            flip_speed: 0.06 + random() * 0.1,
            sway: random() * TAU,
            sway_speed: 0.05 + random() * 0.06,
            sway_width: 0.4 + random() * 0.7,
            width,
            height: width * (1.4 + random() * 0.6),
            round: random() < 0.25,
            color,
            born: now + f64::from(random() * STAGGER),
            life: 2.4 + random(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Piece {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    /// Radians.
    rotation: f32,
    spin: f32,
    flip: f32,
    flip_speed: f32,
    sway: f32,
    sway_speed: f32,
    sway_width: f32,
    width: f32,
    height: f32,
    round: bool,
    color: Hsla,
    /// When it leaves, on the app's clock.
    born: f64,
    life: f32,
}

impl Piece {
    /// Moves it by `step` frames. `false` once it is gone.
    fn fly(&mut self, now: f64, step: f32, bottom: f32) -> bool {
        let age = (now - self.born) as f32;
        if age < 0. {
            return true;
        }
        if age > self.life || self.y > bottom + 40. {
            return false;
        }
        let drag = DRAG.powf(step);
        self.vx *= drag;
        self.vy = self.vy * drag + GRAVITY * step;
        // Paper sways from side to side as it falls.
        self.sway += self.sway_speed * step;
        self.x += (self.vx + self.sway.sin() * self.sway_width) * step;
        self.y += self.vy * step;
        self.rotation += self.spin * step;
        self.flip += self.flip_speed * step;
        true
    }

    fn paint(&self, now: f64, window: &mut Window) {
        let age = (now - self.born) as f32;
        let opacity = ((self.life - age) / FADE).clamp(0., 1.);
        if age < 0. || opacity <= 0. {
            return;
        }
        // Turning about one axis, it narrows to an edge and back, which reads as tumbling.
        let (across, along) = (self.width / 2., self.flip.cos());
        let path = if self.round {
            let along = across * along.abs();
            SvgPath::builder()
                .move_to(-across, 0.)
                .arc_to(across, along, false, true, [across, 0.])
                .arc_to(across, along, false, true, [-across, 0.])
        } else {
            let along = self.height / 2. * along;
            SvgPath::builder()
                .move_to(-across, -along)
                .line_to(across, -along)
                .line_to(across, along)
                .line_to(-across, along)
        };
        let at = Placement::at(point(px(self.x), px(self.y)), 1.);
        path.close().build().fill(
            at.rotated(self.rotation.to_degrees()),
            alpha(self.color, opacity),
            window,
        );
    }
}

/// The pieces in the air over one window.
struct Air {
    pieces: Vec<Piece>,
    /// When they last moved.
    last: f64,
    /// What to wake once they are all gone.
    waiting: Vec<Waker>,
}

impl Drop for Air {
    fn drop(&mut self) {
        self.settle();
    }
}

impl Air {
    fn settle(&mut self) {
        for waker in self.waiting.drain(..) {
            waker.wake();
        }
    }

    fn tick(&mut self, now: f64, size: Size<Pixels>) {
        // After a stall they go on slowly rather than leap.
        let step = (((now - self.last) * 60.) as f32).clamp(0., 3.);
        self.last = self.last.max(now);
        let bottom = f32::from(size.height);
        self.pieces.retain_mut(|piece| piece.fly(now, step, bottom));
        if self.pieces.is_empty() {
            self.settle();
        }
    }
}

/// Every window's layer.
#[derive(Default)]
struct Layers(Vec<(WindowId, WeakEntity<Air>)>);

impl Global for Layers {}

fn layer_of(window: WindowId, cx: &mut App) -> Option<WeakEntity<Air>> {
    let layers = &mut cx.default_global::<Layers>().0;
    layers.retain(|(_, air)| air.upgrade().is_some());
    let of = layers.iter().find(|(id, _)| *id == window);
    of.map(|(_, air)| air.clone())
}

/// Draws the confetti thrown in its window, over everything else. Add one anywhere in the root
/// view. It takes no space and no input, and costs nothing while no piece is in the air.
pub fn confetti_layer() -> ConfettiLayer {
    ConfettiLayer(())
}

/// The element that [`confetti_layer`] returns.
#[derive(IntoElement)]
pub struct ConfettiLayer(());

impl RenderOnce for ConfettiLayer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let air = window.use_keyed_state("confetti-layer", cx, |window, cx| {
            let (id, this) = (window.window_handle().window_id(), cx.weak_entity());
            cx.default_global::<Layers>().0.push((id, this));
            Air {
                pieces: Vec::new(),
                last: 0.,
                waiting: Vec::new(),
            }
        });
        let (now, size) = (motion::now(cx), window.viewport_size());
        let flying = air.update(cx, |air, _| {
            air.tick(now, size);
            !air.pieces.is_empty()
        });
        div().absolute().when(flying, |this| {
            window.request_animation_frame();
            let canvas = drawing(move |_, window, cx| {
                for piece in &air.read(cx).pieces {
                    piece.paint(now, window);
                }
            });
            let canvas = canvas.w(size.width).h(size.height);
            let over = anchored().position(Point::default()).child(canvas);
            this.child(deferred(over).with_priority(250))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Render, TestAppContext, VisualTestContext};
    use std::time::Duration;

    struct Stage(bool);

    impl Render for Stage {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .when(self.0, |this| this.child(confetti_layer()))
        }
    }

    fn frame(cx: &mut VisualTestContext) {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }

    #[gpui::test]
    fn the_task_ends_with_the_last_piece(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Stage(true));
        let burst = cx.update(|window, cx| Confetti::new().throw(window, cx));
        let mut seconds = 0.;
        while !burst.is_ready() {
            assert!(seconds < 3.6, "it never ends");
            frame(cx);
            seconds += 0.016;
        }
        assert!(seconds > 1., "it ended after {seconds}s");
    }

    #[gpui::test]
    fn the_task_ends_when_the_layer_goes(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (stage, cx) = cx.add_window_view(|_, _| Stage(true));
        let bursts = [1, 200]
            .map(|count| cx.update(|window, cx| Confetti::new().count(count).throw(window, cx)));
        frame(cx);
        assert!(bursts.iter().all(|burst| !burst.is_ready()));
        stage.update(cx, |stage, cx| {
            stage.0 = false;
            cx.notify();
        });
        frame(cx);
        frame(cx);
        assert!(bursts.iter().all(|burst| burst.is_ready()));
    }

    #[gpui::test]
    fn no_pieces_and_reduced_motion_end_at_once(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Stage(true));
        let none = cx.update(|window, cx| Confetti::new().count(0).throw(window, cx));
        cx.run_until_parked();
        assert!(none.is_ready());
        cx.update(|_, cx| cx.set_reduce_motion(true));
        assert!(
            cx.update(|window, cx| Confetti::new().throw(window, cx))
                .is_ready()
        );
    }

    #[gpui::test]
    fn nothing_happens_without_a_layer(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Stage(false));
        assert!(
            cx.update(|window, cx| Confetti::new().throw(window, cx))
                .is_ready()
        );
    }

    #[test]
    fn pieces_wait_fly_up_and_fall() {
        let mut piece = Confetti::new().piece([100., 100.], gpui::red(), 0., || 0.5);
        assert!(piece.fly(0.01, 1., 500.));
        assert_eq!(piece.y, 100., "it has not left yet");
        assert!(piece.fly(0.05, 1., 500.));
        assert!(piece.y < 100.);
        for frame in 0..120 {
            assert!(piece.fly(0.05 + f64::from(frame) / 60., 1., 500.));
        }
        // The speed at which drag and gravity balance.
        assert!(
            (piece.vy - GRAVITY / (1. - DRAG)).abs() < 0.05,
            "{}",
            piece.vy
        );
        assert!(!piece.fly(3., 1., 500.));
    }
}

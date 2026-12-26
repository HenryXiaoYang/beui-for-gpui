//! Content that scrolls past without end.

use crate::{Transform, prelude::*};
use gpui::{linear_color_stop, linear_gradient, relative};
use std::time::Duration;

/// Which way a [`Marquee`]'s content moves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum MarqueeDirection {
    #[default]
    Left,
    Right,
    Up,
    Down,
}

impl MarqueeDirection {
    fn vertical(self) -> bool {
        matches!(self, Self::Up | Self::Down)
    }

    fn reversed(self) -> bool {
        matches!(self, Self::Right | Self::Down)
    }
}

type RenderItem = Box<dyn Fn(usize, &mut Window, &mut App) -> AnyElement>;

/// Items that scroll by in an endless loop and wait while the pointer is over them. With reduced
/// motion they stand still, and the row can be scrolled by hand.
///
/// While it moves, every frame draws the window again. Scrolled out of sight or in a covered window
/// it draws nothing.
///
/// ```
/// # use beui::{marquee::Marquee, prelude::*};
/// const CITIES: [&str; 3] = ["Oslo", "Kyoto", "Lima"];
/// Marquee::new("cities").items(CITIES.len(), |index, _, _| text(CITIES[index]).nowrap());
/// ```
#[derive(IntoElement)]
pub struct Marquee {
    id: ElementId,
    count: usize,
    render: Option<RenderItem>,
    direction: MarqueeDirection,
    speed: f32,
    pause_on_hover: bool,
    gap: f32,
    fade: bool,
    style: StyleRefinement,
}

impl Marquee {
    /// An empty strip that moves to the left. `id` is unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            count: 0,
            render: None,
            direction: MarqueeDirection::default(),
            speed: 30.,
            pause_on_hover: true,
            gap: 16.,
            fade: true,
            style: StyleRefinement::default(),
        }
    }

    /// The items by their index. Each is made twice, since a second copy closes the loop. That one
    /// can be clicked too, unlike beUI's, but assistive technology only sees the first. Tab stops
    /// at both. The items should be wider together than the marquee, or a hole goes round with them.
    pub fn items<E: IntoElement>(
        mut self,
        count: usize,
        render: impl Fn(usize, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.count = count;
        self.render = Some(Box::new(move |index, window, cx| {
            render(index, window, cx).into_any_element()
        }));
        self
    }

    /// Which way the items move, [`MarqueeDirection::Left`] by default. `Up` and `Down` stack them,
    /// and need a height to scroll in.
    pub fn direction(mut self, direction: MarqueeDirection) -> Self {
        self.direction = direction;
        self
    }

    /// How long a full loop takes: 30 seconds by default. It stands still with zero.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.speed = duration.as_secs_f32();
        self
    }

    /// Whether it waits while the pointer is over it. On by default.
    pub fn pause_on_hover(mut self, pause: bool) -> Self {
        self.pause_on_hover = pause;
        self
    }

    /// Pixels between items. 16 by default.
    pub fn gap(mut self, gap: impl Into<Pixels>) -> Self {
        self.gap = f32::from(gap.into());
        self
    }

    /// Whether the content fades out towards both ends. On by default.
    pub fn fade(mut self, fade: bool) -> Self {
        self.fade = fade;
        self
    }
}

impl Styled for Marquee {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// A clock that can be stopped.
#[derive(Clone, Copy, Default)]
struct Clock {
    /// Seconds it ran before it was last stopped.
    passed: f64,
    since: Option<f64>,
}

impl Clock {
    fn read(&mut self, running: bool, now: f64) -> f64 {
        match (self.since, running) {
            (Some(since), false) => {
                self.passed += now - since;
                self.since = None;
            }
            (None, true) => self.since = Some(now),
            _ => {}
        }
        self.passed + self.since.map_or(0., |since| now - since)
    }
}

impl RenderOnce for Marquee {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let vertical = self.direction.vertical();
            let still = motion::reduced_motion(cx);
            let pointer = pointer("pointer", window, cx);
            let moves = !still && self.speed > 0. && self.count > 0;
            let running = moves && !(self.pause_on_hover && pointer.hovered);
            let clock = window.use_keyed_state("clock", cx, |_, _| Clock::default());
            let now = motion::now(cx);
            let passed = clock.update(cx, |clock, _| clock.read(running, now));
            let sight = gpui::canvas(
                move |bounds, window, _| {
                    let seen = !bounds.intersect(&window.content_mask().bounds).is_empty();
                    if running && seen {
                        window.request_animation_frame();
                    }
                },
                |_, _, _, _| {},
            );

            // Only the length, as a `bounds_tracker` would ask for a frame each time the track moves.
            let measured = window.use_keyed_state("track", cx, |_, _| px(0.));
            let offset = if !moves {
                0.
            } else {
                let progress = (passed / f64::from(self.speed)).fract() as f32;
                let length = f32::from(*measured.read(cx)) + self.gap;
                let progress = if self.direction.reversed() {
                    1. - progress
                } else {
                    progress
                };
                -progress * length
            };
            // Whole pixels move the layout, so that clicks land, and the rest moves the picture,
            // so that it glides.
            let scale = window.scale_factor();
            let whole = (offset * scale).floor() / scale;
            let rest = offset - whole;

            let gap = px(self.gap);
            let track = |copy: usize, window: &mut Window, cx: &mut App| {
                window.with_id(copy, |window| {
                    let items = self.render.iter().flat_map(|render| {
                        (0..self.count)
                            .map(|index| window.with_id(index, |window| render(index, window, cx)))
                            .collect::<Vec<_>>()
                    });
                    // The ids keep apart what is in both copies.
                    let items = items.enumerate();
                    div()
                        .id(copy)
                        .relative()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(gap)
                        .when(vertical, |this| this.flex_col())
                        .children(items.map(|(at, item)| div().id(at).flex_none().child(item)))
                })
            };
            let measure = move |bounds: gpui::Bounds<Pixels>, window: &mut Window, cx: &mut App| {
                let length = if vertical {
                    bounds.size.height
                } else {
                    bounds.size.width
                };
                if *measured.read(cx) != length {
                    measured.update(cx, |measured, _| *measured = length);
                    window.request_animation_frame();
                }
            };
            let first = track(0, window, cx)
                .child(gpui::canvas(measure, |_, _, _, _| {}).cover())
                .map(|this| {
                    if vertical {
                        this.mt(px(whole))
                    } else {
                        this.ml(px(whole))
                    }
                });
            let second = (!still).then(|| {
                track(1, window, cx)
                    .role(gpui::Role::Group)
                    .aria(|node| node.set_hidden())
            });
            let tracks = div()
                .flex()
                .flex_none()
                .gap(gap)
                .when(vertical, |this| this.flex_col().w_full())
                .child(first)
                .children(second);
            let shift = if vertical { (0., rest) } else { (rest, 0.) };
            let tracks = effect(tracks).transform(Transform::new().translate(shift.0, shift.1));

            let mut root = div().id(id).relative().flex().map(|this| match vertical {
                true if still => this.flex_col().overflow_x_hidden().overflow_y_scroll(),
                false if still => this.overflow_y_hidden().overflow_x_scroll(),
                true => this.flex_col().overflow_hidden(),
                false => this.overflow_hidden(),
            });
            root.style().refine(&self.style);
            let root = effect(pointer.track(root).child(sight.cover()).child(tracks));
            if self.fade {
                root.mask(fade(vertical))
            } else {
                root
            }
        })
    }
}

/// Opaque in the middle and transparent at both ends.
fn fade(vertical: bool) -> impl IntoElement {
    let end = |from: f32| {
        let stop = |alpha: f32, at: f32| linear_color_stop(gpui::black().opacity(alpha), at);
        let gradient = linear_gradient(
            if vertical { 180. } else { 90. },
            stop(from, 0.),
            stop(1. - from, 1.),
        );
        let length = relative(0.12);
        div().flex_none().bg(gradient).map(|this| {
            if vertical {
                this.w_full().h(length)
            } else {
                this.h_full().w(length)
            }
        })
    };
    div()
        .size_full()
        .flex()
        .when(vertical, |this| this.flex_col())
        .child(end(0.))
        .child(div().flex_1().bg(gpui::black()))
        .child(end(1.))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Render, TestAppContext, VisualTestContext};
    use std::{cell::Cell, rc::Rc, time::Duration};

    #[test]
    fn a_stopped_clock_goes_on_where_it_was() {
        let mut clock = Clock::default();
        assert_eq!(clock.read(true, 10.), 0.);
        assert_eq!(clock.read(true, 12.), 2.);
        assert_eq!(clock.read(false, 13.), 3.);
        assert_eq!(clock.read(false, 20.), 3.);
        assert_eq!(clock.read(true, 21.), 3.);
        assert_eq!(clock.read(true, 22.), 4.);
    }

    struct Page(Rc<dyn Fn() -> AnyElement>);

    impl Render for Page {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let page = div().size_full().child((self.0)());
            crate::interaction::browser_focus(page, window, cx)
        }
    }

    fn stage(
        cx: &mut TestAppContext,
        draw: impl Fn() -> AnyElement + 'static,
    ) -> &mut VisualTestContext {
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(move |_, _| Page(Rc::new(draw)));
        cx.simulate_resize(size(px(400.), px(400.)));
        cx.update(|window, _| window.activate_window());
        frames(cx, 2);
        // It starts in the corner, where the marquee would wait for it to go.
        cx.simulate_mouse_move(point(px(9.), px(390.)), None, gpui::Modifiers::default());
        frames(cx, 1);
        cx
    }

    /// Lets frames of 16ms pass, and says how many asked for another one.
    fn frames(cx: &mut VisualTestContext, count: usize) -> usize {
        (0..count)
            .filter(|_| {
                cx.executor().advance_clock(Duration::from_millis(16));
                let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
                cx.run_until_parked();
                asked > 0
            })
            .count()
    }

    fn marquee(top: f32, picked: &Rc<Cell<usize>>) -> AnyElement {
        let picked = picked.clone();
        let items = Marquee::new("marquee")
            .gap(0.)
            .duration(Duration::from_secs(8))
            .items(4, move |at, _, _| {
                let picked = picked.clone();
                let item = div().id("item").w(px(200.)).h(px(40.));
                item.on_click(move |_, _, _| picked.set(at + 1))
            });
        div().pt(px(top)).child(items).into_any_element()
    }

    #[gpui::test]
    fn it_moves_only_while_in_sight(cx: &mut TestAppContext) {
        for (top, moving) in [(0., 10), (900., 0)] {
            let picked = Rc::default();
            let cx = stage(cx, move || marquee(top, &picked));
            assert_eq!(frames(cx, 10), moving);
        }
    }

    #[gpui::test]
    fn items_of_both_copies_can_be_clicked(cx: &mut TestAppContext) {
        let picked = Rc::<Cell<usize>>::default();
        let seen = picked.clone();
        let cx = stage(cx, move || marquee(0., &picked));
        // Seven of eight seconds: the last item goes out on the left and the copy comes in.
        frames(cx, 7 * 1000 / 16);
        for (x, item) in [(50., 4), (150., 1), (350., 2)] {
            cx.simulate_click(point(px(x), px(20.)), gpui::Modifiers::default());
            frames(cx, 1);
            assert_eq!(seen.get(), item);
        }
    }

    #[gpui::test]
    fn nothing_does_not_move(cx: &mut TestAppContext) {
        let cx = stage(cx, || Marquee::new("marquee").into_any_element());
        assert_eq!(frames(cx, 10), 0);
    }
}

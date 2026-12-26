//! Content that scrolls past without end.

use crate::{Transform, prelude::*};
use gpui::{linear_color_stop, linear_gradient, relative};

/// Which way a [`Marquee`]'s content moves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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

    /// The items by their index. Each is made twice, since a second copy closes the loop. They
    /// should be wider together than the marquee, or a hole goes round with them.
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

    pub fn direction(mut self, direction: MarqueeDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Seconds for one full loop, so higher is slower. 30 by default.
    pub fn speed(mut self, seconds: f32) -> Self {
        self.speed = seconds;
        self
    }

    /// Whether it waits while the pointer is over it. On by default.
    pub fn pause_on_hover(mut self, pause: bool) -> Self {
        self.pause_on_hover = pause;
        self
    }

    /// Pixels between items. 16 by default.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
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
            let running = !still && self.speed > 0. && !(self.pause_on_hover && pointer.hovered);
            let clock = window.use_keyed_state("clock", cx, |_, _| Clock::default());
            let now = motion::now(cx);
            let passed = clock.update(cx, |clock, _| clock.read(running, now));
            if running {
                window.request_animation_frame();
            }

            let track_bounds = bounds_tracker("track", window, cx);
            let offset = if still || self.speed <= 0. {
                0.
            } else {
                let progress = (passed / f64::from(self.speed)).fract() as f32;
                let length = track_bounds.get(cx).map_or(0., |bounds| {
                    let side = if vertical {
                        bounds.size.height
                    } else {
                        bounds.size.width
                    };
                    f32::from(side) + self.gap
                });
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
                    div()
                        .relative()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(gap)
                        .when(vertical, |this| this.flex_col())
                        .children(items.map(|item| div().flex_none().child(item)))
                })
            };
            let first = track(0, window, cx)
                .child(track_bounds.probe())
                .map(|this| {
                    if vertical {
                        this.mt(px(whole))
                    } else {
                        this.ml(px(whole))
                    }
                });
            let second = (!still).then(|| track(1, window, cx));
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
            let root = effect(pointer.track(root).child(tracks));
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
}

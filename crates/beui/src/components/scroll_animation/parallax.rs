use super::{ScrollSource, source::TRAIL};
use crate::{
    movement::{exactly, shifted},
    prelude::*,
};

/// The direction a [`Parallax`] drifts in while the page scrolls up or down.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ParallaxAxis {
    /// Sideways: while the page scrolls down, to the left with a positive speed.
    X,
    /// Up and down, along with the scroll or against it.
    #[default]
    Y,
}

/// Drifts its children as they scroll through view, so that they seem nearer or farther than the
/// rest. With reduced motion they stay where they are.
///
/// ```
/// # use beui::{prelude::*, scroll_animation::Parallax};
/// # let scroll = gpui::ScrollHandle::new();
/// Parallax::new("backdrop")
///     .container(&scroll)
///     .speed(-0.6)
///     .child(gpui::img("mountains.jpg"));
/// ```
#[derive(IntoElement)]
pub struct Parallax {
    id: ElementId,
    speed: f32,
    axis: ParallaxAxis,
    source: Option<ScrollSource>,
    spring: bool,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl Parallax {
    /// `id` is unique among its siblings. It drifts up and down by 30px each way.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            speed: 0.3,
            axis: ParallaxAxis::default(),
            source: None,
            spring: true,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// How far it drifts, in hundreds of pixels each way. Positive moves with the scroll like
    /// something near, negative against it like something far. 0.1 to 0.5 reads best.
    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }

    /// The direction it drifts in, [`ParallaxAxis::Y`] by default. Either way it follows vertical
    /// scrolling.
    pub fn axis(mut self, axis: ParallaxAxis) -> Self {
        self.axis = axis;
        self
    }

    /// What it scrolls in. By default the [`SmoothScroll`](super::SmoothScroll) around it, or
    /// else the window.
    pub fn container(mut self, source: impl Into<ScrollSource>) -> Self {
        self.source = Some(source.into());
        self
    }

    /// Whether the drift trails the scroll, as it does by default, or stays exactly with it.
    pub fn spring(mut self, spring: bool) -> Self {
        self.spring = spring;
        self
    }
}

impl ParentElement for Parallax {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Parallax {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Where the element is in what scrolls, and how much of that shows at once.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Place {
    top: f32,
    height: f32,
    view: f32,
}

impl Place {
    /// 0 as it comes in at the bottom, 1 when it has left at the top.
    fn progress(self, scroll: f32) -> f32 {
        let way = self.view + self.height;
        if way <= 0. {
            return 0.;
        }
        ((scroll - self.top + self.view) / way).clamp(0., 1.)
    }
}

impl RenderOnce for Parallax {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        window.with_id(self.id, |window| {
            let source = ScrollSource::or_enclosing(self.source);
            let place = window.use_keyed_state("place", cx, |_, _| Place::default());
            let travel = self.speed * 100.;
            let progress = place.read(cx).progress(source.scroll_y(cx));
            let drift = travel * (1. - 2. * progress);
            let smooth = motion::follow("drift", drift, TRAIL, window, cx);
            let drift = if motion::reduced_motion(cx) {
                0.
            } else if self.spring {
                smooth
            } else {
                drift
            };
            let (x, y) = match self.axis {
                ParallaxAxis::X => (drift, 0.),
                ParallaxAxis::Y => (0., drift),
            };
            let ([x, y, ..], rest) = exactly([x, y, 0., 0.], window);
            let shift = point(px(x), px(y));
            let mut root = div();
            root.style().refine(&self.style);
            let root = effect(root.children(self.children)).transform(rest);
            shifted(root, move |bounds, window, cx| {
                let view = source.viewport(window);
                let now = Place {
                    top: f32::from(bounds.top() - view.top()) + source.scroll_y(cx),
                    height: bounds.size.height.into(),
                    view: view.size.height.into(),
                };
                place.update(cx, |place, _| {
                    if *place != now {
                        *place = now;
                        window.request_animation_frame();
                    }
                });
                shift
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_runs_from_the_bottom_edge_to_the_top_one() {
        let place = Place {
            top: 1000.,
            height: 200.,
            view: 600.,
        };
        assert_eq!(place.progress(0.), 0.);
        assert_eq!(place.progress(400.), 0.);
        assert_eq!(place.progress(800.), 0.5);
        assert_eq!(place.progress(1200.), 1.);
        assert_eq!(Place::default().progress(10.), 0.);
    }
}

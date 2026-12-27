use super::ScrollSource;
use crate::{movement::shifted, prelude::*};
use gpui::{Bounds, Point};
use std::time::Duration;

/// Fades, slides and sharpens its children in when they scroll into view. With reduced motion they
/// only fade.
///
/// ```
/// # use beui::{prelude::*, scroll_animation::ScrollReveal};
/// # let scroll = gpui::ScrollHandle::new();
/// ScrollReveal::new("quote").container(&scroll).child(text("Worth the wait."));
/// ```
#[derive(IntoElement)]
pub struct ScrollReveal {
    id: ElementId,
    y: f32,
    blur: f32,
    duration: Duration,
    delay: Duration,
    once: bool,
    amount: f32,
    source: Option<ScrollSource>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl ScrollReveal {
    /// `id` is unique among its siblings. Its children are hidden, but take their room, until 30%
    /// of it is in view.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            y: 16.,
            blur: 8.,
            duration: Duration::from_millis(600),
            delay: Duration::ZERO,
            once: true,
            amount: 0.3,
            source: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// How many pixels it slides up, 16 by default.
    pub fn y(mut self, pixels: impl Into<Pixels>) -> Self {
        self.y = f32::from(pixels.into());
        self
    }

    /// How blurred it starts, 8px by default.
    pub fn blur(mut self, pixels: impl Into<Pixels>) -> Self {
        self.blur = f32::from(pixels.into());
        self
    }

    /// How long the children take to come in, 600ms by default.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    /// How long it waits once it is in view, not at all by default.
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    /// Whether it stays once revealed, as it does by default, or hides again out of view.
    pub fn once(mut self, once: bool) -> Self {
        self.once = once;
        self
    }

    /// How much of it has to show, from 0 for any part to 1 for all of it. 0.3 by default.
    pub fn amount(mut self, share: f32) -> Self {
        self.amount = share;
        self
    }

    /// What it scrolls in. By default the [`SmoothScroll`](super::SmoothScroll) around it, or
    /// else the window.
    pub fn container(mut self, source: impl Into<ScrollSource>) -> Self {
        self.source = Some(source.into());
        self
    }
}

impl ParentElement for ScrollReveal {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for ScrollReveal {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ScrollReveal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        window.with_id(self.id, |window| {
            let source = ScrollSource::or_enclosing(self.source);
            let shown = window.use_keyed_state("shown", cx, |_, _| false);
            let transition = Transition::tween(self.duration.as_secs_f32(), Ease::OUT)
                .delay(self.delay.as_secs_f32());
            let target = if *shown.read(cx) { 1. } else { 0. };
            let progress = animated("progress", target, transition, window, cx);
            let hidden = 1. - progress;
            let (y, blur) = if motion::reduced_motion(cx) {
                (0., 0.)
            } else {
                (self.y * hidden, self.blur * hidden)
            };
            let mut root = div();
            root.style().refine(&self.style);
            let root = effect(root.children(self.children))
                .transform(crate::Transform::new().translate(0., y))
                .blur(blur)
                .opacity(progress);
            let (once, amount) = (self.once, self.amount);
            shifted(root, move |mut bounds, window, cx| {
                // As a browser measures it, where it is drawn.
                bounds.origin.y += px(y);
                let visible = shows(bounds, source.viewport(window), amount);
                shown.update(cx, |shown, _| {
                    if *shown != visible && !(once && *shown) {
                        *shown = visible;
                        window.request_animation_frame();
                    }
                });
                Point::default()
            })
        })
    }
}

/// Whether at least the share `amount` of `target` is inside `view`.
fn shows(target: Bounds<Pixels>, view: Bounds<Pixels>, amount: f32) -> bool {
    let shared = size(
        target.right().min(view.right()) - target.left().max(view.left()),
        target.bottom().min(view.bottom()) - target.top().max(view.top()),
    );
    if shared.width < px(0.) || shared.height < px(0.) {
        return false;
    }
    let area = |size: gpui::Size<Pixels>| f32::from(size.width) * f32::from(size.height);
    let whole = area(target.size);
    whole <= 0. || area(shared) / whole >= amount.min(1.) - 1e-4
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(y: f32, height: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(0.), px(y)), size(px(100.), px(height)))
    }

    #[test]
    fn needs_enough_of_it_in_view() {
        let view = at(0., 300.);
        assert!(shows(at(240., 200.), view, 0.3));
        assert!(!shows(at(241., 200.), view, 0.3));
        assert!(shows(at(299., 200.), view, 0.));
        assert!(!shows(at(301., 200.), view, 0.));
        assert!(shows(at(100., 200.), view, 1.));
        assert!(!shows(at(101., 200.), view, 1.));
        assert!(!shows(at(-400., 0.), view, 0.3));
    }
}

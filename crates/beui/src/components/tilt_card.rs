//! Tilt Card.

use crate::{Transform, motion::SPRING_MOUSE, prelude::*};
use gpui::{Bounds, HoverListenerMode, Point, Rgba};

/// How far away the viewer is, in pixels.
const PERSPECTIVE: f32 = 1000.;

/// A CSS `radial-gradient(circle at x y, color, transparent 50%)`. The circle reaches the farthest
/// corner.
const GLARE: &str = "
fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let at = uniforms[0].xy * size;
    let radius = length(max(at, size - at));
    let color = uniforms[1];
    let amount = clamp(1.0 - length(p - at) / (radius * 0.5), 0.0, 1.0) * color.a;
    return vec4<f32>(color.rgb * amount, amount);
}";

/// A surface that leans towards the pointer in 3D, with a soft highlight under it. Its look comes
/// from the caller. It stays flat with reduced motion.
///
/// ```
/// # use beui::{prelude::*, tilt_card::TiltCard};
/// TiltCard::new("premium").w(px(280.)).p_8().child(text("Tilt me"));
/// ```
#[derive(IntoElement)]
pub struct TiltCard {
    id: ElementId,
    max: f32,
    glare: bool,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl TiltCard {
    /// A card that is flat until the pointer is over it, with corners of 16px and no background.
    /// `id` is unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            max: 12.,
            glare: true,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// The range from edge to edge in degrees, so each edge leans half of it. 12 by default.
    pub fn max(mut self, degrees: f32) -> Self {
        self.max = degrees;
        self
    }

    /// Whether to show the highlight, as it does by default.
    pub fn glare(mut self, glare: bool) -> Self {
        self.glare = glare;
        self
    }
}

impl ParentElement for TiltCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for TiltCard {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

struct Lean {
    /// Where the pointer is on the card, or was when it left, from 0 to 1 each way.
    pointer: Point<f32>,
    /// Degrees around x and y.
    to: [f32; 2],
}

fn tilt([x, y]: [f32; 2]) -> Transform {
    if [x, y] == [0.; 2] {
        return Transform::IDENTITY;
    }
    Transform::new()
        .perspective(PERSPECTIVE)
        .rotate_x(x)
        .rotate_y(y)
}

/// The upright box around the tilted card: `getBoundingClientRect`.
fn seen(bounds: Bounds<Pixels>, transform: Transform) -> Bounds<Pixels> {
    let (center, half) = (bounds.center(), bounds.size.map(|v| f32::from(v) / 2.));
    let corners = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
        .map(|(x, y)| transform.apply(x * half.width, y * half.height));
    let (mut low, mut high) = (point(px(0.), px(0.)), point(px(0.), px(0.)));
    for (x, y) in corners.into_iter().flatten() {
        let corner = point(px(x), px(y));
        (low, high) = (low.min(&corner), high.max(&corner));
    }
    Bounds::from_corners(center + low, center + high)
}

impl RenderOnce for TiltCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let enabled = !motion::reduced_motion(cx);
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let bounds = bounds_tracker("bounds", window, cx);
            let lean = window.use_keyed_state("lean", cx, |_, _| Lean {
                pointer: point(0.5, 0.5),
                to: [0.; 2],
            });
            let Lean { pointer, to } = *lean.read(cx);
            let angles = [("x", to[0]), ("y", to[1])]
                .map(|(id, to)| motion::follow(id, to, SPRING_MOUSE, window, cx));
            let transform = if enabled {
                tilt(angles)
            } else {
                Transform::IDENTITY
            };

            let radius = self.style.corner_radii.top_left;
            let radius = radius.map_or(px(16.), |radius| radius.to_pixels(window.rem_size()));
            let glare = (self.glare && enabled).then(|| {
                let ink = Rgba::from(theme.foreground);
                let ink = [ink.r, ink.g, ink.b, ink.a * 0.15];
                crate::shader(GLARE)
                    .uniforms([[pointer.x, pointer.y, 0., 0.], ink])
                    .cover()
            });
            let mut card = div()
                .id(id)
                .relative()
                .overflow_hidden()
                .rounded(px(16.))
                .child(bounds.probe())
                .children(self.children)
                .children(glare);
            card.style().refine(&self.style);
            if enabled {
                let (max, left) = (self.max, lean.clone());
                card = card
                    .on_mouse_move(move |event, _, cx| {
                        let Some(bounds) = bounds.get(cx) else {
                            return;
                        };
                        let bounds = seen(bounds, transform);
                        if bounds.size.width <= px(0.) || bounds.size.height <= px(0.) {
                            return;
                        }
                        let at = event.position - bounds.origin;
                        let at = point(at.x / bounds.size.width, at.y / bounds.size.height);
                        lean.update(cx, |lean, cx| {
                            lean.to = [(0.5 - at.y) * max, (at.x - 0.5) * max];
                            lean.pointer = at;
                            cx.notify();
                        });
                    })
                    // A key press doesn't end the hover.
                    .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
                    .on_hover(move |hovered, _, cx| {
                        if *hovered {
                            return;
                        }
                        left.update(cx, |lean, cx| {
                            lean.to = [0.; 2];
                            cx.notify();
                        });
                    });
            }
            effect(card).rounded(radius).clip().transform(transform)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tilted_card_is_seen_smaller_in_an_upright_box() {
        let bounds = Bounds::new(point(px(10.), px(20.)), size(px(200.), px(100.)));
        assert_eq!(seen(bounds, tilt([0.; 2])), bounds);
        let box_ = seen(bounds, tilt([0., 60.]));
        assert!(box_.size.width < px(110.) && box_.size.height > px(100.));
        assert!(box_.contains(&bounds.center()));
    }

    struct Stage;

    impl gpui::Render for Stage {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            div().child(TiltCard::new("card").size(px(200.)))
        }
    }

    #[gpui::test]
    fn a_key_keeps_the_lean_and_leaving_ends_it(cx: &mut gpui::TestAppContext) {
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Stage);
        // Whether it still draws frames: a lean that settled needs none.
        let moves = |cx: &mut gpui::VisualTestContext| {
            let mut frames = 0;
            while cx.update(|window, cx| window.simulate_next_frame(cx)) > 0 && frames < 500 {
                cx.executor()
                    .advance_clock(std::time::Duration::from_millis(16));
                cx.run_until_parked();
                frames += 1;
            }
            frames
        };
        let to = |cx: &mut gpui::VisualTestContext, x: f32| {
            cx.simulate_mouse_move(point(px(x), px(20.)), None, gpui::Modifiers::default());
        };
        to(cx, 20.);
        assert!((2..500).contains(&moves(cx)));
        cx.simulate_keystrokes("a");
        assert!(moves(cx) < 2);
        to(cx, 400.);
        assert!((2..500).contains(&moves(cx)));
    }
}

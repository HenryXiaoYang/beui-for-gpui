//! A box that keeps its shape, and morphs when that shape changes.

use crate::{Transform, motion::Animatable as _, movement::exactly, prelude::*};
use gpui::{Bounds, Corners, Entity, ImageSource, Length, ObjectFit, Role, Size, canvas};
use std::mem::take;

/// A box as wide as its container, or as its `max_w`, and as high as its ratio asks for. A new
/// ratio or size springs from the old shape to the new one, also when it interrupts another.
///
/// Children are laid out over the box and cut to its rounded corners. They stretch while it
/// morphs; a picture passed to [`image`](Self::image) keeps its proportions.
///
/// ```
/// # use beui::{aspect_ratio::{AspectRatio, AspectRatioImage}, prelude::*};
/// AspectRatio::new("cover")
///     .ratio(16. / 9.)
///     .rounded(px(16.))
///     .image(AspectRatioImage::new("cabin.jpg", 1000., 667.).alt("A lakeside cabin"));
/// ```
#[derive(IntoElement)]
pub struct AspectRatio {
    id: ElementId,
    ratio: f32,
    animated: bool,
    image: Option<AspectRatioImage>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl AspectRatio {
    /// Starts as an empty square as wide as its parent. `id` must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            ratio: 1.,
            animated: true,
            image: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Width divided by height. 1 by default, and in place of anything that isn't a positive
    /// number.
    pub fn ratio(mut self, ratio: f32) -> Self {
        self.ratio = or_one(ratio);
        self
    }

    /// Whether changes of shape are animated. They are by default, except with reduced motion.
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    /// A picture that covers the box, under the children.
    pub fn image(mut self, image: AspectRatioImage) -> Self {
        self.image = Some(image);
        self
    }
}

impl Styled for AspectRatio {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for AspectRatio {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// The picture of an [`AspectRatio`]. It covers the box, centred, and scales evenly while the box
/// changes shape.
pub struct AspectRatioImage {
    source: ImageSource,
    ratio: f32,
    alt: SharedString,
    style: StyleRefinement,
}

impl AspectRatioImage {
    /// `width` and `height` are those of the picture itself, so that it can be placed before it
    /// has loaded.
    pub fn new(source: impl Into<ImageSource>, width: f32, height: f32) -> Self {
        Self {
            source: source.into(),
            ratio: or_one(width / height),
            alt: SharedString::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Describes the picture for screen readers. Leave it out if it is decorative.
    pub fn alt(mut self, alt: impl Into<SharedString>) -> Self {
        self.alt = alt.into();
        self
    }
}

impl Styled for AspectRatioImage {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn or_one(ratio: f32) -> f32 {
    if ratio.is_finite() && ratio > 0. {
        ratio
    } else {
        1.
    }
}

/// The box a picture covers `width` by `height` with, as `x, y, width, height`.
fn cover(width: f32, height: f32, ratio: f32) -> [f32; 4] {
    let (w, h) = if width >= height * ratio {
        (width, width / ratio)
    } else {
        (height * ratio, height)
    };
    [(width - w) / 2., (height - h) / 2., w, h]
}

/// What has to change for the box to morph. Its container and the window may resize it at once.
#[derive(Clone, PartialEq)]
struct Shape {
    ratio: f32,
    sizes: [Size<Option<Length>>; 3],
}

/// The frame and the picture on their way. Boxes are `x, y, width, height` from the corner of where
/// the frame comes to rest.
struct Morph {
    shape: Shape,
    count: usize,
    origin: gpui::Point<Pixels>,
    from: [[f32; 4]; 2],
    at: [[f32; 4]; 2],
}

impl Morph {
    /// Takes over from where things are if the shape has changed.
    fn retarget(&mut self, shape: Shape, origin: gpui::Point<Pixels>) {
        if self.shape != shape {
            self.shape = shape;
            self.count += 1;
            let moved = self.origin - origin;
            self.from = self.at.map(|[x, y, width, height]| {
                [
                    x + f32::from(moved.x),
                    y + f32::from(moved.y),
                    width,
                    height,
                ]
            });
        }
        self.origin = origin;
    }
}

fn advance(
    state: &Entity<Option<Morph>>,
    shape: Shape,
    origin: gpui::Point<Pixels>,
    target: [[f32; 4]; 2],
    animate: bool,
    window: &mut Window,
    cx: &mut App,
) -> [[f32; 4]; 2] {
    let (count, from) = state.update(cx, |state, _| {
        let morph = state.get_or_insert_with(|| Morph {
            shape: shape.clone(),
            count: 0,
            origin,
            from: target,
            at: target,
        });
        morph.retarget(shape, origin);
        if !animate {
            morph.count = 0;
        }
        (morph.count, morph.from)
    });
    let at = if count == 0 {
        target
    } else {
        // `motion` runs these from 0 to 1000, which decides when the spring has settled. A new id
        // for each change starts it at rest.
        let progress = window.with_id(("morph", state.entity_id()), |window| {
            let transition = motion::SPRING_LAYOUT_FROM_REST;
            animated_from(("change", count), 0., 1000., transition, window, cx)
        });
        [0, 1].map(|i| from[i].between(&target[i], progress / 1000.))
    };
    state.update(cx, |state, _| {
        if let Some(morph) = state {
            morph.at = at;
        }
    });
    at
}

/// `child`, laid out in the box `rest`, as if stretched to the box `at`. Both are placed from the
/// corner of the parent.
fn stretched(child: impl IntoElement, rest: [f32; 4], at: [f32; 4]) -> gpui::Div {
    let scale = |i: usize| if rest[i] > 0. { at[i] / rest[i] } else { 1. };
    let turn = Transform::new()
        .translate(at[0] - rest[0], at[1] - rest[1])
        .scale_xy(scale(2), scale(3));
    div()
        .absolute()
        .left(px(rest[0]))
        .top(px(rest[1]))
        .w(px(rest[2]))
        .h(px(rest[3]))
        .child(
            effect(div().size_full().child(child))
                .origin(0., 0.)
                .transform(turn),
        )
}

impl RenderOnce for AspectRatio {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            ratio,
            animated,
            image,
            children,
            mut style,
        } = self;
        let animate = animated && !motion::reduced_motion(cx);
        let state = window.with_id(id.clone(), |window| {
            window.use_keyed_state("morph", cx, |_, _| None::<Morph>)
        });
        let shape = Shape {
            ratio,
            sizes: [
                size(style.size.width, style.size.height),
                size(style.min_size.width, style.min_size.height),
                size(style.max_size.width, style.max_size.height),
            ],
        };

        // The element itself takes the new shape at once. What it looks like goes on a frame that
        // is drawn over it.
        let mut frame = div().relative();
        let look = frame.style();
        look.background = take(&mut style.background);
        look.border_color = take(&mut style.border_color);
        look.border_style = take(&mut style.border_style);
        look.border_widths = take(&mut style.border_widths);
        look.box_shadow = take(&mut style.box_shadow);
        look.corner_radii = style.corner_radii.clone();
        let (rem, corners) = (window.rem_size(), take(&mut style.corner_radii));
        let radius = |corner: Option<gpui::AbsoluteLength>| {
            corner.map_or(px(0.), |corner| corner.to_pixels(rem))
        };
        let radii = Corners {
            top_left: radius(corners.top_left),
            top_right: radius(corners.top_right),
            bottom_right: radius(corners.bottom_right),
            bottom_left: radius(corners.bottom_left),
        };

        let drawn = canvas(
            move |bounds: Bounds<Pixels>, window, cx| {
                let (width, height) = (bounds.size.width.into(), bounds.size.height.into());
                let rest = [0., 0., width, height];
                let covered = cover(
                    width,
                    height,
                    image.as_ref().map_or(1., |image| image.ratio),
                );
                let target = [rest, covered];
                let [at, picture] =
                    advance(&state, shape, bounds.origin, target, animate, window, cx);
                // A spring that overshoots must not turn the frame inside out.
                let at = [at[0], at[1], at[2].max(0.), at[3].max(0.)];
                let moving = [at, picture] != target;
                // At rest it is as sharp as any other picture.
                let settle = |at: [f32; 4]| {
                    if moving {
                        exactly(at, window.scale_factor())
                    } else {
                        (at, Transform::new())
                    }
                };
                let [left, top] = [bounds.left(), bounds.top()].map(f32::from);
                let (whole, rest_of_frame) = settle([left + at[0], top + at[1], at[2], at[3]]);
                let inside = {
                    let share = |of: f32, whole: f32| if of > 0. { whole / of } else { 1. };
                    let (across, down) = (share(at[2], whole[2]), share(at[3], whole[3]));
                    let [x, y, width, height] = picture;
                    [
                        whole[0] + (x - at[0]) * across,
                        whole[1] + (y - at[1]) * down,
                        width.max(0.) * across,
                        height.max(0.) * down,
                    ]
                };
                let image = image.map(|image| {
                    let ([x, y, width, height], rest) = settle(inside);
                    let mut picture_element = gpui::img(image.source)
                        .id("image")
                        .size_full()
                        .when(height > 0., |this| this.aspect_ratio(width / height))
                        .object_fit(ObjectFit::Fill);
                    picture_element.style().refine(&image.style);
                    // GPUI ignores the role of an `img`.
                    // It fills any box by itself. Moved there by an effect, it would lack what is
                    // outside the window before the move.
                    div()
                        .absolute()
                        .left(px(x - whole[0]))
                        .top(px(y - whole[1]))
                        .w(px(width))
                        .h(px(height))
                        .child(effect(picture_element).origin(0., 0.).transform(rest))
                        .id("picture")
                        .when(!image.alt.is_empty(), |this| {
                            this.role(Role::Image).aria_label(image.alt)
                        })
                });
                let content = (!children.is_empty()).then(|| {
                    let layer = div().relative().size_full().children(children);
                    stretched(layer, rest, [0., 0., whole[2], whole[3]])
                });
                let shown = size(px(whole[2]), px(whole[3]));
                let frame = frame.size_full().children(image).children(content);
                let mut frame = effect(frame)
                    .rounded(radii)
                    .clip()
                    .origin(0., 0.)
                    .transform(rest_of_frame)
                    .into_any_element();
                let origin = point(px(whole[0]), px(whole[1]));
                frame.prepaint_as_root(origin, shown.map(Into::into), window, cx);
                frame
            },
            |_, mut frame, window, cx| frame.paint(window, cx),
        );

        let mut root = div().relative().w_full().min_w_0().aspect_ratio(ratio);
        root.style().refine(&style);
        root.id(id).child(drawn.cover())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{frames, window};
    use gpui::{TestAppContext, VisualTestContext};
    use std::{cell::Cell, rc::Rc};

    #[test]
    fn a_picture_covers_its_box_from_the_middle() {
        assert_eq!(cover(200., 100., 1.), [0., -50., 200., 200.]);
        assert_eq!(cover(100., 200., 1.), [-50., 0., 200., 200.]);
        assert_eq!(cover(150., 100., 1.5), [0., 0., 150., 100.]);
    }

    #[test]
    fn a_ratio_that_makes_no_box_is_a_square() {
        for ratio in [0., -2., f32::NAN, f32::INFINITY] {
            assert_eq!(or_one(ratio), 1.);
        }
        assert_eq!(or_one(1.5), 1.5);
    }

    #[test]
    fn a_new_shape_starts_from_where_the_old_one_was() {
        let shape = |ratio| Shape {
            ratio,
            sizes: [size(None, None); 3],
        };
        let mut morph = Morph {
            shape: shape(1.),
            count: 0,
            origin: point(px(50.), px(10.)),
            from: [[0.; 4]; 2],
            at: [[2., 0., 80., 80.], [0., 0., 90., 80.]],
        };
        morph.retarget(shape(1.), point(px(50.), px(10.)));
        assert_eq!((morph.count, morph.from), (0, [[0.; 4]; 2]));
        morph.retarget(shape(2.), point(px(30.), px(20.)));
        assert_eq!(morph.count, 1);
        assert_eq!(morph.from, [[22., -10., 80., 80.], [20., -10., 90., 80.]]);
    }

    fn stage(
        cx: &mut TestAppContext,
        draw: impl Fn() -> AnyElement + 'static,
    ) -> &mut VisualTestContext {
        let page = move |window: &mut Window, cx: &mut App| {
            crate::interaction::browser_focus(div().size_full().child(draw()), window, cx)
        };
        window(Some([400.; 2]), page, cx)
    }

    #[gpui::test]
    fn its_children_can_be_pressed_after_it_has_morphed(cx: &mut TestAppContext) {
        let (ratio, presses) = (Rc::new(Cell::new(1.)), Rc::new(Cell::new(0)));
        let (now, count) = (ratio.clone(), presses.clone());
        let cx = stage(cx, move || {
            let count = count.clone();
            let child = div().id("child").size_full();
            AspectRatio::new("box")
                .ratio(now.get())
                .child(child.on_click(move |_, _, _| count.set(count.get() + 1)))
                .into_any_element()
        });
        let press = |y: f32, cx: &mut VisualTestContext| {
            cx.simulate_click(point(px(200.), px(y)), gpui::Modifiers::default());
            frames(cx, 1);
            presses.get()
        };
        assert_eq!(press(350., cx), 1);
        ratio.set(2.);
        cx.update(|window, _| window.refresh());
        assert!(frames(cx, 120) < 119, "it comes to rest");
        assert_eq!((press(150., cx), press(350., cx)), (2, 2));
    }
}

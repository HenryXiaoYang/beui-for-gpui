use crate::{prelude::*, style::TailwindExt as _};
use gpui::{
    AvailableSpace, Axis, Bounds, Element, Entity, GlobalElementId, InspectorElementId, LayoutId,
    Point, Size, Style, quad,
};
use std::panic::Location;

// The edge glides a little quicker when shrinking, since the content inside has already gone.
const GROW: Transition = Transition::tween(0.3, Ease::OUT);
const SHRINK: Transition = Transition::tween(0.24, Ease::OUT);

/// A bordered card whose edge glides when its content grows or shrinks. What is around it moves at
/// once when it grows, and once it has finished shrinking.
pub(crate) struct ResizeFrame {
    id: ElementId,
    axis: Axis,
    from_top: bool,
    radius: f32,
    style: StyleRefinement,
    child: Option<AnyElement>,
}

impl ResizeFrame {
    /// Padding goes on `child`.
    pub(crate) fn new(id: impl Into<ElementId>, child: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            axis: Axis::Vertical,
            from_top: false,
            radius: 16.,
            style: StyleRefinement::default(),
            child: Some(child.into_any_element()),
        }
    }

    /// Follows the content's width instead of its height, with both ends, for pills and chips.
    pub(crate) fn horizontal(mut self) -> Self {
        self.axis = Axis::Horizontal;
        self
    }

    /// Moves the top edge instead, for a panel above what it belongs to.
    pub(crate) fn anchored_at_bottom(mut self) -> Self {
        self.from_top = true;
        self
    }

    /// The outer corners, 16px by default.
    pub(crate) fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }
}

impl Styled for ResizeFrame {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// How much of the frame shows.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Glide {
    /// The content's size.
    last: f32,
    /// While shrinking, the size it is kept at so that the edge has somewhere to glide from.
    held: Option<f32>,
    /// How much is hidden at the moving edge as the glide starts and when it ends.
    gap: (f32, f32),
    /// Counts glides.
    turn: usize,
    transition: Transition,
}

impl Glide {
    fn new(size: f32) -> Self {
        Self {
            last: size,
            held: None,
            gap: (0., 0.),
            turn: 0,
            transition: Transition::NONE,
        }
    }

    fn size(&self) -> f32 {
        self.held.unwrap_or(self.last)
    }

    /// The content is `next` now, while `gap` is hidden.
    fn follow(&mut self, next: f32, gap: f32, axis: Axis, reduce: bool) {
        if (next - self.last).abs() < 0.01 {
            return;
        }
        let turn = self.turn + 1;
        if reduce {
            *self = Self {
                turn,
                ..Self::new(next)
            };
            return;
        }
        let visible = self.size() - gap;
        let from = next.max(visible);
        *self = Self {
            last: next,
            held: (from > next).then_some(from),
            gap: (from - visible, from - next),
            turn,
            transition: match axis {
                Axis::Horizontal => motion::spring_morph(),
                Axis::Vertical if next < visible => SHRINK,
                Axis::Vertical => GROW,
            },
        };
    }
}

struct Known {
    glide: Glide,
    gap: f32,
    /// How wide the content was laid out.
    width: f32,
}

pub(crate) struct Layout {
    state: Entity<Option<Known>>,
    content: Size<Pixels>,
    /// Whether the child was laid out apart from the frame, which then has the size it wants.
    apart: bool,
}

impl ResizeFrame {
    /// Lays the child out by itself, `width` wide if its width is not its own.
    fn measure(&mut self, width: f32, window: &mut Window, cx: &mut App) -> Size<Pixels> {
        let width = match self.axis {
            Axis::Horizontal => AvailableSpace::MaxContent,
            Axis::Vertical => AvailableSpace::Definite(px(width)),
        };
        let space = size(width, AvailableSpace::MinContent);
        let child = self.child.as_mut();
        child.map_or_else(Size::default, |child| {
            child.layout_as_root(space, window, cx)
        })
    }
}

impl Element for ResizeFrame {
    type RequestLayoutState = Layout;
    type PrepaintState = Option<(AnyElement, Bounds<Pixels>)>;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Layout) {
        let state = window.use_keyed_state("glide", cx, |_, _| None::<Known>);
        let known = state.read(cx).as_ref();
        let mut style = Style::default();
        let Some((mut glide, gap, width)) = known.map(|k| (k.glide, k.gap, k.width)) else {
            // How wide it will be isn't known yet, so the frame gets its size from the child.
            style.padding = gpui::Edges::all(px(1.).into());
            style.refine(&self.style);
            let child = self
                .child
                .as_mut()
                .map(|child| child.request_layout(window, cx));
            let layout = Layout {
                state,
                content: Size::default(),
                apart: false,
            };
            return (window.request_layout(style, child, cx), layout);
        };
        let content = self.measure(width, window, cx);
        let along = |size: Size<Pixels>| match self.axis {
            Axis::Horizontal => f32::from(size.width),
            Axis::Vertical => f32::from(size.height),
        };
        glide.follow(along(content), gap, self.axis, motion::reduced_motion(cx));
        let gap = animated_from(
            ("gap", glide.turn),
            glide.gap.0,
            glide.gap.1,
            glide.transition,
            window,
            cx,
        );
        let mut hidden = gap;
        // The edge has reached the content.
        if gap == glide.gap.1 && glide.held.is_some() {
            glide.held = None;
            glide.gap = (0., 0.);
            // Or the gap would glide from where it ended to its new end.
            glide.turn += 1;
            hidden = 0.;
        }
        let mut frame = content;
        match self.axis {
            Axis::Horizontal => frame.width = px(glide.size()),
            Axis::Vertical => frame.height = px(glide.size()),
        }
        style.size.height = (frame.height + px(2.)).into();
        if self.axis == Axis::Horizontal {
            style.size.width = (frame.width + px(2.)).into();
        }
        style.refine(&self.style);
        state.update(cx, |state, _| {
            *state = Some(Known {
                glide,
                gap: hidden,
                width,
            });
        });
        let layout = Layout {
            state,
            content,
            apart: true,
        };
        (window.request_layout(style, [], cx), layout)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Layout,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let surface = bounds.size - size(px(2.), px(2.));
        let width = f32::from(surface.width);
        let axis = self.axis;
        let gap = layout.state.update(cx, |state, _| match state {
            Some(known) => {
                if axis == Axis::Vertical && known.width != width {
                    known.width = width;
                    // Its height is only taken into account when it is laid out again.
                    window.request_animation_frame();
                }
                known.gap
            }
            None => {
                let along = match axis {
                    Axis::Horizontal => width,
                    Axis::Vertical => f32::from(surface.height),
                };
                *state = Some(Known {
                    glide: Glide::new(along),
                    gap: 0.,
                    width,
                });
                0.
            }
        });
        if layout.apart {
            layout.content = self.measure(width, window, cx);
        } else {
            layout.content = surface;
        }
        // A spring can take the ends a little past the content, where there is nothing to show.
        let gap = px(gap.max(0.));
        let mut shown = bounds;
        let mut offset = Point::default();
        match self.axis {
            Axis::Horizontal => {
                shown.origin.x += gap / 2.;
                shown.size.width -= gap;
                offset.x = (surface.width - layout.content.width) / 2. - gap / 2.;
            }
            Axis::Vertical => {
                shown.size.height -= gap;
                if self.from_top {
                    shown.origin.y += gap;
                    offset.y = surface.height - layout.content.height - gap;
                }
            }
        }
        let inside = Bounds::new(
            shown.origin + point(px(1.), px(1.)),
            shown.size - size(px(2.), px(2.)),
        );
        let inner = Holder {
            child: self.child.take()?,
            offset: if layout.apart {
                inside.origin + offset
            } else {
                window.element_offset()
            },
        };
        let mut content = effect(inner)
            .rounded(px(self.radius - 1.))
            .clip()
            .into_any_element();
        let space = inside.size.map(AvailableSpace::Definite);
        content.prepaint_as_root(inside.origin, space, window, cx);
        Some((content, shown))
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Layout,
        content: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some((content, shown)) = content else {
            return;
        };
        #[cfg(test)]
        tests::SHOWN.set(shown.size.height.into());
        let theme = *cx.theme();
        window.paint_quad(gpui::fill(*shown, theme.border).corner_radii(px(self.radius)));
        let inside = Bounds::new(
            shown.origin + point(px(1.), px(1.)),
            shown.size - size(px(2.), px(2.)),
        );
        window.paint_quad(gpui::fill(inside, theme.background).corner_radii(px(self.radius - 1.)));
        content.paint(window, cx);
    }
}

/// Shows a child that has been laid out already, clipped to this element's box.
struct Holder {
    child: AnyElement,
    offset: Point<Pixels>,
}

impl Element for Holder {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let style = Style {
            size: size(gpui::relative(1.).into(), gpui::relative(1.).into()),
            ..Style::default()
        };
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        window.with_content_mask(Some(gpui::ContentMask { bounds }), |window| {
            self.child.prepaint_at(self.offset, window, cx)
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        window.with_content_mask(Some(gpui::ContentMask { bounds }), |window| {
            self.child.paint(window, cx)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    thread_local! {
        /// How much of the last frame was painted.
        pub static SHOWN: std::cell::Cell<f32> = const { std::cell::Cell::new(0.) };
    }

    #[test]
    fn the_edge_never_jumps() {
        let mut glide = Glide::new(100.);
        let edge = |glide: &Glide, gap: f32| glide.size() - gap;
        // Growing takes the room at once and hides what is new.
        glide.follow(160., 0., Axis::Vertical, false);
        assert_eq!((glide.size(), glide.gap), (160., (60., 0.)));
        assert_eq!(glide.transition, GROW);
        // Halfway there the content shrinks: the old size is kept until the edge arrives.
        glide.follow(80., 30., Axis::Vertical, false);
        assert_eq!(edge(&glide, glide.gap.0), 130.);
        assert_eq!((glide.held, glide.gap), (Some(130.), (0., 50.)));
        assert_eq!(glide.transition, SHRINK);
        // And grows again, but not past where the edge still is.
        glide.follow(90., 10., Axis::Vertical, false);
        assert_eq!((glide.held, glide.gap), (Some(120.), (0., 30.)));
        assert_eq!(edge(&glide, glide.gap.1), 90.);
        glide.follow(50., 0., Axis::Vertical, true);
        assert_eq!((glide.size(), glide.gap), (50., (0., 0.)));
    }

    #[derive(Clone)]
    struct Card(f32);

    impl gpui::Global for Card {}

    fn page(card: &Card, _: &mut Window, _: &mut App) -> AnyElement {
        let content = div().w_full().h(px(card.0));
        div()
            .w(px(300.))
            .child(ResizeFrame::new("card", content).w_full())
            .child(div().h(px(10.)).debug_selector(|| "below-card".into()))
            .into_any_element()
    }

    #[gpui::test]
    fn it_takes_room_at_once_and_gives_it_back_at_the_end(cx: &mut gpui::TestAppContext) {
        use crate::shared::agent::stage::{change, frames, stage};
        let cx = stage(Card(100.), page, cx);
        let top = |cx: &mut gpui::VisualTestContext| {
            cx.update(|_, cx| cx.refresh_windows());
            frames(cx, 1);
            cx.debug_bounds("below-card")
                .map(|bounds| f32::from(bounds.top()))
        };
        assert_eq!(top(cx), Some(102.));
        cx.update(|_, cx| change(cx, |card: &mut Card| card.0 = 160.));
        assert_eq!(top(cx), Some(162.));
        frames(cx, 30);
        cx.update(|_, cx| change(cx, |card: &mut Card| card.0 = 50.));
        assert_eq!(top(cx), Some(162.));
        frames(cx, 20);
        assert_eq!(top(cx), Some(52.));
    }

    #[gpui::test]
    fn it_stays_as_tall_as_its_content_after_shrinking(cx: &mut gpui::TestAppContext) {
        use crate::shared::agent::stage::{change, frames, stage};
        let cx = stage(Card(160.), page, cx);
        frames(cx, 2);
        assert_eq!(SHOWN.get(), 162.);
        for (from, to) in [(160., 50.), (50., 120.), (120., 80.)] {
            cx.update(|_, cx| change(cx, |card: &mut Card| card.0 = to));
            let (mut before, mut arrived) = (from + 2., false);
            for frame in 0..60 {
                cx.update(|_, cx| cx.refresh_windows());
                frames(cx, 1);
                let shown = SHOWN.get();
                // Always closer, and there for good once it is there.
                let left = (shown - (to + 2.)).abs();
                assert!(
                    left <= (before - (to + 2.)).abs() + 0.01,
                    "{shown} in frame {frame}"
                );
                before = shown;
                arrived |= left < 0.01;
            }
            assert!(arrived, "{from} to {to}");
        }
    }
}

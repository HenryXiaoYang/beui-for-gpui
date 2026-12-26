use super::{ScrollSource, source::TRAIL};
use crate::{
    prelude::*,
    vector::{Placement, Stroke, SvgPath, drawing},
};

/// The edge a [`ScrollProgress`] bar sits on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollProgressEdge {
    /// The top edge of the positioned parent.
    #[default]
    Top,
    /// The bottom edge of the positioned parent.
    Bottom,
}

#[derive(Clone, Copy)]
enum Shape {
    Bar {
        edge: ScrollProgressEdge,
        height: f32,
    },
    Circle {
        size: f32,
        thickness: f32,
    },
}

/// Shows how far something has scrolled, as a bar along an edge of its positioned parent or as a
/// ring. It trails the scroll softly.
///
/// ```
/// # use beui::{prelude::*, scroll_animation::ScrollProgress};
/// # let scroll = gpui::ScrollHandle::new();
/// div()
///     .relative()
///     .child(div().id("article").size_full().overflow_y_scroll().track_scroll(&scroll))
///     .child(ScrollProgress::bar("read").container(&scroll));
/// ```
#[derive(IntoElement)]
pub struct ScrollProgress {
    id: ElementId,
    shape: Shape,
    source: Option<ScrollSource>,
    progress: Option<f32>,
    spring: bool,
    style: StyleRefinement,
}

impl ScrollProgress {
    fn new(id: impl Into<ElementId>, shape: Shape) -> Self {
        Self {
            id: id.into(),
            shape,
            source: None,
            progress: None,
            spring: true,
            style: StyleRefinement::default(),
        }
    }

    /// A bar 2px high along the top of its positioned parent. `id` is unique among its siblings.
    pub fn bar(id: impl Into<ElementId>) -> Self {
        let edge = ScrollProgressEdge::default();
        Self::new(id, Shape::Bar { edge, height: 2. })
    }

    /// A ring 40px across, in its own text color or the theme's foreground. `id` is unique among
    /// its siblings.
    pub fn circle(id: impl Into<ElementId>) -> Self {
        Self::new(
            id,
            Shape::Circle {
                size: 40.,
                thickness: 3.,
            },
        )
    }

    /// What it follows. By default the [`SmoothScroll`](super::SmoothScroll) around it. Without
    /// either it stays empty.
    pub fn container(mut self, source: impl Into<ScrollSource>) -> Self {
        self.source = Some(source.into());
        self
    }

    /// Shows this value, from 0 to 1, instead of a scroll position.
    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = Some(progress);
        self
    }

    /// Whether it trails the scroll, as it does by default, or stays exactly with it. It never
    /// trails with reduced motion.
    pub fn spring(mut self, spring: bool) -> Self {
        self.spring = spring;
        self
    }

    /// The edge the bar sits on, [`ScrollProgressEdge::Top`] by default. Does nothing for a ring.
    pub fn position(mut self, position: ScrollProgressEdge) -> Self {
        if let Shape::Bar { edge, .. } = &mut self.shape {
            *edge = position;
        }
        self
    }

    /// The bar's thickness, 2px by default. Does nothing for a ring.
    pub fn height(mut self, pixels: impl Into<Pixels>) -> Self {
        if let Shape::Bar { height, .. } = &mut self.shape {
            *height = f32::from(pixels.into());
        }
        self
    }

    /// The ring's diameter, 40px by default. Does nothing for a bar.
    pub fn size(mut self, pixels: impl Into<Pixels>) -> Self {
        if let Shape::Circle { size, .. } = &mut self.shape {
            *size = f32::from(pixels.into());
        }
        self
    }

    /// How wide the ring's line is, 3px by default. Does nothing for a bar.
    pub fn thickness(mut self, pixels: impl Into<Pixels>) -> Self {
        if let Shape::Circle { thickness, .. } = &mut self.shape {
            *thickness = f32::from(pixels.into());
        }
        self
    }
}

impl Styled for ScrollProgress {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ScrollProgress {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        window.with_id(self.id, |window| {
            let source = ScrollSource::or_enclosing(self.source);
            let given = self.progress;
            let raw = given.unwrap_or_else(|| source.progress(cx));
            let smooth = motion::follow("progress", raw, TRAIL, window, cx);
            let value = if self.spring && !motion::reduced_motion(cx) {
                smooth
            } else {
                raw
            }
            .clamp(0., 1.);
            // What scrolls may be laid out after this, and only then is it known how far it can.
            let check = drawing(move |_, window, cx| {
                if given.is_none() && source.progress(cx) != raw {
                    window.request_animation_frame();
                }
            })
            .absolute();
            match self.shape {
                Shape::Bar { edge, height } => {
                    let mut bar = div()
                        .absolute()
                        .left_0()
                        .h(px(height))
                        .w(gpui::relative(value))
                        .map(|this| match edge {
                            ScrollProgressEdge::Top => this.top_0(),
                            ScrollProgressEdge::Bottom => this.bottom_0(),
                        })
                        .bg(theme.primary);
                    bar.style().refine(&self.style);
                    bar.child(check)
                }
                Shape::Circle { size, thickness } => {
                    let color = self.style.text.color.unwrap_or(theme.foreground);
                    let mut ring = div().relative().flex_none().size(px(size));
                    ring.style().refine(&self.style);
                    let ink = drawing(move |bounds, window, _| {
                        let at = Placement::fit(bounds, size, size);
                        let circle = circle(size / 2., (size - thickness) / 2.);
                        circle.stroke(Stroke::new(thickness), at, alpha(color, 0.15), window);
                        if value > 0. {
                            let arc = Stroke::round(thickness).trim(0., value);
                            circle.stroke(arc, at, color, window);
                        }
                    });
                    ring.child(ink.size_full()).child(check)
                }
            }
        })
    }
}

/// Clockwise from the top.
fn circle(center: f32, radius: f32) -> SvgPath {
    let (top, bottom) = (center - radius, center + radius);
    SvgPath::builder()
        .move_to(center, top)
        .arc_to(radius, radius, false, true, [center, bottom])
        .arc_to(radius, radius, false, true, [center, top])
        .build()
}

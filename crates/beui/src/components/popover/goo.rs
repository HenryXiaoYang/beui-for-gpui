//! The outlines of a trigger, its panel, and what is on its way from one to the other.

use crate::{
    overlay::{Align, Side},
    shared::menu::rounded,
    vector::{SvgPath, SvgPathBuilder},
};
use gpui::{Pixels, Point, Size, point, px};

/// A rounded box, placed from the panel's corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Shape {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) w: f32,
    pub(super) h: f32,
    pub(super) r: f32,
}

impl Shape {
    pub(super) fn of(size: Size<Pixels>, radius: Pixels) -> Self {
        Self {
            x: 0.,
            y: 0.,
            w: size.width.into(),
            h: size.height.into(),
            r: radius.into(),
        }
    }

    pub(super) fn origin(self) -> Point<Pixels> {
        point(px(self.x), px(self.y))
    }

    pub(super) fn path(self) -> SvgPath {
        self.trace(SvgPath::builder()).build()
    }

    fn trace(self, path: SvgPathBuilder) -> SvgPathBuilder {
        let Self { x, y, w, h, r } = self;
        rounded(path, [x, y, w, h], [r; 4])
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Shapes {
    pub(super) trigger: Shape,
    pub(super) panel: Shape,
}

impl Shapes {
    pub(super) fn new(
        trigger: Size<Pixels>,
        panel: Size<Pixels>,
        side: Side,
        align: Align,
        gap: Pixels,
        radius: Pixels,
    ) -> Self {
        let (mut trigger, panel) = (Shape::of(trigger, radius), Shape::of(panel, radius));
        trigger.r = trigger.r.min(trigger.h / 2.);
        trigger.x = match align {
            Align::Start => 0.,
            Align::Center => (panel.w - trigger.w) / 2.,
            Align::End => panel.w - trigger.w,
        };
        trigger.y = if side == Side::Top {
            panel.h + f32::from(gap)
        } else {
            -trigger.h - f32::from(gap)
        };
        Self { trigger, panel }
    }

    /// The shape `progress` of the way from the trigger to the panel. Springs go a little past
    /// both.
    pub(super) fn at(self, progress: f32) -> Shape {
        let lerp = |a: f32, b: f32| a + (b - a) * progress;
        let (from, to) = (self.trigger, self.panel);
        Shape {
            x: lerp(from.x, to.x),
            y: lerp(from.y, to.y),
            w: lerp(from.w, to.w),
            h: lerp(from.h, to.h),
            r: lerp(from.r, to.r),
        }
    }

    /// The box around both, without the trigger.
    pub(super) fn around_trigger(self) -> SvgPath {
        let (a, b) = (self.trigger, self.panel);
        let (left, top) = (a.x.min(b.x), a.y.min(b.y));
        let (right, bottom) = ((a.x + a.w).max(b.x + b.w), (a.y + a.h).max(b.y + b.h));
        // Traced the other way round, so that the trigger is a hole in it.
        let outside = SvgPath::builder()
            .move_to(left, top)
            .line_to(left, bottom)
            .line_to(right, bottom)
            .line_to(right, top)
            .close();
        a.trace(outside).build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::size;

    fn shapes(side: Side, align: Align) -> Shapes {
        let (trigger, panel) = (size(px(100.), px(40.)), size(px(200.), px(120.)));
        Shapes::new(trigger, panel, side, align, px(14.), px(16.))
    }

    #[test]
    fn the_trigger_is_beside_the_panel() {
        let at = |side, align| shapes(side, align).trigger.origin();
        assert_eq!(at(Side::Bottom, Align::Start), point(px(0.), px(-54.)));
        assert_eq!(at(Side::Bottom, Align::End), point(px(100.), px(-54.)));
        assert_eq!(at(Side::Top, Align::Center), point(px(50.), px(134.)));
    }

    #[test]
    fn it_grows_from_the_trigger_into_the_panel() {
        let shapes = shapes(Side::Bottom, Align::Start);
        assert_eq!(shapes.at(0.), shapes.trigger);
        assert_eq!(shapes.at(1.), shapes.panel);
        let half = shapes.at(0.5);
        assert_eq!((half.y, half.w, half.h), (-27., 150., 80.));
    }
}

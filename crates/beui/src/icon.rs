//! Icons drawn as strokes, so that they scale and can be animated.

pub mod lucide;

use crate::vector::{Placement, Stroke, SvgPath, drawing};
use gpui::{
    App, Hsla, IntoElement, Pixels, RenderOnce, StyleRefinement, Styled, Window, prelude::*, px,
};

/// Outlines in a 24 by 24 box, as Lucide draws its icons. All of Lucide is in [`lucide`]; make
/// your own with [`Icon::new`].
///
/// It takes the text color and is 16px by default: `lucide::CHECK.size_4()`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Icon {
    pub(crate) paths: &'static [&'static str],
}

impl Icon {
    /// An icon of your own from SVG path data, one entry for each path, in a box of 24 by 24.
    /// Malformed data panics when it is drawn.
    pub const fn new(paths: &'static [&'static str]) -> Self {
        Self { paths }
    }

    /// The icon's SVG path data, for components that animate its strokes one by one.
    pub const fn paths(&self) -> &'static [&'static str] {
        self.paths
    }

    /// The icon with no size, to set one with `Styled`. It takes no room until it has one.
    pub fn element(self) -> IconElement {
        IconElement {
            icon: self,
            stroke: 2.,
            fill: None,
            trim: (0., 1.),
            rotate: 0.,
            style: StyleRefinement::default(),
        }
    }

    /// The icon at `size` CSS pixels.
    pub fn px(self, size: f32) -> IconElement {
        self.element().size(px(size))
    }

    /// Tailwind's `size-3`.
    pub fn size_3(self) -> IconElement {
        self.px(12.)
    }

    /// Tailwind's `size-3.5`, 14 pixels.
    pub fn size_3p5(self) -> IconElement {
        self.px(14.)
    }

    /// Tailwind's `size-4`, 16 pixels, which an icon also has if you give it no size.
    pub fn size_4(self) -> IconElement {
        self.px(16.)
    }

    /// Tailwind's `size-5`, 20 pixels.
    pub fn size_5(self) -> IconElement {
        self.px(20.)
    }
}

impl IntoElement for Icon {
    type Element = <IconElement as IntoElement>::Element;

    fn into_element(self) -> Self::Element {
        self.size_4().into_element()
    }
}

/// An [`Icon`] with a size. `Styled` applies to it: `.text_color(..)` colors it, which otherwise is
/// that of the text around it.
#[derive(IntoElement)]
pub struct IconElement {
    icon: Icon,
    stroke: f32,
    fill: Option<Hsla>,
    trim: (f32, f32),
    rotate: f32,
    style: StyleRefinement,
}

impl IconElement {
    /// Lucide's `strokeWidth`, in the icon's 24 unit box. 2 by default.
    pub fn stroke_width(mut self, width: f32) -> Self {
        self.stroke = width;
        self
    }

    /// Fills the outlines too, like `fill="currentColor"`.
    pub fn filled(mut self, color: impl Into<Hsla>) -> Self {
        self.fill = Some(color.into());
        self
    }

    /// Draws part of every stroke, as fractions of its length.
    pub fn trim(mut self, start: f32, end: f32) -> Self {
        self.trim = (start, end);
        self
    }

    /// Degrees clockwise around the centre.
    pub fn rotate(mut self, degrees: f32) -> Self {
        self.rotate = degrees;
        self
    }
}

impl Styled for IconElement {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for IconElement {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            icon,
            stroke,
            fill,
            trim,
            rotate,
            style,
        } = self;
        let color = style.text.color;
        let mut canvas = drawing(move |bounds, window, _| {
            // GPUI drops what is out of sight, but only once the strokes are made, which is what costs.
            let reach = bounds.dilate(bounds.size.width);
            if !reach.intersects(&window.content_mask().bounds) {
                return;
            }
            let at = Placement::fit(bounds, 24., 24.).rotated(rotate);
            let color = color.unwrap_or_else(|| window.text_style().color);
            for path in icon.paths.iter().map(|data| SvgPath::parse(data)) {
                if let Some(fill) = fill {
                    path.fill(at, fill, window);
                }
                path.stroke(
                    Stroke::round(stroke).trim(trim.0, trim.1),
                    at,
                    color,
                    window,
                );
            }
        })
        .flex_none()
        .size(Pixels::from(16.));
        canvas.style().refine(&style);
        canvas
    }
}

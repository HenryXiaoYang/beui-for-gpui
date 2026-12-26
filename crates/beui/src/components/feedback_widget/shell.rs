//! The shell that grows out of the button, and where that puts what is in it.
//!
//! `motion` draws a growing box as its new layout under a scale, from the box it had before. Only
//! the corners' radius and the panel's content are kept from stretching, so the border, the shadow
//! and the button stretch along. Places here are from the corner that everything hangs on.

use super::{INSET, TRIGGER};
use crate::{
    interaction::BoundsTracker,
    prelude::*,
    theme::Theme,
    vector::{Placement, SvgPath, SvgPathBuilder, drawing},
};
use gpui::{Bounds, Div, Element, GlobalElementId, InspectorElementId, LayoutId, Size, Style};
use std::panic::Location;

#[derive(Clone, Copy)]
pub struct Shell {
    /// The size it has in the layout.
    pub layout: [f32; 2],
    /// The size it is drawn at.
    pub shown: [f32; 2],
    pub radius: f32,
    /// Whether it hangs on its bottom right corner, or its bottom left one.
    pub right: bool,
}

impl Shell {
    fn stretch(&self) -> [f32; 2] {
        std::array::from_fn(|i| self.shown[i] / self.layout[i])
    }

    fn still(&self) -> bool {
        self.layout == self.shown
    }

    /// How much smaller lengths without a direction are drawn.
    pub fn shrink(&self) -> f32 {
        let [x, y] = self.stretch();
        (x * y).sqrt()
    }

    /// The top left corner of a box of this size.
    fn corner(&self, [width, height]: [f32; 2]) -> [f32; 2] {
        [if self.right { -width } else { 0. }, -height]
    }

    /// Where the layout puts the panel's content.
    pub fn content_place(&self) -> [f32; 2] {
        self.corner(self.layout).map(|side| side + INSET)
    }

    /// A box in the frame, which begins inside the drawn border.
    pub fn place(&self, [left, top]: [f32; 2], [width, height]: [f32; 2]) -> Div {
        let [x, y] = self.corner(self.shown);
        let [border_x, border_y] = self.stretch();
        div()
            .absolute()
            .left(px(left - x - border_x))
            .top(px(top - y - border_y))
            .w(px(width))
            .h(px(height))
    }

    fn trigger_corner(&self) -> [f32; 2] {
        // It covers the shell's border too, on the side away from the corner.
        let [x, y] = self.corner(self.layout);
        [if self.right { x - 1. } else { x + 1. }, y - 1.]
    }

    pub fn at_trigger(&self, trigger: impl IntoElement) -> Div {
        self.place(self.trigger_corner(), [TRIGGER; 2])
            .child(trigger)
    }

    /// The button, which stretches with the shell, moved sideways in it.
    pub fn stretched(&self, trigger: impl IntoElement, shift: f32) -> crate::Effect {
        let [x, y] = self.stretch();
        let [left, top] = self.trigger_corner();
        effect(trigger)
            .transform(
                crate::Transform::new()
                    .translate(shift * x, 0.)
                    .scale_xy(x, y),
            )
            .origin(-left / TRIGGER, -top / TRIGGER)
    }

    /// The panel's content, scaled around the middle of the panel and moved sideways. It doesn't
    /// stretch, but how it is moved does.
    pub fn moved(
        &self,
        content: impl IntoElement,
        at: [f32; 2],
        size: [f32; 2],
        scale: f32,
        shift: f32,
    ) -> crate::Effect {
        let stretch = self.stretch();
        let origin = self.scale_origin(at, size);
        effect(content)
            .transform(
                crate::Transform::new()
                    .translate(shift * stretch[0], 0.)
                    .scale(scale),
            )
            .origin(origin[0], origin[1])
    }

    fn scale_origin(&self, at: [f32; 2], size: [f32; 2]) -> [f32; 2] {
        let (place, stretch) = (self.content_place(), self.stretch());
        std::array::from_fn(|i| {
            let middle = (place[i] + size[i] / 2.) * stretch[i];
            (middle - at[i]) / size[i].max(1.)
        })
    }

    pub fn shadow(&self) -> Div {
        let [left, top] = self.corner(self.layout);
        let [x, y] = self.stretch();
        let black = gpui::black().opacity(0.1);
        let radius = self.radius / self.shrink().max(0.01);
        let cast = div().relative().size_full().child(box_shadow(
            px(radius),
            [
                shadow(0., 10., 15., -3., black),
                shadow(0., 4., 6., -4., black),
            ],
        ));
        div()
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(self.layout[0]))
            .h(px(self.layout[1]))
            .child(
                effect(cast)
                    .transform(crate::Transform::new().scale_xy(x, y))
                    .origin(if self.right { 1. } else { 0. }, 1.),
            )
    }

    /// The box itself with `children` in it, cut off at its round corners.
    pub fn frame(
        &self,
        bounds: BoundsTracker,
        children: impl Iterator<Item = Div>,
        theme: &Theme,
    ) -> Div {
        let [left, top] = self.corner(self.shown);
        let [width, height] = self.shown;
        let [x, y] = self.stretch();
        let (fill, line) = (theme.background, theme.border);
        let radius = self.radius.min(width / 2.).min(height / 2.);
        let surface = if self.still() {
            div()
                .cover()
                .rounded(px(radius))
                .border_1()
                .border_color(line)
                .bg(fill)
                .into_any_element()
        } else {
            drawing(move |bounds, window, _| {
                let at = Placement::at(bounds.origin, 1.);
                let outer = [0., 0., width, height];
                let radii = [radius; 2];
                let path = rounded(SvgPath::builder(), outer, radii, true);
                path.build().fill(at, fill, window);
                let inner = [x, y, width - 2. * x, height - 2. * y];
                let hole = [radius - x, radius - y].map(|radius| radius.max(0.));
                let path = rounded(SvgPath::builder(), outer, radii, true);
                let path = rounded(path, inner, hole, false);
                path.build().fill(at, line, window);
            })
            .cover()
            .into_any_element()
        };
        // The effect cuts it off, after what is in it has moved.
        let content = div().size_full().relative();
        div()
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(width))
            .h(px(height))
            .occlude()
            .child(bounds.probe())
            .child(surface)
            .child(
                div()
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .w(px((width - 2. * x).max(0.)))
                    .h(px((height - 2. * y).max(0.)))
                    .child(
                        effect(content.children(children))
                            .rounded(px((radius - x.min(y)).max(0.)))
                            .clip(),
                    ),
            )
    }
}

/// Adds a box with round corners. One that is not `clockwise` cuts a hole.
fn rounded(
    path: SvgPathBuilder,
    [left, top, width, height]: [f32; 4],
    [x, y]: [f32; 2],
    clockwise: bool,
) -> SvgPathBuilder {
    let (right, bottom) = (left + width, top + height);
    if clockwise {
        path.move_to(left + x, top)
            .line_to(right - x, top)
            .arc_to(x, y, false, true, [right, top + y])
            .line_to(right, bottom - y)
            .arc_to(x, y, false, true, [right - x, bottom])
            .line_to(left + x, bottom)
            .arc_to(x, y, false, true, [left, bottom - y])
            .line_to(left, top + y)
            .arc_to(x, y, false, true, [left + x, top])
    } else {
        path.move_to(left + x, top)
            .arc_to(x, y, false, false, [left, top + y])
            .line_to(left, bottom - y)
            .arc_to(x, y, false, false, [left + x, bottom])
            .line_to(right - x, bottom)
            .arc_to(x, y, false, false, [right, bottom - y])
            .line_to(right, top + y)
            .arc_to(x, y, false, false, [right - x, top])
    }
    .close()
}

/// An element that has been laid out already.
pub struct Laid {
    child: AnyElement,
    size: Size<Pixels>,
}

impl Laid {
    pub fn new(child: AnyElement, size: Size<Pixels>) -> Self {
        Self { child, size }
    }
}

impl Element for Laid {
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
            size: self.size.map(Into::into),
            flex_shrink: 0.,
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
        self.child.prepaint_at(bounds.origin, window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where Chrome draws the left edge of the content, from the window's left edge, where the
    /// corner is 487 pixels in.
    fn left(shell: Shell, at: f32, content: [f32; 2], scale: f32, shift: f32) -> f32 {
        let [origin, _] = shell.scale_origin([at, 0.], content);
        487. + at + origin * content[0] * (1. - scale) + shift * shell.stretch()[0]
    }

    #[test]
    fn content_is_where_chrome_has_it_as_the_panel_opens_and_closes() {
        let content = [302., 202.];
        let opening = Shell {
            layout: [320., 220.],
            shown: [48., 48.],
            radius: 40.,
            right: true,
        };
        let at = opening.content_place()[0];
        assert!((left(opening, at, content, 0.97, 40.) - 190.61).abs() < 0.01);
        let closing = Shell {
            layout: [48., 48.],
            shown: [253.9, 178.2],
            radius: 25.,
            right: true,
        };
        let progress = (320. - 253.9) / 272.;
        let at = -311. + 272. * progress;
        let shown = left(closing, at, content, 0.994777, 6.96371);
        assert!((shown - 283.31).abs() < 0.02, "{shown}");
    }

    #[test]
    fn a_shell_on_the_left_grows_to_the_right() {
        let shell = Shell {
            layout: [320., 220.],
            shown: [320., 220.],
            radius: 20.,
            right: false,
        };
        assert_eq!(shell.content_place(), [9., -211.]);
        assert_eq!(shell.corner(shell.shown), [0., -220.]);
    }
}

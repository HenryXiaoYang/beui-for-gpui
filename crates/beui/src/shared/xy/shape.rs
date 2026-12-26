//! Boxes at exact positions. GPUI moves a `div`'s edges to device pixels, which shows in what
//! moves slowly.

use crate::{
    prelude::*,
    vector::{Placement, SvgPath, SvgPathBuilder, drawing},
};

/// Adds a box with rounded corners, `rx` across and `ry` down.
pub(crate) fn rounded_rect(
    path: SvgPathBuilder,
    [x, y, w, h]: [f32; 4],
    [rx, ry]: [f32; 2],
) -> SvgPathBuilder {
    path.move_to(x + rx, y)
        .line_to(x + w - rx, y)
        .arc_to(rx, ry, false, true, [x + w, y + ry])
        .line_to(x + w, y + h - ry)
        .arc_to(rx, ry, false, true, [x + w - rx, y + h])
        .line_to(x + rx, y + h)
        .arc_to(rx, ry, false, true, [x, y + h - ry])
        .line_to(x, y + ry)
        .arc_to(rx, ry, false, true, [x + rx, y])
        .close()
}

/// A background for its positioned parent, with corners of `radius` or as round as they can be.
pub(crate) fn backdrop(color: impl Into<Hsla>, radius: f32) -> impl IntoElement {
    let color = color.into();
    drawing(move |bounds, window, _| {
        let [w, h] = [bounds.size.width, bounds.size.height].map(f32::from);
        let radius = radius.min(w / 2.).min(h / 2.);
        rounded_rect(SvgPath::builder(), [0., 0., w, h], [radius; 2])
            .build()
            .fill(Placement::at(bounds.origin, 1.), color, window);
    })
    .cover()
}

//! Boxes at exact positions. GPUI moves a `div`'s edges to device pixels, which shows in what
//! moves slowly.

use crate::{
    prelude::*,
    vector::{Placement, SvgPath, drawing},
};

/// A background for its positioned parent, with corners of `radius` or as round as they can be.
pub(crate) fn backdrop(color: impl Into<Hsla>, radius: f32) -> impl IntoElement {
    let color = color.into();
    drawing(move |bounds, window, _| {
        let [w, h] = [bounds.size.width, bounds.size.height].map(f32::from);
        let radius = radius.min(w / 2.).min(h / 2.);
        SvgPath::builder()
            .rounded_rect([0., 0., w, h], [radius; 2])
            .build()
            .fill(Placement::at(bounds.origin, 1.), color, window);
    })
    .cover()
}

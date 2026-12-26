//! Boxes with rounded corners, as paths.

use crate::vector::SvgPathBuilder;

/// Adds the outline of a box, given as `x, y, width, height`, clockwise. The radii start at the
/// top left corner and go round the same way.
pub(crate) fn rounded(
    path: SvgPathBuilder,
    [x, y, w, h]: [f32; 4],
    radii: [f32; 4],
) -> SvgPathBuilder {
    let most = (w / 2.).min(h / 2.).max(0.);
    let [tl, tr, br, bl] = radii.map(|r| r.clamp(0., most));
    let (right, bottom) = (x + w, y + h);
    path.move_to(x + tl, y)
        .line_to(right - tr, y)
        .arc_to(tr, tr, false, true, [right, y + tr])
        .line_to(right, bottom - br)
        .arc_to(br, br, false, true, [right - br, bottom])
        .line_to(x + bl, bottom)
        .arc_to(bl, bl, false, true, [x, bottom - bl])
        .line_to(x, y + tl)
        .arc_to(tl, tl, false, true, [x + tl, y])
        .close()
}

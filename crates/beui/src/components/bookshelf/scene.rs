//! A book as three flat faces. GPUI has no 3D space, so every face carries the whole matrix from
//! its own plane to the shelf's.

use super::BookshelfBook;
use crate::{Transform, prelude::*};
use gpui::{FontFallbacks, ObjectFit, Rgba, img, linear_color_stop, linear_gradient};

const PERSPECTIVE: f32 = 1600.;

/// Applies `inner` around `origin`, like CSS `transform-origin`.
fn around(origin: [f32; 3], inner: Transform) -> Transform {
    let [x, y, z] = origin;
    Transform::new()
        .translate_3d(x, y, z)
        .then(inner)
        .translate_3d(-x, -y, -z)
}

/// The shelf's box, and how much it is scaled down to fit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Frame {
    pub width: f32,
    pub height: f32,
    pub fit: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Dimensions {
    pub thickness: f32,
    pub cover: f32,
    pub height: f32,
}

/// Where a book is on its way between the shelf and the viewer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pose {
    /// From the middle of the shelf.
    pub x: f32,
    /// Up, toward the viewer, and tipped by its top in degrees.
    pub pull: [f32; 3],
    /// Toward the mouse, around x and y in degrees.
    pub tilt: [f32; 2],
    /// Right, toward the viewer, and around y in degrees.
    pub turn: [f32; 3],
}

/// From the planes of a book's faces to the frame.
#[derive(Clone, Copy, Debug)]
pub(super) struct Planes {
    pub spine: Transform,
    pub cover: Transform,
    pub shadow: Transform,
    /// How far a point of the shadow is in front of the spine and of the cover. It is behind the
    /// book where neither is above zero: a turning book reaches back through the shadow's plane.
    shadow_before: [Slope; 2],
}

impl Planes {
    pub fn new(frame: Frame, book: Dimensions, pose: Pose, shadow_scale: f32, flat: bool) -> Self {
        let Dimensions {
            thickness,
            cover,
            height,
        } = book;
        let middle = height / 2.;
        let shelf = Transform::new()
            .translate(frame.width / 2., frame.height / 2.)
            .scale(frame.fit)
            .perspective(PERSPECTIVE)
            .translate(pose.x, -middle);
        let [lift, depth, tip] = pose.pull;
        let pulled = shelf.then(around(
            [thickness / 2., height, 0.],
            Transform::new().translate_3d(0., lift, depth).rotate_x(tip),
        ));
        let tilted = around(
            [cover / 2., middle, 0.],
            Transform::new()
                .rotate_x(pose.tilt[0])
                .rotate_y(pose.tilt[1]),
        );
        let [right, forward, angle] = pose.turn;
        let turned = tilted.then(around(
            [thickness / 2., middle, -cover / 2.],
            Transform::new()
                .translate_3d(right, 0., forward)
                .rotate_y(angle),
        ));
        let board = if flat {
            Transform::new()
        } else {
            Transform::new().translate(thickness, 0.).rotate_y(90.)
        };
        let shadow_before = [turned, turned.then(board)].map(|face| {
            // A face that is turned away isn't drawn.
            if !flat && pulled.then(face).faces_viewer() {
                before(&face, book, shadow_scale)
            } else {
                [0., 0., -1.]
            }
        });
        let turned = pulled.then(turned);
        Self {
            // The spine is laid out lying down, because its text runs along it.
            spine: turned.translate(thickness, 0.).rotate(90.),
            cover: turned.then(board),
            // A hair behind the plane of the turned cover.
            shadow: pulled.translate(0., height - SHADOW_RISE).then(around(
                [cover / 2., SHADOW / 2., 0.],
                Transform::new()
                    .translate_3d(0., 0., SHADOW_DEPTH)
                    .scale_xy(shadow_scale, 1.),
            )),
            shadow_before,
        }
    }

    fn shadow_shows_before(&self, book: Dimensions) -> bool {
        let corners = [0., book.cover].map(|x| [0., SHADOW].map(|y| [x, y]));
        corners.as_flattened().iter().any(|[x, y]| {
            let mut faces = self.shadow_before.iter();
            faces.any(|[a, b, c]| a * x + b * y + c > 0.)
        })
    }
}

const SHADOW_DEPTH: f32 = -2.;
/// How much of the shadow is above the bottom of the book.
const SHADOW_RISE: f32 = 12.;

/// `a * x + b * y + c`.
type Slope = [f32; 3];

/// How far a point of the shadow is in front of the plane of a face.
fn before(face: &Transform, book: Dimensions, shadow_scale: f32) -> Slope {
    let rows = face.matrix();
    let [nx, ny, nz] = [0, 1, 2].map(|row| rows[row][2]);
    let [x, y, z] = [0, 1, 2].map(|row| rows[row][3]);
    let left = book.cover / 2. * (1. - shadow_scale);
    let top = book.height - SHADOW_RISE;
    let corner = nx * (left - x) + ny * (top - y) + nz * (SHADOW_DEPTH - z);
    [nx * shadow_scale, ny, corner]
}

/// Room for the focus outline around a face.
const MARGIN: f32 = 4.;

impl Frame {
    /// The scale to lay out faces at, so that each fits in the frame. GPUI clips what is painted
    /// before it is transformed, and would cut a long spine, which lies down, in a narrow frame.
    pub fn draft(&self, book: Dimensions) -> f32 {
        let longest = book.height.max(book.cover);
        let across = (self.width - 2. * MARGIN) / longest;
        let down = (self.height - 2. * MARGIN) / book.height;
        across.min(down).clamp(0.05, 1.)
    }
}

/// Puts an element that is laid out at `draft` times `width` by `height` in its plane.
fn face(
    element: gpui::Div,
    [width, height]: [f32; 2],
    draft: f32,
    plane: Transform,
    opacity: f32,
    frame: Frame,
) -> crate::Effect {
    let (width, height) = (width * draft, height * draft);
    let (x, y) = plane.apply(0., 0.).unwrap_or_default();
    let inside = |at: f32, size: f32, room: f32| at.min(room - size - MARGIN).max(MARGIN).round();
    let (left, top) = (
        inside(x, width, frame.width),
        inside(y, height, frame.height),
    );
    let element = element
        .absolute()
        .left(px(left))
        .top(px(top))
        .w(px(width))
        .h(px(height));
    let to_frame = Transform::new()
        .translate(-left, -top)
        .then(plane)
        .scale(1. / draft);
    effect(element)
        .origin(0., 0.)
        .transform(to_frame)
        .opacity(opacity)
        .backface_hidden()
}

const SHADOW: f32 = 28.;

/// CSS `radial-gradient(closest-side, rgba(0,0,0,0.42), rgba(0,0,0,0))`, where it is behind or in
/// front of both faces.
const POOL: &str = "
fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let at = vec3<f32>(p, 1.0);
    let before = max(dot(uniforms[0].xyz, at), dot(uniforms[1].xyz, at)) > 0.0;
    if before == (uniforms[0].w > 0.5) { return vec4<f32>(0.0); }
    let from_middle = length((p - size * 0.5) / (size * 0.5));
    return vec4<f32>(0.0, 0.0, 0.0, 0.42 * clamp(1.0 - from_middle, 0.0, 1.0));
}";

/// A soft pool under the open book, which spreads as it comes off the shelf. This is the part
/// behind the book or the one in front of it, if there is any.
pub(super) fn shadow(
    book: Dimensions,
    planes: &Planes,
    opacity: f32,
    behind: bool,
    frame: Frame,
) -> Option<crate::Effect> {
    if opacity <= 0. || (!behind && !planes.shadow_shows_before(book)) {
        return None;
    }
    let draft = frame.draft(book);
    let faces = planes
        .shadow_before
        .map(|[a, b, c]| [a / draft, b / draft, c, f32::from(u8::from(behind))]);
    let pool = crate::shader(POOL).uniforms(faces).size_full();
    let size = [book.cover, SHADOW];
    Some(face(
        div().child(pool),
        size,
        draft,
        planes.shadow,
        opacity,
        frame,
    ))
}

/// The cloth: a color under a gradient of black and white, in a box with rounded corners.
/// Uniforms are the color, the radii of the box from the top left, whether the gradient runs from
/// the bottom to the top instead of left to right, and its stops as position, white, alpha.
const CLOTH: &str = "
fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let radii = uniforms[1];
    let q = p - size * 0.5;
    let row = select(radii.xy, radii.wz, q.y > 0.0);
    let r = select(row.x, row.y, q.x > 0.0);
    let d = abs(q) - size * 0.5 + r;
    let outside = length(max(d, vec2<f32>(0.0))) + min(max(d.x, d.y), 0.0) - r;
    let inside = clamp(0.5 - outside / px, 0.0, 1.0);
    let at = select(p.x / size.x, 1.0 - p.y / size.y, uniforms[2].x > 0.5);
    var tint = vec2<f32>(uniforms[3].y * uniforms[3].z, uniforms[3].z);
    for (var i = 3; i < 6; i++) {
        let a = uniforms[i];
        let b = uniforms[i + 1];
        let t = clamp((at - a.x) / (b.x - a.x), 0.0, 1.0);
        if at >= a.x {
            tint = mix(vec2<f32>(a.y * a.z, a.z), vec2<f32>(b.y * b.z, b.z), t);
        }
    }
    let base = vec4<f32>(uniforms[0].rgb * uniforms[0].a, uniforms[0].a);
    return (vec4<f32>(vec3<f32>(tint.x), tint.y) + base * (1.0 - tint.y)) * inside;
}";

/// Position, whether white or black, and alpha.
type Stops = [[f32; 3]; 4];
/// Rounded: a dark rim on each edge and a soft highlight.
const SPINE_CLOTH: Stops = [
    [0., 0., 0.28],
    [0.28, 1., 0.14],
    [0.55, 1., 0.],
    [1., 0., 0.22],
];
/// The hinge: the board folds into the spine a few pixels in from the edge.
const COVER_CLOTH: Stops = [
    [0., 0., 0.35],
    [0.03, 1., 0.1],
    [0.05, 0., 0.12],
    [0.09, 0., 0.],
];

fn cloth(color: Hsla, radii: Radii, upward: bool, stops: Stops) -> impl IntoElement {
    let Rgba { r, g, b, a } = color.into();
    let direction = [f32::from(u8::from(upward)), 0., 0., 0.];
    let stops = stops.map(|[at, white, alpha]| [at, white, alpha, 0.]);
    crate::shader(CLOTH)
        .uniforms([[r, g, b, a], radii, direction].into_iter().chain(stops))
        .cover()
}

/// What a face needs besides its place.
#[derive(Clone, Copy)]
pub(super) struct Finish {
    pub text: Hsla,
    /// How dark it is, turned away from the viewer.
    pub shade: f32,
    pub opacity: f32,
    /// The color of the outline while the book has the focus.
    pub outline: Option<Hsla>,
    /// See [`Frame::draft`]. Everything on a face is this much smaller.
    pub draft: f32,
}

/// Top left, top right, bottom right, bottom left.
type Radii = [f32; 4];

fn rounded(element: gpui::Div, radii: Radii, grow: f32) -> gpui::Div {
    let [tl, tr, br, bl] = radii.map(|radius| px(radius + grow));
    element
        .rounded_tl(tl)
        .rounded_tr(tr)
        .rounded_br(br)
        .rounded_bl(bl)
}

/// The shade and outline, over everything else on a face.
fn finished(face: gpui::Div, radii: Radii, finish: Finish) -> gpui::Div {
    let shade = rounded(div().cover(), radii, 0.).bg(alpha(gpui::black(), finish.shade));
    face.when(finish.shade > 0., |face| face.child(shade))
        .when_some(finish.outline, |face, color| {
            let margin = MARGIN * finish.draft;
            let outline = div().absolute().inset(px(-margin)).border(px(margin / 2.));
            face.child(rounded(outline, radii, margin).border_color(color))
        })
}

fn serif(element: gpui::Div) -> gpui::Div {
    let mut element = element.font_family("Georgia");
    let fallbacks = [
        "Cambria",
        "Times New Roman",
        "Times",
        // What Linux has.
        "Liberation Serif",
        "Noto Serif",
        "DejaVu Serif",
    ];
    let fallbacks = fallbacks.map(String::from);
    element.text_style().font_fallbacks = Some(FontFallbacks::from_fonts(fallbacks.into()));
    element
}

fn author(name: &SharedString, finish: Finish) -> (gpui::Div, crate::text::Text) {
    let name = text(name.to_uppercase()).tracking(0.14);
    let color = alpha(finish.text, 0.75);
    (div().type_ratio(11. * finish.draft).text_color(color), name)
}

pub(super) fn spine(
    book: &BookshelfBook,
    size: Dimensions,
    plane: Transform,
    finish: Finish,
    frame: Frame,
) -> crate::Effect {
    let unit = |length: f32| px(length * finish.draft);
    let radii = [2. * finish.draft; 4];
    let line = || {
        let color = alpha(finish.text, 0.3);
        div().absolute().top_0().bottom_0().w(unit(1.)).bg(color)
    };
    let lying = div()
        .flex()
        .items_center()
        .px(unit(12.))
        .text_color(finish.text)
        .child(cloth(book.color, radii, true, SPINE_CLOTH))
        .child(line().left(unit(8.)))
        .child(line().right(unit(8.)))
        .children(book.author.as_ref().map(|name| {
            let (element, name) = author(name, finish);
            let longest = (size.height - 24.).max(0.) * 0.3;
            element
                // Browsers center vertical lines on the middle of the letters, not on the baseline.
                .relative()
                .top(unit(-0.5))
                .max_w(unit(longest))
                .min_w_0()
                .overflow_hidden()
                .child(name.truncate())
        }))
        .child(
            serif(div())
                .ml(unit(12.))
                .flex_1()
                .min_w_0()
                // It cuts the tails of a "y", as beUI does.
                .overflow_hidden()
                .type_px(14. * finish.draft, 14. * finish.draft)
                .child(text(book.title.clone()).truncate()),
        );
    let along = [size.height, size.thickness];
    face(
        finished(lying, radii, finish),
        along,
        finish.draft,
        plane,
        finish.opacity,
        frame,
    )
}

pub(super) fn cover(
    book: &BookshelfBook,
    size: Dimensions,
    plane: Transform,
    finish: Finish,
    frame: Frame,
) -> crate::Effect {
    let radii = [2., 3., 3., 2.].map(|radius| radius * finish.draft);
    let clear = gpui::transparent_black();
    let board = div().text_color(finish.text);
    let board = match &book.cover_image {
        Some(source) => {
            let mut picture = img(source.clone()).cover().size_full();
            picture = picture.object_fit(ObjectFit::Cover);
            let [tl, tr, br, bl] = radii.map(px);
            let picture = picture
                .rounded_tl(tl)
                .rounded_tr(tr)
                .rounded_br(br)
                .rounded_bl(bl);
            board
                .child(rounded(div().cover(), radii, 0.).bg(book.color))
                .child(picture)
                .child(cloth(clear, radii, false, COVER_CLOTH))
        }
        None => board
            .flex()
            .flex_col()
            .justify_between()
            .p(px(20. * finish.draft))
            .child(cloth(book.color, radii, false, COVER_CLOTH))
            .child(
                serif(div())
                    .type_px(20. * finish.draft, 25. * finish.draft)
                    .child(text(book.title.clone()).line_clamp(4)),
            )
            .children(book.author.as_ref().map(|name| {
                let (element, name) = author(name, finish);
                element.child(name)
            })),
    };
    let flat = [size.cover, size.height];
    face(
        finished(board, radii, finish),
        flat,
        finish.draft,
        plane,
        finish.opacity,
        frame,
    )
}

/// Fades the ends of the shelf, for books that are cut off there.
pub(super) fn faded_ends() -> impl IntoElement {
    let black = gpui::black();
    let end = |angle: f32| {
        div().h_full().w(px(28.)).bg(linear_gradient(
            angle,
            linear_color_stop(alpha(black, 0.), 0.),
            linear_color_stop(black, 1.),
        ))
    };
    div()
        .size_full()
        .flex()
        .child(end(90.))
        .child(div().h_full().flex_1().bg(black))
        .child(end(270.))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Frame = Frame {
        width: 800.,
        height: 364.,
        fit: 1.,
    };
    const BOOK: Dimensions = Dimensions {
        thickness: 40.,
        cover: 204.,
        height: 300.,
    };

    fn pose(x: f32, turn: [f32; 3]) -> Pose {
        Pose {
            x,
            pull: [0.; 3],
            tilt: [0.; 2],
            turn,
        }
    }

    /// Where the cover passes through the shadow, `y` below the shadow's top.
    fn crossing(pose: Pose, y: f32) -> f32 {
        let planes = Planes::new(FRAME, BOOK, pose, 1., false);
        let [a, b, c] = planes.shadow_before[1];
        -(b * y + c) / a
    }

    fn open(tilt: [f32; 2]) -> Pose {
        let turn = (BOOK.cover - BOOK.thickness) / 2.;
        Pose {
            tilt,
            ..pose(0., [turn, turn, -90.])
        }
    }

    #[test]
    fn a_tilted_cover_cuts_the_shadow_along_a_slope() {
        // Turned around y alone it passes through straight down, 2 pixels behind its middle.
        let straight = open([0., 2.]);
        let x = BOOK.cover / 2. + 2. / 2_f32.to_radians().tan();
        assert!((crossing(straight, 0.) - x).abs() < 0.1);
        assert!((crossing(straight, SHADOW) - x).abs() < 0.1);
        // Tipped as well, each row of the shadow comes through somewhere else.
        let tipped = open([-0.5, 2.]);
        let slope = 0.5_f32.to_radians().tan() / 2_f32.to_radians().sin();
        let across = (crossing(tipped, SHADOW) - crossing(tipped, 0.)).abs();
        assert!((across - slope * SHADOW).abs() < 0.1, "{across}");
    }

    #[test]
    fn the_shadow_of_an_upright_book_is_behind_it() {
        let upright = Planes::new(FRAME, BOOK, open([0.; 2]), 1., false);
        assert!(!upright.shadow_shows_before(BOOK));
        let flat = Planes::new(FRAME, BOOK, open([0., 5.]), 1., true);
        assert!(!flat.shadow_shows_before(BOOK));
    }

    fn close(a: Option<(f32, f32)>, b: (f32, f32)) {
        let a = a.unwrap();
        assert!(
            (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01,
            "{a:?} {b:?}"
        );
    }

    #[test]
    fn a_closed_spine_lies_flat_on_the_shelf() {
        let planes = Planes::new(FRAME, BOOK, pose(-100., [0.; 3]), 1., false);
        // Its text starts at the top, and its lines are stacked from the right.
        close(planes.spine.apply(0., 0.), (340., 32.));
        close(planes.spine.apply(300., 40.), (300., 332.));
        assert!(planes.spine.faces_viewer());
    }

    #[test]
    fn faces_are_laid_out_inside_the_frame() {
        assert_eq!(FRAME.draft(BOOK), 1.);
        let narrow = Frame {
            width: 158.,
            ..FRAME
        };
        assert_eq!(narrow.draft(BOOK), 0.5);
        let low = Frame {
            height: 98.,
            ..FRAME
        };
        assert_eq!(low.draft(BOOK), 0.3);
    }

    #[test]
    fn covers_show_on_the_left_of_the_middle_only() {
        let side = |x| {
            let planes = Planes::new(FRAME, BOOK, pose(x, [0.; 3]), 1., false);
            planes.cover.faces_viewer()
        };
        assert!(side(-300.));
        assert!(!side(100.));
    }

    #[test]
    fn a_turned_cover_fills_its_slot() {
        let turn = (BOOK.cover - BOOK.thickness) / 2.;
        let planes = Planes::new(FRAME, BOOK, pose(0., [turn, turn, -90.]), 1., false);
        close(planes.cover.apply(0., 0.), (400., 32.));
        close(planes.cover.apply(204., 300.), (604., 332.));
        assert!(!planes.spine.faces_viewer());
    }
}

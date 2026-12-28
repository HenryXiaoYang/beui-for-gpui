//! Renders real scenes and checks pixels, so these need a GPU.
#![cfg(all(
    any(target_os = "macos", target_os = "windows", target_os = "linux"),
    feature = "test-support"
))]

use beui_enhance::{BlendMode, Filter, Snapshot, Transform, effect, shader, snapshot};
use gpui::{
    AnyElement, Context, Div, HeadlessAppContext, IntoElement, ParentElement as _, Render,
    Styled as _, Window, WindowHandle, black, deferred, div, prelude::*, px, rgb, size,
    transparent_black, white,
};
use std::sync::Arc;

type Build = Box<dyn Fn() -> AnyElement>;

struct Root(Build);

impl Render for Root {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().bg(white()).child((self.0)())
    }
}

/// A 100x100 white window at scale factor 1 with `build` in it.
fn render(build: impl Fn() -> AnyElement + 'static) -> image::RgbaImage {
    let mut cx = beui_enhance::headless_app(Arc::new(()));
    let window = cx
        .open_window(size(px(100.), px(100.)), |_, cx| {
            cx.new(|_| Root(Box::new(build)))
        })
        .unwrap();
    cx.simulate_window_scale_factor_change(window.into(), 1.);
    cx.run_until_parked();
    cx.capture_screenshot(window.into()).unwrap()
}

fn square(x: f32, y: f32, side: f32, color: u32) -> Div {
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .size(px(side))
        .bg(rgb(color))
}

#[track_caller]
fn assert_pixel(image: &image::RgbaImage, x: u32, y: u32, color: u32) {
    let [r, g, b, _] = image.get_pixel(x, y).0;
    let expected = [color >> 16, color >> 8, color].map(|c| c as u8);
    let close = [r, g, b]
        .iter()
        .zip(expected)
        .all(|(a, b)| a.abs_diff(b) <= 2);
    assert!(
        close,
        "({x}, {y}) is {:02x?}, not {expected:02x?}",
        [r, g, b]
    );
}

#[test]
fn transform_moves_the_whole_layer() {
    let image = render(|| {
        effect(square(10., 10., 20., 0xff0000).child(square(5., 5., 5., 0x0000ff)))
            .transform(Transform::new().translate(40., 0.))
            .into_any_element()
    });
    assert_pixel(&image, 20, 20, 0xffffff);
    assert_pixel(&image, 52, 12, 0xff0000);
    assert_pixel(&image, 57, 17, 0x0000ff);
}

#[test]
fn opacity_fades_overlapping_children_as_one() {
    let image = render(|| {
        effect(square(10., 10., 40., 0xff0000).child(square(10., 10., 20., 0x0000ff)))
            .opacity(0.5)
            .into_any_element()
    });
    assert_pixel(&image, 12, 12, 0xff8080);
    assert_pixel(&image, 30, 30, 0x8080ff);
}

/// GPUI gives layers that don't touch the same draw orders.
#[test]
fn separate_layers_keep_their_own_content() {
    let image = render(|| {
        let half = |x: f32, color: u32| {
            div()
                .absolute()
                .left(px(x))
                .size(px(50.))
                .overflow_hidden()
                .child(effect(square(10., 10., 20., color)).opacity(0.5))
        };
        div()
            .child(half(0., 0xff0000))
            .child(half(50., 0x0000ff))
            .into_any_element()
    });
    assert_pixel(&image, 20, 20, 0xff8080);
    assert_pixel(&image, 70, 20, 0x8080ff);
}

/// No texture is as high as this content.
#[test]
fn an_effect_around_a_long_scrolled_list_shows_what_is_in_sight() {
    let long = || square(0., -20000., 100., 0xff0000).h(px(40000.));
    let same = "fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> { return sample(p); }";
    let image = render(move || {
        effect(long())
            .shader(same, [])
            .transform(Transform::new().translate(50., 0.))
            .into_any_element()
    });
    assert_pixel(&image, 40, 50, 0xffffff);
    assert_pixel(&image, 60, 50, 0xff0000);
    let image = render(move || {
        effect(long())
            .backdrop(Filter::Blur(4.))
            .mask(div().size_full().bg(black()))
            .into_any_element()
    });
    assert_pixel(&image, 50, 50, 0xff0000);
}

#[test]
fn a_backdrop_in_a_huge_blur_reads_only_what_is_there() {
    let image = render(|| {
        let glass = effect(square(10., 10., 20., 0xff0000)).backdrop(Filter::Invert(1.));
        effect(div().size_full().child(glass))
            .blur(6000.)
            .into_any_element()
    });
    assert_pixel(&image, 50, 50, 0xffffff);
}

/// GPUI shows every pixel that a clip touches.
#[test]
fn an_effect_fills_a_clip_that_ends_between_pixels() {
    let image = render(|| {
        let list = effect(div().child(square(0., 20., 10., 0xff0000))).opacity(0.5);
        gpui::canvas(
            move |_, window, cx| {
                let mut list = list.into_any_element();
                list.prepaint_as_root(
                    Default::default(),
                    size(px(50.), px(50.)).into(),
                    window,
                    cx,
                );
                list
            },
            |_, mut list, window, cx| {
                let bounds = gpui::Bounds::new(Default::default(), size(px(50.), px(20.4)));
                window.with_content_mask(Some(gpui::ContentMask { bounds }), |window| {
                    list.paint(window, cx)
                });
            },
        )
        .into_any_element()
    });
    assert_pixel(&image, 5, 20, 0xff8080);
    assert_pixel(&image, 5, 21, 0xffffff);
}

#[test]
fn layers_nest_and_keep_paint_order() {
    let image = render(|| {
        div()
            .child(square(0., 0., 60., 0x00ff00))
            .child(
                effect(
                    square(10., 10., 40., 0xff0000)
                        .child(effect(square(10., 10., 20., 0x0000ff)).opacity(0.5)),
                )
                .transform(Transform::new().translate(5., 0.)),
            )
            .child(square(40., 40., 10., 0x000000))
            .into_any_element()
    });
    assert_pixel(&image, 5, 5, 0x00ff00);
    assert_pixel(&image, 17, 12, 0xff0000);
    assert_pixel(&image, 30, 30, 0x800080);
    assert_pixel(&image, 45, 45, 0x000000);
}

#[test]
fn mask_multiplies_alpha() {
    let image = render(|| {
        effect(square(0., 0., 40., 0xff0000))
            .mask(div().w(px(20.)).h_full().bg(black()))
            .into_any_element()
    });
    assert_pixel(&image, 10, 10, 0xff0000);
    assert_pixel(&image, 30, 10, 0xffffff);
}

#[test]
fn clip_rounds_children() {
    let image = render(|| {
        effect(square(0., 0., 40., 0xff0000).child(square(0., 0., 40., 0x0000ff)))
            .rounded(px(20.))
            .clip()
            .into_any_element()
    });
    assert_pixel(&image, 20, 20, 0x0000ff);
    assert_pixel(&image, 2, 2, 0xffffff);
}

/// The way around `overflow_hidden`, which cuts the panel first so that its blur fades out at 50.
#[test]
fn clip_cuts_a_blurred_child_after_the_blur() {
    let image = render(|| {
        let panel = effect(square(20., 0., 80., 0x000000)).blur(4.);
        effect(div().size(px(50.)).child(panel))
            .clip()
            .into_any_element()
    });
    assert_pixel(&image, 48, 40, 0x000000);
    assert_pixel(&image, 49, 40, 0x000000);
    assert_pixel(&image, 50, 40, 0xffffff);
}

/// The layers before it leave two textures: one for its own content, and one for its backdrop.
#[test]
fn a_blurred_backdrop_shows_nothing_of_an_earlier_layer() {
    let image = render(|| {
        let earlier = effect(square(0., 0., 40., 0xff0000)).opacity(0.5);
        let earlier = effect(div().child(earlier)).opacity(0.5);
        let glass = square(60., 60., 33., 0xffffff).bg(transparent_black());
        let glass = effect(glass).backdrop(Filter::Blur(12.));
        div().child(earlier).child(glass).into_any_element()
    });
    for at in [60, 76, 92] {
        assert_pixel(&image, at, 92, 0xffffff);
        assert_pixel(&image, 92, at, 0xffffff);
    }
}

#[test]
fn backdrop_filters_what_is_behind_only() {
    let image = render(|| {
        div()
            .child(square(0., 0., 100., 0xff0000))
            .child(
                effect(square(20., 20., 40., 0xffffff).bg(transparent_black()))
                    .backdrop(Filter::Invert(1.)),
            )
            .into_any_element()
    });
    assert_pixel(&image, 40, 40, 0x00ffff);
    assert_pixel(&image, 80, 80, 0xff0000);
}

/// As in CSS, where moving something doesn't hide the page from what is in it.
#[test]
fn a_backdrop_in_a_moved_layer_is_what_is_behind_that_layer() {
    let glass = |x| {
        effect(square(x, 10., 20., 0xffffff).bg(transparent_black())).backdrop(Filter::Invert(1.))
    };
    let image = render(move || {
        div()
            .child(square(0., 0., 100., 0xff0000))
            .child(
                effect(
                    div()
                        .child(square(0., 10., 20., 0x0000ff))
                        .child(glass(10.))
                        .child(square(25., 10., 5., 0x00ff00)),
                )
                .transform(Transform::new().translate(40., 30.)),
            )
            .into_any_element()
    });
    // The page behind the glass, its neighbour in the layer, and what lies on the glass.
    assert_pixel(&image, 62, 50, 0x00ffff);
    assert_pixel(&image, 55, 50, 0xffff00);
    assert_pixel(&image, 67, 42, 0x00ff00);
    assert_pixel(&image, 45, 50, 0x0000ff);
    assert_pixel(&image, 15, 15, 0xff0000);
}

#[test]
fn blend_mode_mixes_with_what_is_behind() {
    let image = render(|| {
        div()
            .child(square(0., 0., 100., 0xffff00))
            .child(effect(square(20., 20., 40., 0x00ffff)).blend(BlendMode::Multiply))
            .into_any_element()
    });
    assert_pixel(&image, 40, 40, 0x00ff00);
}

/// Wide blurs run at a lower resolution, which must not shift or dim them.
#[test]
fn a_wide_blur_stays_centred() {
    let image = render(|| {
        effect(square(20., 20., 60., 0x000000))
            .blur(20.)
            .into_any_element()
    });
    let at = |x, y| image.get_pixel(x, y).0[0] as i32;
    for d in [5, 15, 30] {
        assert!(
            (at(d, 50) - at(99 - d, 50)).abs() <= 3,
            "asymmetric across at {d}"
        );
        assert!(
            (at(50, d) - at(50, 99 - d)).abs() <= 3,
            "asymmetric down at {d}"
        );
    }
    // Two standard normal integrals: erf(30 / (20 * sqrt 2))^2 = 0.7506 of black.
    assert!((at(50, 50) - 64).abs() <= 4, "centre is {}", at(50, 50));
}

#[test]
fn shader_fills_its_box_in_css_pixels() {
    const LEFT_HALF: &str = "fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
        return select(uniforms[1], uniforms[0], p.x < size.x * 0.5);
    }";
    let image = render(|| {
        shader(LEFT_HALF)
            .uniforms([[1., 0., 0., 1.], [0., 0., 1., 1.]])
            .size(px(40.))
            .into_any_element()
    });
    assert_pixel(&image, 10, 10, 0xff0000);
    assert_pixel(&image, 30, 10, 0x0000ff);
    assert_pixel(&image, 50, 10, 0xffffff);
}

/// Red moves by one uniform and blue by another, as in an SVG `feDisplacementMap` per channel.
#[test]
fn a_layer_shader_reads_the_child_anywhere() {
    const SPLIT: &str = "fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
        let red = sample(p - uniforms[0].xy);
        let blue = sample(p - uniforms[0].zw);
        return vec4<f32>(red.r, 0.0, blue.b, max(red.a, blue.a));
    }";
    let image = render(|| {
        effect(div().size(px(80.)).child(square(20., 20., 20., 0xffffff)))
            .shader(SPLIT, [[10., 0., 0., 30.]])
            .into_any_element()
    });
    assert_pixel(&image, 25, 30, 0xffffff);
    assert_pixel(&image, 35, 30, 0xff0000);
    assert_pixel(&image, 25, 60, 0x0000ff);
    assert_pixel(&image, 95, 95, 0xffffff);
}

/// They compile at the same time, and the frame waits for them.
#[test]
fn a_frame_shows_every_shader_it_is_the_first_to_use() {
    const RED: &str = "fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
        return vec4<f32>(1.0, 0.0, 0.0, 1.0);
    }";
    const BLUE: &str = "fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
        return vec4<f32>(0.0, 0.0, 1.0, 1.0);
    }";
    const HALF: &str = "fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
        return vec4<f32>(select(0.0, 1.0, p.x < size.x * 0.5));
    }";
    let image = render(|| {
        let at = |x: f32| div().absolute().left(px(x)).size(px(20.));
        div()
            .child(at(0.).child(shader(RED).size_full()))
            .child(at(20.).child(shader("nonsense").size_full()))
            .child(effect(at(40.).bg(black())).shader(RED, []))
            .child(effect(at(60.).child(shader(BLUE).size_full())).mask(shader(HALF).size_full()))
            .child(at(80.).child(shader(RED).size_full()))
            .into_any_element()
    });
    for (x, color) in [
        (10, 0xff0000),
        (30, 0xffffff),
        (50, 0xff0000),
        (65, 0x0000ff),
        (75, 0xffffff),
        (90, 0xff0000),
    ] {
        assert_pixel(&image, x, 10, color);
    }
}

/// More numbers than Direct3D allows as constants.
#[test]
fn a_shader_reads_a_large_table() {
    let rows: String = (0..100)
        .map(|y| {
            let row: String = (0..100).map(|x| format!("{}u,", y * 100 + x)).collect();
            format!("array({row}),")
        })
        .collect();
    let source = format!(
        "const TABLE = array<array<u32, 100>, 100>({rows});
        fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {{
            let at = vec2<i32>(floor(p));
            let known = TABLE[at.y][at.x] == u32(at.y * 100 + at.x);
            return vec4<f32>(select(1.0, 0.0, known), select(0.0, 1.0, known), 0.0, 1.0);
        }}"
    );
    let image = render(move || shader(source.clone()).size_full().into_any_element());
    for (x, y) in [(0, 0), (99, 0), (37, 58), (0, 99), (99, 99)] {
        assert_pixel(&image, x, y, 0x00ff00);
    }
}

#[test]
fn a_layer_shader_that_samples_in_place_changes_nothing() {
    const SAME: &str = "fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> { return sample(p); }";
    let content = || square(10.3, 10.6, 30.5, 0x3366cc).rounded(px(7.));
    let plain = render(move || content().into_any_element());
    let shaded = render(move || effect(content()).shader(SAME, []).into_any_element());
    for (x, y, pixel) in plain.enumerate_pixels() {
        let [r, g, b, _] = pixel.0.map(u32::from);
        assert_pixel(&shaded, x, y, r << 16 | g << 8 | b);
    }
}

#[test]
fn a_layer_shader_samples_between_pixels_and_nothing_outside() {
    // The left half of the box shows the child's left edge, the right half what is beyond it.
    const EDGES: &str = "fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
        if p.x < 0.0 || p.x > size.x { return vec4<f32>(0.0); }
        return sample(vec2<f32>(select(-900.0, 0.0, p.x < size.x * 0.5), size.y * 0.5));
    }";
    let image = render(|| {
        effect(square(20., 20., 40., 0x000000))
            .shader(EDGES, [])
            .into_any_element()
    });
    assert_pixel(&image, 30, 40, 0x808080);
    assert_pixel(&image, 50, 40, 0xffffff);
}

#[test]
fn a_broken_layer_shader_leaves_the_child() {
    let image = render(|| {
        effect(square(0., 0., 40., 0xff0000))
            .shader("nonsense", [])
            .into_any_element()
    });
    assert_pixel(&image, 20, 20, 0xff0000);
}

/// The mask has to cover the backdrop, which is all there is to see here.
#[test]
fn a_mask_applies_to_the_backdrop_of_an_empty_child() {
    let image = render(|| {
        div()
            .child(square(0., 0., 100., 0xff0000))
            .child(
                effect(div().absolute().left(px(60.)).top(px(60.)).size(px(40.)))
                    .backdrop(Filter::Invert(1.))
                    .mask(div().w(px(20.)).h_full().bg(black())),
            )
            .into_any_element()
    });
    assert_pixel(&image, 70, 90, 0x00ffff);
    assert_pixel(&image, 90, 90, 0xff0000);
    assert_pixel(&image, 50, 90, 0xff0000);
}

/// A window that shows its old frame through a mask after it changed.
struct Page {
    color: u32,
    old: Option<Snapshot>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // The picture's box starts at (20, 20), and the picture still lines up with the window.
        let old = self.old.as_ref().map(|old| {
            let corner = old.picture().absolute().left(px(20.)).top(px(20.));
            effect(corner).mask(div().w(px(40.)).h_full().bg(black()))
        });
        div()
            .size_full()
            .bg(rgb(self.color))
            .child(square(30., 30., 10., self.color ^ 0xffffff))
            .children(old.map(deferred))
    }
}

/// Opens a red page, then turns it blue and keeps the red one as a picture.
fn changed_page() -> (HeadlessAppContext, WindowHandle<Page>) {
    let mut cx = beui_enhance::headless_app(Arc::new(()));
    let page = Page {
        color: 0xff0000,
        old: None,
    };
    let window = cx
        .open_window(size(px(100.), px(100.)), |_, cx| cx.new(|_| page))
        .unwrap();
    cx.simulate_window_scale_factor_change(window.into(), 1.);
    cx.run_until_parked();
    cx.update_window(window.into(), |view, window, cx| {
        view.downcast::<Page>().unwrap().update(cx, |page, cx| {
            page.old = Some(snapshot(window));
            page.color = 0x0000ff;
            cx.notify();
        });
    })
    .unwrap();
    cx.run_until_parked();
    (cx, window)
}

#[test]
fn a_snapshot_shows_the_frame_before_a_change() {
    let (mut cx, window) = changed_page();
    let image = cx.capture_screenshot(window.into()).unwrap();
    assert_pixel(&image, 10, 50, 0x0000ff);
    assert_pixel(&image, 25, 25, 0xff0000);
    assert_pixel(&image, 30, 30, 0x00ffff);
    assert_pixel(&image, 39, 39, 0x00ffff);
    assert_pixel(&image, 40, 40, 0xff0000);
    assert_pixel(&image, 59, 99, 0xff0000);
    assert_pixel(&image, 60, 99, 0x0000ff);
}

#[test]
fn a_dropped_snapshot_disappears() {
    let (mut cx, window) = changed_page();
    cx.update_window(window.into(), |view, _, cx| {
        view.downcast::<Page>()
            .unwrap()
            .update(cx, |page, _| page.old = None);
    })
    .unwrap();
    let image = cx.capture_screenshot(window.into()).unwrap();
    assert_pixel(&image, 25, 25, 0x0000ff);
}

#[test]
fn a_snapshot_ends_when_the_window_is_resized() {
    let (mut cx, window) = changed_page();
    cx.update_window(window.into(), |_, window, _| {
        window.resize(size(px(120.), px(100.)));
    })
    .unwrap();
    // The test window tells GPUI about its size only with this.
    cx.simulate_window_scale_factor_change(window.into(), 1.);
    cx.run_until_parked();
    let image = cx.capture_screenshot(window.into()).unwrap();
    assert_eq!(image.width(), 120);
    assert_pixel(&image, 25, 25, 0x0000ff);
}

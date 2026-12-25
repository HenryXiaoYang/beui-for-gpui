//! Renders real scenes and checks pixels, so these need a GPU.
#![cfg(all(target_os = "macos", feature = "test-support"))]

use beui_enhance::{BlendMode, Filter, Transform, effect, shader};
use gpui::{
    AnyElement, Context, Div, IntoElement, ParentElement as _, Render, Styled as _,
    Window, black, div, prelude::*, px, rgb, size, transparent_black, white,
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
        .open_window(size(px(100.), px(100.)), |_, cx| cx.new(|_| Root(Box::new(build))))
        .unwrap();
    cx.simulate_window_scale_factor_change(window.into(), 1.);
    cx.run_until_parked();
    cx.capture_screenshot(window.into()).unwrap()
}

fn square(x: f32, y: f32, side: f32, color: u32) -> Div {
    div().absolute().left(px(x)).top(px(y)).size(px(side)).bg(rgb(color))
}

#[track_caller]
fn assert_pixel(image: &image::RgbaImage, x: u32, y: u32, color: u32) {
    let [r, g, b, _] = image.get_pixel(x, y).0;
    let expected = [color >> 16, color >> 8, color].map(|c| c as u8);
    let close = [r, g, b].iter().zip(expected).all(|(a, b)| a.abs_diff(b) <= 2);
    assert!(close, "({x}, {y}) is {:02x?}, not {expected:02x?}", [r, g, b]);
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
        div().child(half(0., 0xff0000)).child(half(50., 0x0000ff)).into_any_element()
    });
    assert_pixel(&image, 20, 20, 0xff8080);
    assert_pixel(&image, 70, 20, 0x8080ff);
}

#[test]
fn layers_nest_and_keep_paint_order() {
    let image = render(|| {
        div()
            .child(square(0., 0., 60., 0x00ff00))
            .child(
                effect(square(10., 10., 40., 0xff0000).child(
                    effect(square(10., 10., 20., 0x0000ff)).opacity(0.5),
                ))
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

#[test]
fn backdrop_filters_what_is_behind_only() {
    let image = render(|| {
        div()
            .child(square(0., 0., 100., 0xff0000))
            .child(effect(square(20., 20., 40., 0xffffff).bg(transparent_black())).backdrop(Filter::Invert(1.)))
            .into_any_element()
    });
    assert_pixel(&image, 40, 40, 0x00ffff);
    assert_pixel(&image, 80, 80, 0xff0000);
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
    let image = render(|| effect(square(20., 20., 60., 0x000000)).blur(20.).into_any_element());
    let at = |x, y| image.get_pixel(x, y).0[0] as i32;
    for d in [5, 15, 30] {
        assert!((at(d, 50) - at(99 - d, 50)).abs() <= 3, "asymmetric across at {d}");
        assert!((at(50, d) - at(50, 99 - d)).abs() <= 3, "asymmetric down at {d}");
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

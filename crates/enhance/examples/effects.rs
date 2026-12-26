//! Every effect once. `cargo run -p beui-enhance --example effects` opens a window, and with
//! `--features test-support` a path as argument saves an image instead.

use beui_enhance::{BlendMode, Filter, Transform, effect, shader};
use gpui::*;

struct Root;

fn card() -> Div {
    div()
        .w(px(160.))
        .h(px(80.))
        .rounded(px(12.))
        .bg(rgb(0xf5f5f5))
        .border_1()
        .border_color(rgb(0xd4d4d4))
        .flex()
        .items_center()
        .justify_center()
        .child("Continue")
}

fn stripes() -> Div {
    div().absolute().inset_0().flex().children((0..8).map(|i| {
        div()
            .w(px(25.))
            .h_full()
            .bg(rgb(if i % 2 == 0 { 0xe11d48 } else { 0x2563eb }))
    }))
}

const RADIAL: &str = "
fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let t = length((p - size * 0.5) / (size * 0.5));
    return mix(uniforms[0], uniforms[1], clamp(t, 0.0, 1.0));
}";

impl Render for Root {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let glass = div()
            .w(px(160.))
            .h(px(80.))
            .rounded(px(12.))
            .bg(rgba(0xffffff8c));
        let fade = div().size_full().bg(linear_gradient(
            180.,
            linear_color_stop(black(), 0.6),
            linear_color_stop(transparent_black(), 1.),
        ));
        let blue = || div().absolute().w(px(60.)).h(px(60.)).bg(rgb(0x2563eb));
        let tiles: Vec<AnyElement> = vec![
            effect(card())
                .transform(Transform::new().scale(0.97))
                .into_any_element(),
            effect(card())
                .transform(Transform::new().rotate(6.))
                .into_any_element(),
            effect(card()).blur(4.).into_any_element(),
            div()
                .relative()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(stripes())
                .child(
                    effect(glass)
                        .rounded(px(12.))
                        .backdrop(Filter::Blur(20.))
                        .backdrop(Filter::Saturate(1.6)),
                )
                .into_any_element(),
            effect(card())
                .transform(
                    Transform::new()
                        .perspective(600.)
                        .rotate_y(25.)
                        .rotate_x(10.),
                )
                .into_any_element(),
            effect(card().bg(rgb(0x171717)))
                .mask(fade)
                .into_any_element(),
            effect(card().relative().child(blue()))
                .opacity(0.5)
                .into_any_element(),
            effect(
                card()
                    .relative()
                    .overflow_hidden()
                    .child(blue().left(px(-20.)).top(px(-20.))),
            )
            .rounded(px(12.))
            .clip()
            .into_any_element(),
            div()
                .relative()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(stripes())
                .child(effect(card().bg(rgb(0xffd000))).blend(BlendMode::Difference))
                .into_any_element(),
            shader(RADIAL)
                .uniforms([[0.88, 0.11, 0.28, 1.], [0.15, 0.39, 0.92, 1.]])
                .w(px(160.))
                .h(px(80.))
                .into_any_element(),
        ];
        div()
            .size_full()
            .bg(white())
            .flex()
            .flex_wrap()
            .font_family("Helvetica")
            .text_size(px(14.))
            .line_height(px(20.))
            .text_color(black())
            .children(tiles.into_iter().map(|tile| {
                div()
                    .w(px(200.))
                    .h(px(120.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    .child(tile)
            }))
    }
}

fn main() {
    #[cfg(feature = "test-support")]
    if let Some(path) = std::env::args().nth(1) {
        let mut cx = beui_enhance::headless_app(std::sync::Arc::new(()));
        let window = cx
            .open_window(size(px(1000.), px(240.)), |_, cx| cx.new(|_| Root))
            .unwrap();
        cx.simulate_window_scale_factor_change(window.into(), 2.);
        cx.run_until_parked();
        cx.capture_screenshot(window.into())
            .unwrap()
            .save(path)
            .unwrap();
        return;
    }
    beui_enhance::application().run(|cx| {
        let bounds = Bounds::centered(None, size(px(1000.), px(240.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Root),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

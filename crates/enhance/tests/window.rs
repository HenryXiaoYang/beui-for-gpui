//! Opens a real window on Linux and asks the X server what became of it:
//! `xvfb-run cargo test -p beui-enhance --test window -- --ignored`

#![cfg(target_os = "linux")]

use beui_enhance::{Filter, effect};
use gpui::{
    AppContext as _, Bounds, Context, IntoElement, ParentElement as _, Render, Styled as _, Window,
    WindowBounds, WindowOptions, div, point, px, rgb, size,
};
use std::time::Duration;
use x11rb::{
    connection::Connection as _,
    protocol::{
        shape::{self, ConnectionExt as _},
        xproto::{ConnectionExt as _, CreateWindowAux, ImageFormat, WindowClass},
    },
    rust_connection::RustConnection,
};

const SIZE: u16 = 200;

struct Page;

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let inverted = effect(div().size_full()).backdrop(Filter::Invert(1.));
        div().size_full().bg(rgb(0x00ffff)).child(inverted)
    }
}

/// The color in the middle of the screen's top left window, as blue, green and red.
fn shown(x11: &RustConnection, root: u32) -> [u8; 3] {
    let middle = (SIZE / 2) as i16;
    let image = x11.get_image(ImageFormat::Z_PIXMAP, root, middle, middle, 1, 1, !0);
    image.unwrap().reply().unwrap().data[..3]
        .try_into()
        .unwrap()
}

const RED: [u8; 3] = [0, 0, 255];

#[test]
#[ignore = "opens a window"]
fn a_window_shows_effects_and_leaves_clicks_to_gpui() {
    beui_enhance::application().run(|cx| {
        let area = Bounds::new(point(px(0.), px(0.)), size(px(200.), px(200.)));
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(area)),
            focus: false,
            ..Default::default()
        };
        cx.open_window(options, |_, cx| cx.new(|_| Page)).detach();
        cx.spawn(async move |cx| {
            let pause = Duration::from_millis(1500);
            let wait = || cx.background_executor().timer(pause);
            wait().await;
            let (x11, screen) = x11rb::connect(None).unwrap();
            let screen = &x11.setup().roots[screen];
            let root = screen.root;
            assert_eq!(shown(&x11, root), RED, "the effect");

            let children = |of| x11.query_tree(of).unwrap().reply().unwrap().children;
            let layers: Vec<u32> = children(root).into_iter().flat_map(children).collect();
            assert_eq!(layers.len(), 1, "one window for the effects");
            let input = x11.shape_get_rectangles(layers[0], shape::SK::INPUT);
            let input = input.unwrap().reply().unwrap().rectangles;
            assert!(input.is_empty(), "it takes clicks at {input:?}");

            let cover = x11.generate_id().unwrap();
            let look = CreateWindowAux::new()
                .background_pixel(screen.white_pixel)
                .override_redirect(1);
            let class = WindowClass::INPUT_OUTPUT;
            x11.create_window(0, cover, root, 0, 0, SIZE, SIZE, 0, class, 0, &look)
                .unwrap();
            x11.map_window(cover).unwrap().check().unwrap();
            wait().await;
            assert_eq!(shown(&x11, root), [255; 3], "the cover");
            x11.destroy_window(cover).unwrap().check().unwrap();
            wait().await;
            assert_eq!(shown(&x11, root), RED, "after it was covered");
            cx.update(|cx| cx.quit());
        })
        .detach();
    });
}

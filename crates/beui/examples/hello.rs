//! The smallest app: `cargo run -p beui --example hello`.

use beui::{
    animated_toast_stack::{Toast, Toaster},
    button::Button,
    interaction::browser_focus,
    prelude::*,
};
use gpui::{Bounds, Context, Render, WindowBounds, WindowOptions};

struct Hello;

impl Render for Hello {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let root = div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .font_family(beui::font::SANS)
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(Button::new("save").label("Save").on_click(|_, _, cx| {
                Toast::success("Saved").show(cx);
            }))
            .child(Toaster::new("toasts"));
        browser_focus(root, window, cx)
    }
}

fn main() {
    beui::application().run(|cx| {
        beui::init(cx);
        let bounds = Bounds::centered(None, size(px(480.), px(320.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };
        cx.open_window(options, |_, cx| cx.new(|_| Hello))
            .detach_and_log_err(cx);
    });
}

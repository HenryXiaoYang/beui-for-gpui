use super::page::{fluid, page};
use crate::{color::oklch, font, prelude::*, shader, text::tracking};
use gpui::{Role, white};

page! {
    /// A 404 page whose code shows only in a spotlight that follows the pointer. With reduced
    /// motion all of it shows.
    ///
    /// ```
    /// # use beui::not_found::NotFoundSpotlight;
    /// NotFoundSpotlight::new("missing").on_home(|_, _, _| { /* go home */ });
    /// ```
    NotFoundSpotlight {}
}

const SPOTLIGHT: &str = "
fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let away = distance(p, uniforms[0].xy * size) / 220.0;
    return vec4<f32>(0.0, 0.0, 0.0, 1.0 - clamp((away - 0.25) / 0.47, 0.0, 1.0));
}
";

impl RenderOnce for NotFoundSpotlight {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.page.render(window, cx, |code, window, cx| {
            let size = fluid(80., 16., 160., window);
            let bounds = bounds_tracker("bounds", window, cx);
            // Fractions of the stage, which beUI takes as fractions of the code.
            let light = window.use_keyed_state("light", cx, |_, _| [0.5, 0.5]);
            let [x, y] = *light.read(cx);
            let label = || text(code.clone()).tracking(tracking::TIGHTER).nowrap();
            let bright = div()
                .id("heading")
                .role(Role::Heading)
                .aria_level(1)
                .aria_label(code.clone())
                .font_family(font::DISPLAY)
                .child(label());
            let bright = if motion::reduced_motion(cx) {
                bright.text_color(alpha(white(), 0.9)).into_any_element()
            } else {
                let mask = shader(SPOTLIGHT).uniforms([[x, y, 0., 0.]]);
                effect(bright.text_color(white()))
                    .mask(mask.size_full())
                    .into_any_element()
            };
            let stage = bounds.clone();
            div()
                .id("stage")
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .w_full()
                .max_w(px(576.))
                .aspect_ratio(16. / 9.)
                .overflow_hidden()
                .rounded(px(24.))
                .border_1()
                .border_color(cx.theme().border)
                .bg(oklch(0.145, 0., 0.))
                .semibold()
                .text_size(size)
                .line_height(size)
                .on_mouse_move(move |event, _, cx| {
                    let Some(inside) = stage.get(cx) else {
                        return;
                    };
                    let bounds = inside.dilate(px(1.));
                    let at = event.position - bounds.origin;
                    light.update(cx, |light, cx| {
                        *light = [at.x / bounds.size.width, at.y / bounds.size.height];
                        cx.notify();
                    });
                })
                .child(bounds.probe())
                .child(div().text_color(alpha(white(), 0.1)).child(label()))
                .child(
                    div()
                        .cover()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(bright),
                )
        })
    }
}

use super::page::page;
use crate::{
    Transform,
    color::oklch,
    in_sight::in_sight,
    prelude::*,
    text_animation::{TextReveal, TextRevealSplit},
};
use gpui::{Role, white};
use std::time::Duration;

page! {
    /// A 404 page as a terminal that types what went wrong.
    ///
    /// ```
    /// # use beui::not_found::NotFoundTerminal;
    /// NotFoundTerminal::new("missing").error("open: no such document");
    /// ```
    NotFoundTerminal { error: SharedString = "cd: no such file or directory: /page" }
}

impl NotFoundTerminal {
    /// What the terminal answers. "cd: no such file or directory: /page" by default.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = error.into();
        self
    }
}

/// Quicker than a [`TextReveal`]'s own, so that a line reads as typed.
const TYPING: Transition = Transition::spring(320., 30., 0.6);
const SIZE: f32 = 14.;
/// Stated where a line can't wrap, because GPUI rounds the heights it measures.
const LINE: f32 = SIZE * 1.625;

impl RenderOnce for NotFoundTerminal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let error = self.error;
        self.page.render(window, cx, |code, window, cx| {
            let bright = alpha(white(), 0.8);
            let line = |id: &'static str, line: SharedString, stagger, delay| {
                TextReveal::new(id, line)
                    .split(TextRevealSplit::Char)
                    .stagger(Duration::from_millis(stagger))
                    .delay(Duration::from_millis(delay))
                    .blur(6.)
                    .y_offset(px(0.))
                    .spring(TYPING)
            };
            let light = |color| div().size_3().rounded_full().bg(rgb(color));
            let bar = div()
                .flex()
                .items_center()
                .gap_1p5()
                .border_b_1()
                .border_color(alpha(white(), 0.1))
                .px_4()
                .py_3()
                .child(light(0xff5f57))
                .child(light(0xfebc2e))
                .child(light(0x28c840))
                .child(
                    div()
                        .ml_2()
                        .type_xs()
                        .text_color(alpha(white(), 0.4))
                        .child(text("~/beui")),
                );
            let lines = div()
                .flex()
                .flex_col()
                .gap_1p5()
                .p_4()
                .mono()
                .type_px(SIZE, LINE)
                .text_color(bright)
                .child(line("command", "$ cd /page".into(), 18, 0).h(px(LINE)))
                .child(line("error", error, 12, 450).text_color(rgb(0xff5f57)))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .h(px(LINE))
                        .child(
                            line("status", format!("$ status {code}").into(), 18, 1100)
                                .role(Role::Heading),
                        )
                        .child(caret(bright, window, cx)),
                );
            div()
                .relative()
                .w_full()
                .max_w(px(448.))
                .rounded(px(12.))
                .border_1()
                .border_color(cx.theme().border)
                .bg(oklch(0.145, 0., 0.))
                .text_left()
                .child(
                    box_shadow(
                        px(12.),
                        [
                            shadow(0., 10., 15., -3., gpui::black().opacity(0.1)),
                            shadow(0., 4., 6., -4., gpui::black().opacity(0.1)),
                        ],
                    )
                    .border(1.),
                )
                .child(bar)
                .child(lines)
        })
    }
}

/// A block that fades in and out like Tailwind's `animate-pulse`.
fn caret(color: Hsla, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let still = motion::reduced_motion(cx);
    let opacity = if still {
        1.
    } else {
        let elapsed = motion::elapsed_exact("pulse", (), Some(0.), window, cx);
        let ease = Ease(0.4, 0., 0.6, 1.);
        motion::keyframes(&[1., 0.5, 1.], &[], ease, (elapsed / 2.).fract() as f32)
    };
    let mut style = window.text_style();
    style.font_family = crate::font::MONO.into();
    let font = window.text_system().resolve_font(&style.font());
    let digit = window.text_system().ch_advance(font, px(SIZE));
    let caret = div()
        .ml_1()
        .flex_none()
        .h(px(1.1 * SIZE))
        .w(digit.unwrap_or(px(0.6 * SIZE)) * 0.55)
        .bg(color);
    let caret = effect(caret)
        .transform(Transform::new().translate(0., 0.12 * SIZE))
        .opacity(opacity);
    in_sight(!still, caret)
}

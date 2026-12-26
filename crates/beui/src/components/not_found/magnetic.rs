use super::page::{code_size, fluid, page};
use crate::{button::magnetic::Magnetic, font, prelude::*, text::tracking};
use gpui::Role;
use unicode_segmentation::UnicodeSegmentation as _;

page! {
    /// A 404 page whose digits lean towards the pointer. With reduced motion they stand still.
    ///
    /// ```
    /// # use beui::not_found::NotFoundMagnetic;
    /// NotFoundMagnetic::new("missing").on_home(|_, _, _| { /* go home */ });
    /// ```
    NotFoundMagnetic {}
}

impl RenderOnce for NotFoundMagnetic {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.page.render(window, cx, |code, window, cx| {
            let size = fluid(80., 18., 192., window);
            let digits = code.graphemes(true).enumerate().map(|(nth, digit)| {
                let digit = text(digit.to_owned())
                    .tracking(tracking::TIGHTER)
                    .tabular()
                    .nowrap();
                div()
                    .flex_none()
                    .when(nth > 0, |this| this.ml(px(-8.)))
                    .child(Magnetic::new(nth, div().px_1().child(digit)).strength(0.6))
            });
            code_size(div(), size)
                .id("heading")
                .role(Role::Heading)
                .aria_level(1)
                .aria_label(code.clone())
                .flex()
                .items_center()
                .justify_center()
                .font_family(font::DISPLAY)
                .semibold()
                .text_color(cx.theme().foreground)
                .children(digits.collect::<Vec<_>>())
        })
    }
}

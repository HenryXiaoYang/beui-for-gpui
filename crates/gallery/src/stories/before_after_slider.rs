use beui::{Filter, before_after_slider::BeforeAfterSlider, prelude::*};
use gpui::{ObjectFit, img};

const PHOTO: &str =
    "https://images.unsplash.com/photo-1470770841072-f978cf4d019e?auto=format&fit=crop&w=1200&q=80";

pub fn story(_: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let photo = || img(PHOTO).size_full().object_fit(ObjectFit::Cover);
    let preview = div().w_full().max_w(px(576.)).px_4().py_6().child(
        BeforeAfterSlider::new("slider")
            .before(
                effect(photo())
                    .filter(Filter::Brightness(0.9))
                    .filter(Filter::Contrast(0.75))
                    .filter(Filter::Grayscale(1.)),
            )
            .after(photo()),
    );
    let locked = div().w_full().max_w(px(576.)).px_4().pb_6().child(
        BeforeAfterSlider::new("disabled")
            .disabled(true)
            .show_labels(false)
            .default_value(30.)
            .h_24()
            .before(div().size_full().bg(theme.foreground))
            .after(div().size_full().bg(theme.border)),
    );
    div()
        .w_full()
        .flex()
        .flex_col()
        .items_center()
        .child(preview)
        .child(locked)
        .into_any_element()
}

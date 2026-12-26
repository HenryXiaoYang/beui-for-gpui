use beui::{
    image_viewer::{ImageViewer, LightboxImage},
    prelude::*,
};

fn image(
    id: &'static str,
    photo: &'static str,
    alt: &'static str,
    caption: &'static str,
) -> LightboxImage {
    let url =
        format!("https://images.unsplash.com/{photo}?auto=format&fit=crop&w=1600&h=2000&q=85");
    LightboxImage::new(id, url, alt, 1600., 2000.).caption(caption)
}

pub fn story(_: &mut Window, cx: &mut App) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    let images = [
        image(
            "architecture",
            "photo-1511818966892-d7d671e672a2",
            "Sculptural architecture",
            "01 / Form and light",
        ),
        image(
            "landscape",
            "photo-1500530855697-b586d89ba3ee",
            "Open landscape",
            "02 / A little room to breathe",
        ),
        image(
            "workspace",
            "photo-1497366754035-f200968a6e72",
            "Light-filled workspace",
            "03 / Places to make things",
        ),
    ];
    let eyebrow = div()
        .mb_1()
        .type_ratio(11.)
        .medium()
        .text_color(muted)
        .child(text("COLLECTED MOMENTS").tracking(0.18));
    let title = div()
        .font_family(beui::font::DISPLAY)
        .type_lg()
        .medium()
        .child(text("Look a little closer.").tracking(-0.025));
    let small = |content: &'static str| div().type_xs().text_color(muted).child(text(content));
    div()
        .w_full()
        .max_w(px(576.))
        .child(
            div()
                .mb_5()
                .flex()
                .items_end()
                .justify_between()
                .gap_3()
                .child(div().child(eyebrow).child(title))
                .child(small("3 photographs")),
        )
        .child(ImageViewer::new("viewer", images).label("Collected photographs"))
        .child(small("Open a photograph. Swipe or use the arrows to explore.").mt_4())
        .into_any_element()
}

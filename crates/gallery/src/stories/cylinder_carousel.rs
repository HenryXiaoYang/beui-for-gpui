use beui::{
    cylinder_carousel::{CylinderCarousel, CylinderCarouselVariant},
    prelude::*,
    shader_background::*,
    tabs::{Tab, Tabs, TabsVariant},
};

type Slide = (&'static str, fn() -> (Shader, f32));

const SLIDES: [Slide; 8] = [
    ("dithering", || {
        let shader = Dithering::new()
            .color_back(rgb(0x1a1030))
            .color_front(rgb(0xb98cff));
        (shader.into(), 0.3)
    }),
    ("metaballs", || {
        let shader = Metaballs::new()
            .colors([0xe8e8ef, 0x8a8a9a, 0x1a1a22].map(rgb))
            .color_back(rgb(0xc9b9a8));
        (shader.into(), 0.4)
    }),
    ("warp", || {
        let shader = Warp::new().colors([0xc8ff00, 0x3a5a00, 0xc8ff00, 0x88bb00].map(rgb));
        (shader.into(), 0.4)
    }),
    ("god-rays", || {
        let shader = GodRays::new()
            .colors([0x6a7bff, 0x00114d].map(rgb))
            .color_back(rgb(0x000000));
        (shader.into(), 0.5)
    }),
    ("swirl", || {
        let shader = Swirl::new()
            .color_back(rgb(0x1a0000))
            .colors([0xffd1a8, 0xff6a3d, 0xb31a57].map(rgb));
        (shader.into(), 0.3)
    }),
    ("mesh-gradient", || {
        let shader = MeshGradient::new().colors([0xe0eaff, 0x241d9a, 0xf75092, 0x9f50d3].map(rgb));
        (shader.into(), 0.3)
    }),
    ("voronoi", || {
        let shader = Voronoi::new().colors([0xff8247, 0xffe53d].map(rgb));
        (shader.into(), 0.3)
    }),
    ("neuro-noise", || {
        let shader = NeuroNoise::new()
            .color_front(rgb(0xffffff))
            .color_mid(rgb(0x47a6ff))
            .color_back(rgb(0x000000));
        (shader.into(), 0.4)
    }),
];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let variant = window.use_keyed_state("variant", cx, |_, _| SharedString::from("concave"));
    let current = variant.read(cx).clone();
    let slides = SLIDES.map(|(name, slide)| {
        let (shader, speed) = slide();
        div()
            .size_full()
            .rounded_full()
            .border_1()
            .border_color(alpha(theme.border, 0.4))
            .child(
                ShaderBackground::new(name, shader)
                    .speed(speed)
                    .rounded_full(),
            )
    });
    let card = div()
        .w_full()
        .rounded(px(24.))
        .border_1()
        .border_color(alpha(theme.border, 0.6))
        .bg(alpha(theme.muted, 0.2))
        .py_6()
        .child(
            CylinderCarousel::new("carousel")
                .variant(if current == "convex" {
                    CylinderCarouselVariant::Convex
                } else {
                    CylinderCarouselVariant::Concave
                })
                .item_size(230.)
                .height(310.)
                .w_full()
                .children(slides),
        );
    div()
        .flex()
        .w_full()
        .flex_col()
        .items_center()
        .gap_4()
        .p_6()
        .child(
            Tabs::new("tabs")
                .value(current)
                .on_change(move |value, _, cx| variant.write(cx, value.clone()))
                .variant(TabsVariant::Segment)
                .tab(Tab::new("concave", "Concave"))
                .tab(Tab::new("convex", "Convex")),
        )
        .child(div().w_full().child(effect(card).rounded(px(24.)).clip()))
        .child(
            div()
                .type_xs()
                .text_color(theme.muted_foreground)
                .child(text("Drag, scroll or use arrow keys to roll")),
        )
        .into_any_element()
}

use beui::{
    prelude::*,
    shader_background::*,
    tabs::{Tab, Tabs},
};

const AUTOPLAY: f32 = 2.4;

type Variant = (&'static str, &'static str, fn() -> (Shader, Option<f32>));

const VARIANTS: [Variant; 27] = [
    ("mesh-gradient", "Mesh", || {
        let shader = MeshGradient::new()
            .colors([0xe0eaff, 0x241d9a, 0xf75092, 0x9f50d3].map(rgb))
            .distortion(0.8)
            .swirl(0.3);
        (shader.into(), Some(0.4))
    }),
    ("grain-gradient", "Grain", || {
        let shader = GrainGradient::new()
            .colors([0x7300ff, 0xeba8ff, 0x00bfff, 0x2a00ff].map(rgb))
            .color_back(rgb(0x000000))
            .softness(0.6);
        (shader.into(), Some(0.5))
    }),
    ("grain-sunset", "Grain: Sunset", || {
        let shader = GrainGradient::new()
            .colors([0xff7a00, 0xff2e93, 0xffce54, 0x8a2be2].map(rgb))
            .color_back(rgb(0x1a0500))
            .softness(0.7);
        (shader.into(), Some(0.4))
    }),
    ("grain-pastel", "Grain: Pastel", || {
        let shader = GrainGradient::new()
            .colors([0xffd6e8, 0xc9e4ff, 0xfff3c4, 0xd9c9ff].map(rgb))
            .color_back(rgb(0xffffff))
            .softness(0.85);
        (shader.into(), Some(0.3))
    }),
    ("mesh-aurora", "Mesh: Aurora", || {
        let shader = MeshGradient::new()
            .colors([0x00ffb2, 0x0072ff, 0xa200ff, 0x001a2c].map(rgb))
            .distortion(0.6)
            .swirl(0.5);
        (shader.into(), Some(0.3))
    }),
    ("mesh-citrus", "Mesh: Citrus", || {
        let shader = MeshGradient::new()
            .colors([0xfff200, 0xff8a00, 0xff3d00, 0xffe08a].map(rgb))
            .distortion(0.7)
            .swirl(0.4);
        (shader.into(), Some(0.5))
    }),
    ("warp", "Warp", || {
        let shader = Warp::new().colors([0x121212, 0x9470ff, 0x121212, 0x8838ff].map(rgb));
        (shader.into(), Some(0.4))
    }),
    ("waves", "Waves", || {
        let shader = Waves::new()
            .color_front(rgb(0xffbb00))
            .color_back(rgb(0x000000));
        (shader.into(), None)
    }),
    ("voronoi", "Voronoi", || {
        let shader = Voronoi::new().colors([0xff8247, 0xffe53d].map(rgb));
        (shader.into(), Some(0.3))
    }),
    ("swirl", "Swirl", || {
        let shader = Swirl::new()
            .color_back(rgb(0x180018))
            .colors([0xffd1d1, 0xff8a8a, 0x660000].map(rgb));
        (shader.into(), Some(0.2))
    }),
    ("dot-orbit", "Orbit", || {
        let shader = DotOrbit::new()
            .colors([0xffc96b, 0xff6200, 0xff2f00].map(rgb))
            .color_back(rgb(0x000000));
        (shader.into(), Some(0.6))
    }),
    ("dot-grid", "Grid", || {
        let shader = DotGrid::new()
            .color_back(rgb(0x000000))
            .color_fill(rgb(0xffffff))
            .color_stroke(rgb(0xffaa00));
        (shader.into(), None)
    }),
    ("smoke-ring", "Smoke", || {
        let shader = SmokeRing::new()
            .color_back(rgb(0x000000))
            .colors([rgb(0xffffff)]);
        (shader.into(), Some(0.3))
    }),
    ("static-radial-gradient", "Radial", || {
        let shader = StaticRadialGradient::new()
            .color_back(rgb(0x000000))
            .colors([0x00bbff, 0x00ffe1, 0xffffff].map(rgb));
        (shader.into(), None)
    }),
    ("neuro-noise", "Neuro", || {
        let shader = NeuroNoise::new()
            .color_front(rgb(0xffffff))
            .color_mid(rgb(0x47a6ff))
            .color_back(rgb(0x000000));
        (shader.into(), Some(0.4))
    }),
    ("water", "Water", || {
        let shader = Water::new()
            .color_back(rgb(0x909090))
            .color_highlight(rgb(0xffffff));
        (shader.into(), Some(0.4))
    }),
    ("metaballs", "Metaballs", || {
        let shader = Metaballs::new()
            .colors([0xff5cf4, 0x4d9eff, 0x000000].map(rgb))
            .color_back(rgb(0x000000));
        (shader.into(), Some(0.5))
    }),
    ("god-rays", "Rays", || {
        let shader = GodRays::new()
            .colors([0xffcc66, 0xff6a00].map(rgb))
            .color_back(rgb(0x000000));
        (shader.into(), Some(0.4))
    }),
    ("spiral", "Spiral", || (Spiral::new().into(), Some(0.4))),
    ("dithering", "Dither", || {
        let shader = Dithering::new()
            .color_back(rgb(0x000000))
            .color_front(rgb(0x00ff9d));
        (shader.into(), Some(0.4))
    }),
    ("pulsing-border", "Pulse", || {
        let shader = PulsingBorder::new()
            .colors([0x00e5ff, 0x7000ff, 0xff00c8].map(rgb))
            .color_back(rgb(0x000000));
        (shader.into(), Some(0.5))
    }),
    ("color-panels", "Panels", || {
        let shader = ColorPanels::new().colors([0xff3d68, 0xffb800, 0x3d7aff, 0x00ffb2].map(rgb));
        (shader.into(), Some(0.3))
    }),
    ("static-mesh-gradient", "Static Mesh", || {
        let shader =
            StaticMeshGradient::new().colors([0xff8a3d, 0xff3d9a, 0x3d5aff, 0x0a0a0a].map(rgb));
        (shader.into(), None)
    }),
    ("static-mesh-dusk", "Static Mesh: Dusk", || {
        let shader =
            StaticMeshGradient::new().colors([0x2b1055, 0x7597de, 0xf6a1c8, 0x0d0221].map(rgb));
        (shader.into(), None)
    }),
    ("radial-ember", "Radial: Ember", || {
        let shader = StaticRadialGradient::new()
            .color_back(rgb(0x0a0000))
            .colors([0xff5100, 0xffce00, 0x4a0000].map(rgb));
        (shader.into(), None)
    }),
    ("simplex-noise", "Simplex", || {
        let shader = SimplexNoise::new().colors([0xff6ec7, 0x6ec7ff, 0x000000].map(rgb));
        (shader.into(), Some(0.4))
    }),
    ("perlin-noise", "Perlin", || {
        let shader = PerlinNoise::new()
            .color_front(rgb(0x00ffd5))
            .color_back(rgb(0x000000));
        (shader.into(), Some(0.3))
    }),
];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let active = window.use_keyed_state("active", cx, |_, _| 0);
    let focus = window
        .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    let pointer = pointer("hover", window, cx);
    // Cycles through the variants until the pointer or the keyboard is in here.
    let paused =
        motion::reduced_motion(cx) || pointer.hovered || focus.contains_focused(window, cx);
    let shown = *active.read(cx);
    if !paused {
        let elapsed = motion::elapsed("autoplay", (shown, paused), None, window, cx);
        if elapsed >= AUTOPLAY - 1e-3 {
            active.update(cx, |active, cx| {
                *active = (shown + 1) % VARIANTS.len();
                cx.notify();
            });
        }
    }
    let shown = *active.read(cx);
    let (value, _, variant) = VARIANTS[shown];
    let (shader, speed) = variant();
    let mut background = ShaderBackground::new(value, shader);
    if let Some(speed) = speed {
        background = background.speed(speed);
    }

    let mut tabs = Tabs::new("tabs")
        .value(value)
        .on_change(move |value, _, cx| {
            let Some(picked) = VARIANTS.iter().position(|(id, ..)| *id == value.as_ref()) else {
                return;
            };
            active.update(cx, |active, cx| {
                *active = picked;
                cx.notify();
            });
        })
        .list_style(|style| style.flex_wrap().justify_center().gap_2().rounded(px(24.)));
    for (value, label, _) in VARIANTS {
        tabs = tabs.tab(Tab::new(value, label).px_4().py_2().type_sm());
    }

    pointer
        .track(div().id("preview"))
        .track_focus(&focus)
        .flex()
        .w_full()
        .max_w(px(672.))
        .flex_col()
        .gap_5()
        .p_6()
        .child(
            div()
                .relative()
                .h_80()
                .w_full()
                .rounded(px(16.))
                .border_1()
                .border_color(cx.theme().border)
                .child(
                    div()
                        .cover()
                        .child(effect(background).rounded(px(15.)).clip()),
                ),
        )
        .child(tabs)
        .into_any_element()
}

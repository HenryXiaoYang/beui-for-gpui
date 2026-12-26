use beui::{morphing_search::MorphingSearchChips, prelude::*, shader};

/// Tailwind's `rose-400` and so on as lightness, chroma and hue, because some are outside sRGB and
/// CSS only clips them after it has mixed them.
const ROSE_400: [f32; 3] = [0.712, 0.194, 13.428];
const ORANGE_300: [f32; 3] = [0.837, 0.128, 66.29];
const SKY_400: [f32; 3] = [0.746, 0.16, 232.661];
const BLUE_400: [f32; 3] = [0.707, 0.165, 254.624];
const EMERALD_400: [f32; 3] = [0.765, 0.177, 163.223];
const TEAL_300: [f32; 3] = [0.855, 0.138, 181.071];
const AMBER_300: [f32; 3] = [0.879, 0.169, 91.605];
const ROSE_300: [f32; 3] = [0.81, 0.117, 11.638];
const PINK_400: [f32; 3] = [0.718, 0.202, 349.761];
const SKY_300: [f32; 3] = [0.828, 0.111, 230.318];

const TILES: [[[f32; 3]; 2]; 6] = [
    [ROSE_400, ORANGE_300],
    [SKY_400, BLUE_400],
    [EMERALD_400, TEAL_300],
    [AMBER_300, ROSE_300],
    [PINK_400, ROSE_300],
    [TEAL_300, SKY_300],
];

/// `linear-gradient(to bottom right in oklab, ..)` in a box with corners of 16px.
const GRADIENT: &str = "
fn to_oklab(c: vec3<f32>) -> vec3<f32> {
    let hue = radians(c.z);
    return vec3<f32>(c.x, c.y * cos(hue), c.y * sin(hue));
}

fn from_oklab(c: vec3<f32>) -> vec3<f32> {
    let m = vec3<f32>(
        c.x + 0.39633778 * c.y + 0.21580376 * c.z,
        c.x - 0.105561346 * c.y - 0.06385417 * c.z,
        c.x - 0.08948418 * c.y - 1.2914855 * c.z,
    );
    let l = m * m * m;
    let rgb = clamp(vec3<f32>(
        dot(l, vec3<f32>(4.0767417, -3.3077116, 0.23096994)),
        dot(l, vec3<f32>(-1.268438, 2.6097574, -0.34131938)),
        dot(l, vec3<f32>(-0.0041960863, -0.7034186, 1.7076147)),
    ), vec3<f32>(0.0), vec3<f32>(1.0));
    return select(1.055 * pow(rgb, vec3<f32>(1.0 / 2.4)) - 0.055, rgb * 12.92, rgb <= vec3<f32>(0.0031308));
}

fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let t = clamp((p.x / size.x + p.y / size.y) * 0.5, 0.0, 1.0);
    let a = uniforms[0];
    let b = uniforms[1];
    let alpha = mix(a.a, b.a, t);
    let lab = mix(to_oklab(a.rgb) * a.a, to_oklab(b.rgb) * b.a, t) / alpha;
    let q = abs(p - size * 0.5) - size * 0.5 + 16.0;
    let edge = length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - 16.0;
    return vec4<f32>(from_oklab(lab), 1.0) * alpha * clamp(0.5 - edge / px, 0.0, 1.0);
}";

pub fn story(_: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let tile = |[from, to]: [[f32; 3]; 2]| {
        shader(GRADIENT)
            .size_full()
            .uniforms([[from[0], from[1], from[2], 0.4], [to[0], to[1], to[2], 0.3]])
    };
    let row = |tiles: &[[[f32; 3]; 2]]| {
        let tiles = tiles.iter().map(|colors| {
            div()
                .relative()
                .flex_1()
                .h_full()
                .child(div().cover().child(tile(*colors)))
        });
        div().flex().flex_1().gap_3().children(tiles)
    };
    div()
        .relative()
        .flex()
        .h(px(440.))
        .w_full()
        .max_w(px(672.))
        .flex_col()
        .justify_end()
        .items_center()
        .overflow_hidden()
        .rounded_3xl()
        .border_1()
        .border_color(theme.border)
        .bg(alpha(theme.muted, 0.4))
        .p_4()
        .child(
            div().absolute().inset_4().child(
                effect(
                    div()
                        .size_full()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(row(&TILES[..3]))
                        .child(row(&TILES[3..])),
                )
                .opacity(0.8),
            ),
        )
        .child(
            MorphingSearchChips::new("search")
                .placeholder("Search inspiration")
                .aria_label("Search inspiration")
                .default_chips(["onboarding"])
                .default_recents(["dashboards", "empty states", "pricing pages"])
                .max_chips(4)
                .suggestions([
                    "dashboards",
                    "data tables",
                    "dark mode",
                    "empty states",
                    "onboarding",
                    "pricing pages",
                    "settings",
                    "sign in",
                ]),
        )
        .into_any_element()
}

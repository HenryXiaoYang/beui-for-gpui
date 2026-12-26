use beui::{
    card_folder::CardFolder,
    number::{DigitSwap, DigitSwapDirection},
    prelude::*,
    shader,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{relative, white};

const CARD_NUMBER: &str = "3745 6987 4096 0806";
const MASKED_CARD_NUMBER: &str = "•••• •••• •••• 0806";

/// A CSS `linear-gradient(135deg, ..)` of three opaque colors, the middle one at `uniforms[3].x`,
/// under a round glow of `uniforms[3].y`.
const GRADIENT: &str = "
fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let along = (p.x + p.y) / (size.x + size.y);
    let middle = uniforms[3].x;
    let first = mix(uniforms[0].rgb, uniforms[1].rgb, clamp(along / middle, 0.0, 1.0));
    let color = mix(first, uniforms[2].rgb, clamp((along - middle) / (1.0 - middle), 0.0, 1.0));
    let center = vec2<f32>(0.78, 0.08) * size;
    let reach = length(max(center, size - center));
    let glow = uniforms[3].y * (1.0 - clamp(length(p - center) / (reach * 0.32), 0.0, 1.0));
    return vec4<f32>(mix(color, vec3<f32>(1.0), glow), 1.0);
}";

fn gradient(colors: [u32; 3], middle: f32, glow: f32) -> impl IntoElement {
    let stop = |color| {
        let color = rgb(color);
        [color.r, color.g, color.b, 1.]
    };
    let [first, second, third] = colors.map(stop);
    let uniforms = [first, second, third, [middle, glow, 0., 0.]];
    shader(GRADIENT).uniforms(uniforms).cover()
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let visible = window.use_keyed_state("visible", cx, |_, _| false);
    let shown = *visible.read(cx);
    div()
        .flex()
        .min_h(px(288.))
        .w_full()
        .items_center()
        .justify_center()
        .px_6()
        .py_9()
        .child(
            CardFolder::new("folder", "Saurabh Chauhan")
                .card_number(CARD_NUMBER)
                .expiry("08/29")
                .cvv("123")
                .details_visible(shown)
                .on_details_visible_change(move |shown, _, cx| {
                    visible.update(cx, |visible, cx| {
                        *visible = shown;
                        cx.notify();
                    });
                })
                .card(artwork(shown)),
        )
        .into_any_element()
}

fn artwork(shown: bool) -> impl IntoElement {
    let direction = match shown {
        true => DigitSwapDirection::Up,
        false => DigitSwapDirection::Down,
    };
    let swap = |id: &'static str, value: &'static str| {
        DigitSwap::new(id, value)
            .animation_key(if shown { "revealed" } else { "masked" })
            .direction(direction)
            .mono()
            .type_xs()
    };
    let caption = |tracking, opacity, words: &'static str| {
        div()
            .type_px(11., 16.5)
            .medium()
            .text_color(alpha(white(), opacity))
            .child(text(words.to_uppercase()).tracking(tracking).nowrap())
    };
    let contours = drawing(|bounds, window, _| {
        let at = Placement::fit(bounds, 640., 404.);
        for index in 0..18 {
            let radius = 72. + index as f32 * 24.;
            let circle = SvgPath::builder()
                .move_to(-20. - radius, -28.)
                .arc_to(radius, radius, true, true, [-20. + radius, -28.])
                .arc_to(radius, radius, true, true, [-20. - radius, -28.])
                .build();
            let color = alpha(white(), 0.32 - index as f32 * 0.009);
            circle.stroke(Stroke::new(1.5), at, color, window);
        }
    });
    let number = if shown {
        CARD_NUMBER
    } else {
        MASKED_CARD_NUMBER
    };
    let number = swap("number", number)
        .glyph_color(alpha(white(), if shown { 0.9 } else { 0.65 }))
        .suffix_color(4, alpha(white(), 0.9))
        .tracking(0.13);
    let cvv = swap("cvv", if shown { "123" } else { "•••" })
        .medium()
        .text_color(alpha(white(), 0.9));
    let field = |name, value: AnyElement| {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(caption(0.16, 0.4, name))
            .child(value)
    };
    let expiry = div()
        .type_xs()
        .medium()
        .text_color(alpha(white(), 0.9))
        .child(text("08/29").tabular().nowrap());
    div()
        .relative()
        .size_full()
        .text_color(white())
        .child(gradient([0x383a38, 0x202120, 0x111211], 0.48, 0.11))
        .child(contours.cover())
        .child(
            div()
                .absolute()
                .left(relative(0.06))
                .top(relative(0.08))
                .flex()
                .flex_col()
                .gap_2()
                .child(caption(0.22, 0.55, "Saurabh Chauhan"))
                .child(number),
        )
        .child(
            div()
                .absolute()
                .top(relative(0.08))
                .right(relative(0.07))
                .h(relative(0.2))
                .w(relative(0.13))
                .child(effect(chip()).rounded(px(8.)).clip()),
        )
        .child(
            div()
                .absolute()
                .bottom(relative(0.09))
                .left(relative(0.06))
                .flex()
                .items_center()
                .gap_2()
                .type_lg()
                .medium()
                .child(text("beUI ").tracking(-0.04).nowrap())
                .child(
                    effect(div().size_2p5().rounded(px(2.)).bg(alpha(white(), 0.85)))
                        .transform(beui::Transform::new().rotate(45.)),
                ),
        )
        .child(
            div()
                .absolute()
                .right(relative(0.07))
                .bottom(relative(0.1))
                .flex()
                .items_end()
                .gap_5()
                .child(field("Expiry", expiry.into_any_element()))
                .child(field("CVV", cvv.into_any_element())),
        )
}

/// The contacts of the card's chip.
fn chip() -> impl IntoElement {
    let ink = alpha(gpui::black(), 0.3);
    let contact = || {
        div()
            .absolute()
            .top(relative(0.33))
            .h(relative(0.34))
            .w(relative(0.28))
            .border_1()
            .border_color(ink)
    };
    div()
        .size_full()
        .relative()
        .child(gradient([0xf2f0ea, 0xb9b7b1, 0xe4e1d9], 0.45, 0.))
        .child(
            div()
                .cover()
                .rounded(px(8.))
                .border_1()
                .border_color(ink)
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(relative(0.5))
                        .ml(px(-0.5))
                        .w(px(1.))
                        .bg(ink),
                )
                .children([1. / 3., 2. / 3.].map(|at| {
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .top(relative(at))
                        .when(at > 0.5, |this| this.mt(px(-1.)))
                        .h(px(1.))
                        .bg(ink)
                }))
                .child(contact().left_0().border_l_0().rounded_r(px(4.)))
                .child(contact().right_0().border_r_0().rounded_l(px(4.))),
        )
}

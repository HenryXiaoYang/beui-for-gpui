use beui::{
    marquee::{Marquee, MarqueeDirection},
    prelude::*,
};
use std::time::Duration;

const LOGOS: [&str; 8] = [
    "Vercel", "Linear", "Stripe", "Figma", "GitHub", "Notion", "Loom", "Raycast",
];

const TILES: [&str; 10] = [
    "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten",
];

fn tiles(id: &'static str, direction: MarqueeDirection) -> Marquee {
    let marquee = Marquee::new(id).direction(direction);
    marquee.items(TILES.len(), |index, _, cx| {
        let theme = cx.theme();
        div()
            .flex()
            .h_10()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(theme.muted)
            .px_6()
            .type_sm()
            .medium()
            .text_color(theme.foreground)
            .child(text(TILES[index]).nowrap())
    })
}

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    let right = tiles("right", MarqueeDirection::Right)
        .duration(Duration::from_secs(20))
        .gap(8.);
    let up = tiles("up", MarqueeDirection::Up)
        .duration(Duration::from_secs(10))
        .h_32();
    let down = tiles("down", MarqueeDirection::Down)
        .duration(Duration::from_secs(10))
        .h_32();
    let at = |top: f32, left: f32, width: f32, marquee: Marquee| {
        let place = div().absolute().top(px(top)).left(px(left)).w(px(width));
        place.child(marquee)
    };
    div()
        .size_full()
        .flex()
        .items_center()
        .child(at(16., 0., 640., right.fade(false)))
        .child(at(264., 120., 160., up))
        .child(at(264., 360., 160., down.pause_on_hover(false)))
        .child(
            Marquee::new("marquee")
                .w_full()
                .duration(Duration::from_secs(25))
                .items(LOGOS.len(), |index, _, cx| {
                    let theme = cx.theme();
                    div()
                        .mx_4()
                        .flex()
                        .h_12()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .border_1()
                        .border_color(theme.border)
                        .bg(theme.card)
                        .px_6()
                        .type_sm()
                        .medium()
                        .text_color(theme.foreground)
                        .child(text(LOGOS[index]).nowrap())
                }),
        )
        .into_any_element()
}

use beui::{
    prelude::*,
    swipe_deck::{SwipeCard, SwipeDeck},
};
use gpui::{ObjectFit, img, linear_color_stop, linear_gradient, white};

/// Id, name, place, price and photo.
const STAYS: [[&str; 5]; 4] = [
    [
        "lake-cabin",
        "Lake Cabin",
        "Lofoten, Norway",
        "$180 night",
        "photo-1470770841072-f978cf4d019e",
    ],
    [
        "studio-loft",
        "Studio Loft",
        "Lisbon, Portugal",
        "$95 night",
        "photo-1497366754035-f200968a6e72",
    ],
    [
        "concrete-house",
        "Concrete House",
        "Valencia, Spain",
        "$240 night",
        "photo-1511818966892-d7d671e672a2",
    ],
    [
        "valley-retreat",
        "Valley Retreat",
        "Dolomites, Italy",
        "$160 night",
        "photo-1500530855697-b586d89ba3ee",
    ],
];

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    let stay = |[id, name, place, price, photo]: [&'static str; 5]| {
        SwipeCard::new(id, name, move |_, _| {
            let url = format!(
                "https://images.unsplash.com/{photo}?auto=format&fit=crop&w=720&h=960&q=80"
            );
            div()
                .relative()
                .size_full()
                .child(img(url).size_full().object_fit(ObjectFit::Cover))
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .bg(linear_gradient(
                            0.,
                            linear_color_stop(alpha(gpui::black(), 0.7), 0.),
                            linear_color_stop(gpui::transparent_black(), 1.),
                        ))
                        .p_3()
                        .pt_10()
                        .text_color(white())
                        .child(div().type_sm().semibold().child(text(name)))
                        .child(
                            div()
                                .type_xs()
                                .text_color(alpha(white(), 0.8))
                                .child(text(format!("{place} · {price}"))),
                        ),
                )
                .into_any_element()
        })
    };
    SwipeDeck::new("deck")
        .cards(STAYS.map(stay))
        .sound(true)
        .into_any_element()
}

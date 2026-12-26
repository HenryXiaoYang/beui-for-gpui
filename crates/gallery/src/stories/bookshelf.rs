use beui::{
    Transform,
    bookshelf::{Bookshelf, BookshelfBook},
    prelude::*,
    switch::Switch,
};

const BOOKS: [(&str, &str, &str, u32, f32); 10] = [
    ("walden", "Walden", "Henry David Thoreau", 0x5b6248, 38.),
    (
        "meditations",
        "Meditations",
        "Marcus Aurelius",
        0x2f3a4a,
        34.,
    ),
    ("art-of-war", "The Art of War", "Sun Tzu", 0xb5452f, 28.),
    ("middlemarch", "Middlemarch", "George Eliot", 0xe3d7b8, 52.),
    ("moby-dick", "Moby-Dick", "Herman Melville", 0x1f4e79, 48.),
    (
        "frankenstein",
        "Frankenstein",
        "Mary Shelley",
        0x3b3b3b,
        36.,
    ),
    (
        "the-prince",
        "The Prince",
        "Niccolò Machiavelli",
        0xd9a93f,
        30.,
    ),
    (
        "leaves-of-grass",
        "Leaves of Grass",
        "Walt Whitman",
        0x3f6b4f,
        42.,
    ),
    (
        "on-liberty",
        "On Liberty",
        "John Stuart Mill",
        0x8a8174,
        32.,
    ),
    ("the-odyssey", "The Odyssey", "Homer", 0x7a3b2e, 46.),
];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let sound = window.use_keyed_state("sound", cx, |_, _| true);
    let on = *sound.read(cx);
    let books = BOOKS.map(|(id, title, author, color, thickness)| {
        BookshelfBook::new(id, title, rgb(color))
            .author(author)
            .thickness(thickness)
    });
    div()
        .flex()
        .w_full()
        .flex_col()
        .items_center()
        .gap_3()
        .p_6()
        .child(
            Bookshelf::new("shelf")
                .books(books)
                .default_value("middlemarch")
                .sound(on)
                .w_full(),
        )
        .child(
            div()
                .type_xs()
                .text_color(cx.theme().muted_foreground)
                .child(text(
                    "Click a book to pull it out. Arrow keys browse the shelf.",
                )),
        )
        .child(
            effect(
                div().child(
                    Switch::new("sound")
                        .checked(on)
                        .on_change(move |on, _, cx| sound.write(cx, *on))
                        .label("Sound"),
                ),
            )
            .transform(Transform::new().scale(0.85)),
        )
        .into_any_element()
}

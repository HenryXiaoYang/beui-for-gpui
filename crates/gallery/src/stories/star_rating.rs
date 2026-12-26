use beui::{prelude::*, star_rating::StarRating};

/// Up and down the row, so that both the wave and the drain show.
const SEQUENCE: [usize; 5] = [4, 2, 5, 3, 1];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let rating = window.use_keyed_state("rating", cx, |_, _| 0);
    let (tick, stage) = crate::autoplay::autoplay(1.8, window, cx);
    if tick {
        rating.update(cx, |rating, _| {
            let next = SEQUENCE.iter().position(|value| value == rating);
            *rating = SEQUENCE[next.map_or(0, |at| (at + 1) % SEQUENCE.len())];
        });
    }
    let value = *rating.read(cx);
    let stars = stage
        // The line of text that an inline element sits on goes 4px below it.
        .pb_1()
        .child(
            StarRating::new("stars")
                .sound()
                .value(value)
                .on_value_change(move |value, _, cx| rating.write(cx, value))
                .size(28.),
        );
    let fixed = div().absolute().top_2().left_2().flex().gap_6();
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(
            fixed
                .child(StarRating::new("read-only").value(3).read_only(true))
                .child(StarRating::new("disabled").value(2).disabled(true)),
        )
        .child(stars)
        .into_any_element()
}

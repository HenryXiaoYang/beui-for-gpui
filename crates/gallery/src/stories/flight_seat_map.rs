use beui::{flight_seat_map::*, prelude::*};

const TAKEN: [&str; 16] = [
    "1A", "2E", "3C", "4F", "5A", "5B", "6E", "7C", "7D", "8F", "9B", "10A", "10E", "11C", "12D",
    "12F",
];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let seats = window.use_keyed_state("seats", cx, |_, _| {
        SeatSelection::from([("p1".into(), "3B".into())])
    });
    let layout = SeatMapLayout::new(["A", "B", "C", "", "D", "E", "F"])
        .section(SeatSection::new(1, 2).kind(SeatType::Premium).price(89.))
        .section(
            SeatSection::new(3, 4)
                .kind(SeatType::ExtraLegroom)
                .price(39.),
        )
        .section(SeatSection::new(5, 12))
        .exit_rows([4]);
    let map = FlightSeatMap::new("map", layout)
        .passengers([
            SeatPassenger::new("p1", "Maya Chen"),
            SeatPassenger::new("p2", "Leo Park"),
        ])
        .taken(TAKEN)
        .value(seats.read(cx).clone())
        .on_change(move |value, _, cx| {
            seats.update(cx, |seats, cx| {
                *seats = value.clone();
                cx.notify();
            })
        })
        .sound(true);
    div().w_full().max_w(px(896.)).child(map).into_any_element()
}

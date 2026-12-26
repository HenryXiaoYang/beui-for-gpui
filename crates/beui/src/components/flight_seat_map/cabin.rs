//! Which seats a cabin has, where they are, and how keys and passengers move between them.

use super::{SeatMapLayout, SeatPassenger, SeatSelection, SeatType};
use gpui::SharedString;

/// Seat footprint on the floor: width across the cabin, depth along it.
pub(super) const SEAT_W: f32 = 58.;
pub(super) const SEAT_D: f32 = 52.;
pub(super) const AISLE_W: f32 = 42.;
pub(super) const GAP: f32 = 4.;
/// Floor margin between the seats and the cabin's edge, whose border is a pixel wide.
pub(super) const PAD: f32 = 30.;
const BORDER: f32 = 1.;
/// How far the rounding at each end of the cabin reaches along it.
pub(super) const END: f32 = 110.;
/// Deep enough that the outer seats clear the curve: `Math.round(END * 0.62)`.
const PAD_END: f32 = 68.;
/// The seat letters: an 11px line, whose height is `text-sm`'s ratio, and the space under it.
pub(super) const LETTERS: f32 = 11. / 0.7 + 4.;

impl SeatType {
    /// Space in front of a row: more for extra legroom, which is the point of it.
    fn pitch(self) -> f32 {
        match self {
            Self::Standard => 10.,
            Self::ExtraLegroom => 26.,
            Self::Premium => 16.,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SeatPosition {
    Window,
    Middle,
    Aisle,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Seat {
    pub id: SharedString,
    letter: SharedString,
    /// Among the rows.
    pub row: usize,
    /// Among the seats of a full row, not counting aisles.
    pub column: usize,
    /// From the left edge of the cabin.
    pub x: f32,
    pub kind: SeatType,
    pub price: f64,
    pub position: SeatPosition,
}

#[derive(Debug)]
pub(super) struct Row {
    pub number: u32,
    pub exit: bool,
    pub kind: SeatType,
    /// Where it starts from the top of the cabin, and the space before its seats.
    pub y: f32,
    pub pitch: f32,
    pub seats: Vec<Seat>,
}

/// The cabin laid out flat.
#[derive(Debug)]
pub(super) struct Cabin {
    pub rows: Vec<Row>,
    /// Where each column starts from the left edge, and its letter, empty for an aisle.
    pub columns: Vec<(f32, SharedString)>,
    pub aisle: Option<f32>,
    pub size: [f32; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    Left,
    Right,
    Up,
    Down,
    RowStart,
    RowEnd,
    First,
    Last,
    PageUp,
    PageDown,
}

impl Cabin {
    pub fn new(layout: &SeatMapLayout) -> Self {
        let is_aisle = |column: usize| layout.columns.get(column).is_some_and(|c| c.is_empty());
        let mut x = BORDER + PAD;
        let mut columns = Vec::with_capacity(layout.columns.len());
        for letter in &layout.columns {
            columns.push((x, letter.clone()));
            x += if letter.is_empty() { AISLE_W } else { SEAT_W } + GAP;
        }
        let width = (x - GAP).max(BORDER + PAD) + PAD + BORDER;
        let first = columns.iter().position(|(_, letter)| !letter.is_empty());
        let last = columns.iter().rposition(|(_, letter)| !letter.is_empty());

        let mut y = Self::top() + LETTERS;
        let mut rows: Vec<Row> = Vec::new();
        for section in &layout.sections {
            for number in section.from..=section.to {
                if layout.skip_rows.contains(&number) {
                    continue;
                }
                let starts = number == section.from && !rows.is_empty();
                let pitch = section.kind.pitch() + if starts { 14. } else { 0. };
                let row = rows.len();
                let seated = columns
                    .iter()
                    .enumerate()
                    .filter(|(_, (_, letter))| !letter.is_empty());
                let seats = seated
                    .enumerate()
                    .map(|(column, (at, (x, letter)))| Seat {
                        id: format!("{number}{letter}").into(),
                        letter: letter.clone(),
                        row,
                        column,
                        x: *x,
                        kind: section.kind,
                        price: section.price,
                        position: if Some(at) == first || Some(at) == last {
                            SeatPosition::Window
                        } else if is_aisle(at - 1) || is_aisle(at + 1) {
                            SeatPosition::Aisle
                        } else {
                            SeatPosition::Middle
                        },
                    })
                    .collect();
                rows.push(Row {
                    number,
                    exit: layout.exit_rows.contains(&number),
                    kind: section.kind,
                    y,
                    pitch,
                    seats,
                });
                y += pitch + SEAT_D;
            }
        }
        let aisle = columns.iter().position(|(_, letter)| letter.is_empty());
        Self {
            rows,
            aisle: aisle.map(|at| columns[at].0),
            columns,
            size: [width, y + PAD_END + BORDER],
        }
    }

    /// Where the letters start from the top of the cabin.
    pub fn top() -> f32 {
        BORDER + PAD_END
    }

    pub fn seats(&self) -> impl Iterator<Item = &Seat> {
        self.rows.iter().flat_map(|row| &row.seats)
    }

    pub fn seat(&self, id: &str) -> Option<&Seat> {
        self.seats().find(|seat| seat.id == id)
    }

    /// The seat a step from `at` lands on, or `None` at an edge.
    pub fn step(&self, at: &Seat, step: Step) -> Option<&Seat> {
        let row = &self.rows.get(at.row)?.seats;
        // Up and down keep the seat letter when the next row has it, else the nearest column, so
        // cabins with narrower rows still step cleanly.
        let same_column = |row: usize| {
            let seats = &self.rows.get(row)?.seats;
            let same = seats.iter().find(|seat| seat.letter == at.letter);
            same.or_else(|| {
                seats
                    .iter()
                    .min_by_key(|seat| seat.column.abs_diff(at.column))
            })
        };
        match step {
            Step::Left => row.get(at.column.checked_sub(1)?),
            Step::Right => row.get(at.column + 1),
            Step::Up => same_column(at.row.checked_sub(1)?),
            Step::Down => same_column(at.row + 1),
            Step::RowStart => row.first(),
            Step::RowEnd => row.last(),
            Step::First => self.rows.first()?.seats.first(),
            Step::Last => self.rows.last()?.seats.last(),
            Step::PageUp => same_column(at.row.saturating_sub(5)),
            Step::PageDown => same_column((at.row + 5).min(self.rows.len() - 1)),
        }
    }
}

/// The next passenger after `active` who is still waiting for a seat.
pub(super) fn next_waiting<'a>(
    passengers: &'a [SeatPassenger],
    active: &str,
    selection: &SeatSelection,
) -> Option<&'a SeatPassenger> {
    let at = passengers.iter().position(|p| p.id == active)?;
    let (before, after) = passengers.split_at(at);
    let mut others = after[1..].iter().chain(before);
    others.find(|p| !selection.contains_key(&p.id))
}

/// "MC" for Maya Chen.
pub(super) fn initials(name: &str) -> SharedString {
    let mut words = name.split_whitespace();
    let letters = [words.next(), words.next_back()];
    let letters = letters
        .into_iter()
        .flatten()
        .filter_map(|w| w.chars().next());
    letters.collect::<String>().to_uppercase().into()
}

#[cfg(test)]
mod tests {
    use super::{super::SeatSection, *};

    fn cabin() -> Cabin {
        Cabin::new(
            &SeatMapLayout::new(["A", "B", "C", "", "D"])
                .section(SeatSection::new(1, 2).kind(SeatType::Premium).price(89.))
                .section(SeatSection::new(12, 14))
                .skip_rows([13])
                .exit_rows([14]),
        )
    }

    #[test]
    fn rows_and_seats_are_where_the_layout_says() {
        let cabin = cabin();
        let numbers: Vec<_> = cabin.rows.iter().map(|row| row.number).collect();
        assert_eq!(numbers, [1, 2, 12, 14]);
        assert_eq!(cabin.rows[2].pitch, 24.);
        assert!(cabin.rows[3].exit);
        let seat = cabin.seat("12D").unwrap();
        assert_eq!((seat.row, seat.column), (2, 3));
        assert_eq!(seat.x, 31. + 3. * 62. + 46.);
        let position = |id| cabin.seat(id).unwrap().position;
        assert_eq!(position("1A"), SeatPosition::Window);
        assert_eq!(position("1B"), SeatPosition::Middle);
        assert_eq!(position("1C"), SeatPosition::Aisle);
        assert_eq!(position("1D"), SeatPosition::Window);
        assert_eq!(cabin.seat("13A"), None);
    }

    #[test]
    fn keys_step_and_stop_at_the_edges() {
        let cabin = cabin();
        let step = |from: &str, step| {
            let from = cabin.seat(from).unwrap();
            cabin.step(from, step).map(|seat| seat.id.to_string())
        };
        assert_eq!(step("1C", Step::Right).unwrap(), "1D");
        assert_eq!(step("1D", Step::Right), None);
        assert_eq!(step("1A", Step::Left), None);
        assert_eq!(step("1A", Step::Up), None);
        assert_eq!(step("2B", Step::Down).unwrap(), "12B");
        assert_eq!(step("14B", Step::Down), None);
        assert_eq!(step("2B", Step::PageDown).unwrap(), "14B");
        assert_eq!(step("12B", Step::PageUp).unwrap(), "1B");
        assert_eq!(step("12B", Step::RowEnd).unwrap(), "12D");
        assert_eq!(step("12B", Step::First).unwrap(), "1A");
        assert_eq!(step("12B", Step::Last).unwrap(), "14D");
    }

    #[test]
    fn an_empty_layout_has_no_seats() {
        let cabin = Cabin::new(&SeatMapLayout::new([] as [&str; 0]));
        assert_eq!(cabin.seats().count(), 0);
        assert!(cabin.size[0] > 0.);
    }

    #[test]
    fn the_next_passenger_is_the_first_without_a_seat() {
        let people = ["a", "b", "c"].map(|id| SeatPassenger::new(id, id));
        let mut selection = SeatSelection::new();
        let next = |active: &str, selection: &SeatSelection| {
            next_waiting(&people, active, selection).map(|p| p.id.to_string())
        };
        assert_eq!(next("b", &selection).unwrap(), "c");
        assert_eq!(next("c", &selection).unwrap(), "a");
        selection.insert("a".into(), "1A".into());
        selection.insert("b".into(), "1B".into());
        assert_eq!(next("c", &selection), None);
    }

    #[test]
    fn initials_take_the_first_and_last_name() {
        assert_eq!(initials("Maya Chen"), "MC");
        assert_eq!(initials(" ana maria silva "), "AS");
        assert_eq!(initials("Leo"), "L");
        assert_eq!(initials(""), "");
    }
}

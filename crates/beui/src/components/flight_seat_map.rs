//! Flight seat map.

use crate::{
    Transform,
    format::NumberFormat,
    interaction::{focus_visible, in_view},
    motion::{SPRING_PANEL, SPRING_SWAP, follow, presence_list},
    prelude::*,
    sounds,
    tooltip::Tooltip,
};
use cabin::{Cabin, SEAT_D, SEAT_W, Seat, SeatPosition, Step, initials, next_waiting};
use gpui::{CursorStyle, Entity, FocusHandle, KeyDownEvent, Role};
use seat::{Art, BACK_H, BACK_W, HEAD, PEEK, Taken, fabric};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    rc::Rc,
};

mod cabin;
mod camera;
mod passengers;
mod plane;
mod scene;
mod seat;

/// How a seat is sold.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SeatType {
    /// An ordinary seat.
    #[default]
    Standard,
    /// One with more room in front.
    ExtraLegroom,
    /// A seat of a premium cabin.
    Premium,
}

/// A run of rows that share a seat type and price.
#[derive(Clone, Debug)]
pub struct SeatSection {
    from: u32,
    to: u32,
    kind: SeatType,
    price: f64,
}

impl SeatSection {
    /// Rows `from` to `to`, including both, of standard seats that the fare includes.
    pub fn new(from: u32, to: u32) -> Self {
        Self {
            from,
            to,
            kind: SeatType::Standard,
            price: 0.,
        }
    }

    /// How its seats are sold, [`SeatType::Standard`] by default. It decides their color and what
    /// they are called, not their price.
    pub fn kind(mut self, kind: SeatType) -> Self {
        self.kind = kind;
        self
    }

    /// The price of each seat. 0 is for seats included in the fare.
    pub fn price(mut self, price: f64) -> Self {
        self.price = price;
        self
    }
}

/// The cabin's shape: which seat letters sit where, and which rows exist.
#[derive(Clone, Debug)]
pub struct SeatMapLayout {
    columns: Vec<SharedString>,
    sections: Vec<SeatSection>,
    exit_rows: Vec<u32>,
    skip_rows: Vec<u32>,
}

impl SeatMapLayout {
    /// Seat letters from left to right. An empty string is an aisle, as in
    /// `["A", "B", "C", "", "D", "E", "F"]`.
    pub fn new(columns: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        Self {
            columns: columns.into_iter().map(Into::into).collect(),
            sections: Vec::new(),
            exit_rows: Vec::new(),
            skip_rows: Vec::new(),
        }
    }

    /// Adds rows behind those there are.
    pub fn section(mut self, section: SeatSection) -> Self {
        self.sections.push(section);
        self
    }

    /// Adds rows behind those there are, from front to back.
    pub fn sections(mut self, sections: impl IntoIterator<Item = SeatSection>) -> Self {
        self.sections.extend(sections);
        self
    }

    /// Adds a row with an emergency exit beside it, marked in green at both edges of the floor.
    pub fn exit_row(self, row: u32) -> Self {
        self.exit_rows([row])
    }

    /// Rows with an emergency exit beside them, marked in green at both edges of the floor.
    pub fn exit_rows(mut self, rows: impl IntoIterator<Item = u32>) -> Self {
        self.exit_rows.extend(rows);
        self
    }

    /// Row numbers the airline leaves out, such as 13.
    pub fn skip_rows(mut self, rows: impl IntoIterator<Item = u32>) -> Self {
        self.skip_rows.extend(rows);
        self
    }
}

/// Someone travelling on the booking who needs a seat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeatPassenger {
    id: SharedString,
    name: SharedString,
}

impl SeatPassenger {
    /// `id` has to be unique on the booking, and is the key in a [`SeatSelection`]. The initials of
    /// `name` show on the map.
    pub fn new(id: impl Into<SharedString>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
        }
    }
}

/// The seat of each passenger, such as "12A", by the passenger's id. Those without a seat aren't
/// in it.
pub type SeatSelection = BTreeMap<SharedString, SharedString>;

/// The words of a [`FlightSeatMap`]. `{seat}` and `{name}` are filled in.
#[derive(Clone, Debug)]
pub struct FlightSeatMapLabels {
    /// Name of the cabin for screen readers, "Seat map" by default.
    pub map: SharedString,
    /// Name of a seat, in its tooltip and for screen readers. "Seat {seat}" by default.
    pub seat: SharedString,
    /// Position of a seat at the cabin's wall, in its tooltip, its passenger's row and for screen
    /// readers. "Window" by default.
    pub window: SharedString,
    /// Position of a seat between others, in the same places as `window`. "Middle" by default.
    pub middle: SharedString,
    /// Position of a seat at an aisle, in the same places as `window`. "Aisle" by default.
    pub aisle: SharedString,
    /// Name of [`SeatType::Standard`], in the legend, a seat's tooltip and its passenger's row.
    /// "Standard" by default.
    pub standard: SharedString,
    /// Name of [`SeatType::ExtraLegroom`], in the same places as `standard`. "Extra legroom" by
    /// default.
    pub extra_legroom: SharedString,
    /// Name of [`SeatType::Premium`], in the same places as `standard`. "Premium" by default.
    pub premium: SharedString,
    /// Read out by screen readers for a free seat, "Available" by default.
    pub available: SharedString,
    /// Shown for seats that are sold, in the legend and their tooltips. "Taken" by default.
    pub taken: SharedString,
    /// Name of the legend for screen readers, "Seat types" by default.
    pub legend: SharedString,
    /// Read out by screen readers for a seat that a passenger has, "selected for {name}" by
    /// default.
    pub selected_for: SharedString,
    /// Shown in place of a price of 0, "Included" by default.
    pub included: SharedString,
    /// Name of the list of passengers for screen readers, "Passengers" by default.
    pub passengers: SharedString,
    /// Shown for a passenger who has no seat and isn't being seated now, "No seat yet" by default.
    pub no_seat: SharedString,
    /// Shown before the sum of all prices, "Total" by default.
    pub total: SharedString,
    /// Name of the color of the booking's own seats in the legend, "Selected" by default.
    pub selected: SharedString,
    /// Tooltip and name of the button that gives up a passenger's seat, "Remove seat for {name}" by
    /// default.
    pub clear: SharedString,
    /// Read out by screen readers when a seat is picked, "Seat {seat} selected for {name}" by
    /// default.
    pub announce: SharedString,
    /// Read out by screen readers when a seat is given up, "Seat removed for {name}" by default.
    pub announce_cleared: SharedString,
    /// Shown for the passenger who is being seated, "Pick a seat for {name}" by default. `{name}`
    /// is only the first name here.
    pub hint: SharedString,
}

impl Default for FlightSeatMapLabels {
    fn default() -> Self {
        Self {
            map: "Seat map".into(),
            seat: "Seat {seat}".into(),
            window: "Window".into(),
            middle: "Middle".into(),
            aisle: "Aisle".into(),
            standard: "Standard".into(),
            extra_legroom: "Extra legroom".into(),
            premium: "Premium".into(),
            available: "Available".into(),
            taken: "Taken".into(),
            legend: "Seat types".into(),
            selected_for: "selected for {name}".into(),
            included: "Included".into(),
            passengers: "Passengers".into(),
            no_seat: "No seat yet".into(),
            total: "Total".into(),
            selected: "Selected".into(),
            clear: "Remove seat for {name}".into(),
            announce: "Seat {seat} selected for {name}".into(),
            announce_cleared: "Seat removed for {name}".into(),
            hint: "Pick a seat for {name}".into(),
        }
    }
}

impl FlightSeatMapLabels {
    fn kind(&self, kind: SeatType) -> &SharedString {
        match kind {
            SeatType::Standard => &self.standard,
            SeatType::ExtraLegroom => &self.extra_legroom,
            SeatType::Premium => &self.premium,
        }
    }

    fn position(&self, position: SeatPosition) -> &SharedString {
        match position {
            SeatPosition::Window => &self.window,
            SeatPosition::Middle => &self.middle,
            SeatPosition::Aisle => &self.aisle,
        }
    }
}

type OnChange = Rc<dyn Fn(&SeatSelection, &mut Window, &mut App)>;

/// A 3D aircraft cabin for picking seats on a booking.
///
/// The floor tips away from the viewer, every seat stands as a cushion and seatback, and a
/// passenger's head pops up over the seat they pick. The seats are one tab stop with arrow key
/// movement, and a summary totals the chosen ones. It keeps the selection itself unless
/// [`value`](Self::value) is given.
///
/// ```
/// # use beui::{flight_seat_map::*, prelude::*};
/// let layout = SeatMapLayout::new(["A", "B", "C", "", "D", "E", "F"])
///     .section(SeatSection::new(1, 2).kind(SeatType::Premium).price(89.))
///     .section(SeatSection::new(3, 12))
///     .exit_rows([4]);
/// FlightSeatMap::new("seats", layout)
///     .passengers([SeatPassenger::new("p1", "Maya Chen")])
///     .taken(["1A", "3C"])
///     .on_change(|seats, _, _| println!("{seats:?}"));
/// ```
#[derive(IntoElement)]
pub struct FlightSeatMap {
    id: ElementId,
    layout: SeatMapLayout,
    passengers: Vec<SeatPassenger>,
    taken: HashSet<SharedString>,
    value: Option<SeatSelection>,
    default_value: SeatSelection,
    on_change: Option<OnChange>,
    price_format: NumberFormat,
    tilt: f32,
    sound: bool,
    labels: FlightSeatMapLabels,
    style: StyleRefinement,
}

impl FlightSeatMap {
    /// `id` is unique among its siblings: the selection is kept under it. Without
    /// [`passengers`](Self::passengers) no seat can be picked.
    pub fn new(id: impl Into<ElementId>, layout: SeatMapLayout) -> Self {
        Self {
            id: id.into(),
            layout,
            passengers: Vec::new(),
            taken: HashSet::new(),
            value: None,
            default_value: SeatSelection::new(),
            on_change: None,
            price_format: NumberFormat::new().currency("$").max_decimals(0),
            tilt: 42.,
            sound: false,
            labels: FlightSeatMapLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Adds someone who needs a seat.
    pub fn passenger(self, passenger: SeatPassenger) -> Self {
        self.passengers([passenger])
    }

    /// Everyone who needs a seat. One passenger makes it a single-seat picker.
    pub fn passengers(mut self, passengers: impl IntoIterator<Item = SeatPassenger>) -> Self {
        self.passengers.extend(passengers);
        self
    }

    /// Seats that are already taken, such as "12A".
    pub fn taken(mut self, seats: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.taken.extend(seats.into_iter().map(Into::into));
        self
    }

    /// Makes the selection controlled: these seats show, by the passengers' ids. Keep what
    /// [`on_change`](Self::on_change) gives you, or picking does nothing.
    pub fn value(mut self, value: SeatSelection) -> Self {
        self.value = Some(value);
        self
    }

    /// The selected seats at first, when the map keeps them.
    pub fn default_value(mut self, value: SeatSelection) -> Self {
        self.default_value = value;
        self
    }

    /// Called with the whole selection whenever a passenger's seat changes.
    pub fn on_change(
        mut self,
        handler: impl Fn(&SeatSelection, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// How seat prices are written. Whole dollars by default.
    pub fn price_format(mut self, format: NumberFormat) -> Self {
        self.price_format = format;
        self
    }

    /// How far the cabin floor tips away from the viewer, in degrees. 42 by default, and 0 draws it
    /// flat from above.
    pub fn tilt(mut self, degrees: f32) -> Self {
        self.tilt = degrees.clamp(0., 80.);
        self
    }

    /// Plays a pop when a head lands in a seat, a flick when a seat is given up, a click when
    /// switching passengers and a buzz on a taken seat.
    pub fn sound(mut self, sound: bool) -> Self {
        self.sound = sound;
        self
    }

    /// Replaces the map's own texts, which are in English by default.
    pub fn labels(mut self, labels: FlightSeatMapLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl Styled for FlightSeatMap {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

#[derive(Default)]
struct State {
    /// The selection, when the caller doesn't keep it.
    own: SeatSelection,
    /// Who is being seated.
    active: Option<SharedString>,
    /// The seat that keys start from.
    cursor: Option<SharedString>,
    announcement: SharedString,
    /// When the cabin came into view.
    seen: Option<f64>,
    seats: HashMap<SharedString, FocusHandle>,
    art: Art,
    /// How much shows at once of what the map is in.
    room: Option<gpui::Size<Pixels>>,
}

/// What the parts of the map share.
struct Map {
    state: Entity<State>,
    cabin: Cabin,
    passengers: Vec<SeatPassenger>,
    taken: HashSet<SharedString>,
    selection: SeatSelection,
    /// Whether the caller keeps the selection.
    controlled: bool,
    /// Who is being seated.
    active: Option<SeatPassenger>,
    tab_stop: Option<SharedString>,
    on_change: Option<OnChange>,
    price_format: NumberFormat,
    sound: bool,
    labels: FlightSeatMapLabels,
}

impl Map {
    fn money(&self, price: f64) -> SharedString {
        if price > 0. {
            self.price_format.format(price).into()
        } else {
            self.labels.included.clone()
        }
    }

    fn occupant(&self, seat: &str) -> Option<&SeatPassenger> {
        let sits = |p: &&SeatPassenger| self.selection.get(&p.id).is_some_and(|id| id == seat);
        self.passengers.iter().rfind(sits)
    }

    fn is_active(&self, passenger: &SeatPassenger) -> bool {
        self.active.as_ref().is_some_and(|p| p.id == passenger.id)
    }

    fn status(&self, seat: &Seat) -> Taken {
        match self.occupant(&seat.id) {
            _ if self.taken.contains(&seat.id) => Taken::Sold,
            Some(holder) if self.is_active(holder) => Taken::Mine,
            Some(_) => Taken::Other,
            None => Taken::Free,
        }
    }

    /// A seat's name for assistive technology.
    fn seat_name(&self, seat: &Seat) -> String {
        let labels = &self.labels;
        let status = match self.occupant(&seat.id) {
            _ if self.taken.contains(&seat.id) => labels.taken.to_string(),
            Some(holder) => labels.selected_for.replace("{name}", &holder.name),
            None => labels.available.to_string(),
        };
        [
            labels.seat.replace("{seat}", &seat.id),
            labels.position(seat.position).to_string(),
            labels.kind(seat.kind).to_string(),
            self.money(seat.price).to_string(),
            status,
        ]
        .join(", ")
    }

    fn play(&self, sound: crate::sound::Sound, volume: f32, cx: &mut App) {
        if self.sound {
            sound.play_with(volume, 1., cx);
        }
    }

    /// Changes the selection and says so.
    fn select(
        &self,
        selection: SeatSelection,
        active: SharedString,
        announcement: String,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.state.update(cx, |state, cx| {
            if !self.controlled {
                state.own = selection.clone();
            }
            state.active = Some(active);
            state.announcement = announcement.into();
            cx.notify();
        });
        if let Some(on_change) = &self.on_change {
            on_change(&selection, window, cx);
        }
    }

    fn switch_to(&self, passenger: &SeatPassenger, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            state.active = Some(passenger.id.clone());
            cx.notify();
        });
    }

    fn clear(&self, passenger: &SeatPassenger, window: &mut Window, cx: &mut App) {
        self.play(sounds::DISMISS, 1., cx);
        let mut selection = self.selection.clone();
        selection.remove(&passenger.id);
        let cleared = &self.labels.announce_cleared;
        let announcement = cleared.replace("{name}", &passenger.name);
        self.select(selection, passenger.id.clone(), announcement, window, cx);
    }

    /// A press on a seat.
    fn pick(&self, seat: &SharedString, window: &mut Window, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            state.cursor = Some(seat.clone());
            cx.notify();
        });
        let Some(active) = &self.active else {
            return;
        };
        if self.taken.contains(seat) {
            return self.play(sounds::BUZZ, 0.6, cx);
        }
        match self.occupant(seat) {
            Some(holder) if holder.id == active.id => self.clear(active, window, cx),
            Some(holder) => {
                self.play(sounds::SELECT, 1., cx);
                self.switch_to(holder, cx);
            }
            None => {
                self.play(sounds::POP, 1., cx);
                let mut selection = self.selection.clone();
                selection.insert(active.id.clone(), seat.clone());
                // Move on to the next passenger still waiting for a seat.
                let next = next_waiting(&self.passengers, &active.id, &selection);
                let next = next.unwrap_or(active).id.clone();
                let announcement = self.labels.announce.replace("{seat}", seat);
                let announcement = announcement.replace("{name}", &active.name);
                self.select(selection, next, announcement, window, cx);
            }
        }
    }

    fn key(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
        let held = event.keystroke.modifiers;
        let step = match event.keystroke.key.as_str() {
            "left" => Step::Left,
            "right" => Step::Right,
            "up" => Step::Up,
            "down" => Step::Down,
            "home" if held.control => Step::First,
            "end" if held.control => Step::Last,
            "home" => Step::RowStart,
            "end" => Step::RowEnd,
            "pageup" => Step::PageUp,
            "pagedown" => Step::PageDown,
            _ => return,
        };
        cx.stop_propagation();
        let state = self.state.read(cx);
        let mut focused = state
            .seats
            .iter()
            .filter(|(_, focus)| focus.is_focused(window));
        let from = focused.next().map(|(id, _)| id).or(self.tab_stop.as_ref());
        let Some(at) = from.and_then(|id| self.cabin.seat(id)) else {
            return;
        };
        let to = self.cabin.step(at, step).unwrap_or(at).id.clone();
        if let Some(focus) = state.seats.get(&to).cloned() {
            focus.focus(window, cx);
        }
        self.state.update(cx, |state, cx| {
            state.cursor = Some(to);
            cx.notify();
        });
    }
}

/// From this width the passengers are beside the cabin.
const WIDE: f32 = 768.;
const PANEL: f32 = 272.;

impl RenderOnce for FlightSeatMap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let cabin = Cabin::new(&self.layout);
            let state = window.use_keyed_state("state", cx, |_, _| State {
                own: self.default_value,
                ..State::default()
            });
            let (own, active, cursor, announcement) = {
                let state = state.read(cx);
                (
                    state.own.clone(),
                    state.active.clone(),
                    state.cursor.clone(),
                    state.announcement.clone(),
                )
            };
            let controlled = self.value.is_some();
            let selection = self.value.unwrap_or(own);
            // Falls back to the first passenger without a seat when the chosen one leaves the list.
            let passengers = &self.passengers;
            let active = passengers
                .iter()
                .find(|p| active.as_ref() == Some(&p.id))
                .or_else(|| passengers.iter().find(|p| !selection.contains_key(&p.id)))
                .or(passengers.first())
                .cloned();
            let active_seat = active.as_ref().and_then(|p| selection.get(&p.id)).cloned();
            let known = |id: &SharedString| cabin.seat(id).is_some();
            let free = |seat: &&Seat| {
                !self.taken.contains(&seat.id) && !selection.values().any(|id| *id == seat.id)
            };
            let first_free = cabin.seats().find(free).or_else(|| cabin.seats().next());
            let tab_stop = cursor
                .filter(known)
                .or(active_seat.filter(known))
                .or(first_free.map(|seat| seat.id.clone()));
            let map = Rc::new(Map {
                state: state.clone(),
                cabin,
                passengers: self.passengers,
                taken: self.taken,
                selection,
                controlled,
                active,
                tab_stop,
                on_change: self.on_change,
                price_format: self.price_format,
                sound: self.sound,
                labels: self.labels,
            });

            let bounds = bounds_tracker("bounds", window, cx);
            let width = bounds.get(cx).map(|bounds| f32::from(bounds.size.width));
            let mut root = div()
                .id(id)
                .relative()
                .w_full()
                .type_sm()
                .child(bounds.probe());
            // Nothing can be placed before the first frame has measured the room there is.
            if let Some(width) = width {
                let wide = width >= WIDE;
                let stage = if wide { width - PANEL - 24. } else { width };
                let cabin = div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .w(px(stage))
                    .flex_none()
                    .child(map.scene(stage, self.tilt, window, cx))
                    .child(map.legend(cx));
                let panel = map.panel(window, cx);
                let layout = div().flex().items_start();
                root = root.child(if wide {
                    let panel = div().w(px(PANEL)).flex_none().child(panel);
                    layout.gap_6().child(cabin).child(panel)
                } else {
                    let panel = div().w_full().child(panel);
                    layout.flex_col().gap_4().child(panel).child(cabin)
                });
            }
            root = root
                // Only read out, not shown.
                .child(
                    div()
                        .absolute()
                        .size(px(1.))
                        .overflow_hidden()
                        .opacity(0.)
                        .child(text(announcement).id("announcement").live()),
                );
            root.style().refine(&self.style);
            root
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Global, Render, TestAppContext, VisualTestContext};

    #[derive(Default)]
    struct Log {
        passengers: usize,
        empty: bool,
        changes: Vec<SeatSelection>,
    }

    impl Global for Log {}

    struct Page;

    impl Render for Page {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let log = cx.global::<Log>();
            let layout = SeatMapLayout::new(["A", "B", "", "C"]);
            let layout = if log.empty {
                layout
            } else {
                layout.section(SeatSection::new(1, 3).price(10.))
            };
            let people = [("p1", "Maya Chen"), ("p2", "Leo Park")];
            let people = people.map(|(id, name)| SeatPassenger::new(id, name));
            let map = FlightSeatMap::new("map", layout)
                .passengers(people.into_iter().take(log.passengers))
                .taken(["1A"])
                .on_change(|seats, _, cx| {
                    let seats = seats.clone();
                    cx.global_mut::<Log>().changes.push(seats);
                });
            crate::interaction::browser_focus(div().size_full().child(map), window, cx)
        }
    }

    fn open(passengers: usize, empty: bool, cx: &mut TestAppContext) -> &mut VisualTestContext {
        cx.update(crate::init);
        cx.set_global(Log {
            passengers,
            empty,
            changes: Vec::new(),
        });
        let (_, cx) = cx.add_window_view(|_, _| Page);
        for _ in 0..3 {
            cx.update(|window, _| window.refresh());
            cx.run_until_parked();
        }
        cx
    }

    fn press(keys: &'static str, cx: &mut VisualTestContext) {
        for key in keys.split(' ') {
            let keystroke = gpui::Keystroke::parse(key).unwrap();
            cx.simulate_keystrokes(key);
            cx.simulate_event(gpui::KeyUpEvent { keystroke });
            cx.run_until_parked();
        }
    }

    #[gpui::test]
    fn the_keyboard_seats_everyone(cx: &mut TestAppContext) {
        let cx = open(2, false, cx);
        // The first free seat, for the first passenger, then the one behind it for the next.
        press("tab enter down enter", cx);
        let changes = cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Log>().changes));
        let seats = |seats: &SeatSelection| {
            let ids = seats.values().map(|id| id.to_string());
            ids.collect::<Vec<_>>().join(" ")
        };
        let changes: Vec<_> = changes.iter().map(seats).collect();
        assert_eq!(changes, ["1B", "1B 2B"]);
        // A taken seat, and then another passenger's, which only makes them the active one.
        press("up left enter right enter", cx);
        assert!(cx.update(|_, cx| cx.global::<Log>().changes.is_empty()));
        press("enter", cx);
        let changes = cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Log>().changes));
        assert_eq!(changes.iter().map(seats).collect::<Vec<_>>(), ["2B"]);
    }

    #[gpui::test]
    fn nobody_and_nothing_to_seat(cx: &mut TestAppContext) {
        for (passengers, empty) in [(0, false), (1, true), (0, true)] {
            let cx = open(passengers, empty, cx);
            press("tab enter down end pagedown enter", cx);
            assert!(cx.update(|_, cx| cx.global::<Log>().changes.is_empty()));
        }
    }
}

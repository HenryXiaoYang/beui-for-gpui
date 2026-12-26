//! Who sits where and what it costs, and what the colors of the seats mean.

use super::{Map, SeatPassenger, SeatType, cabin::initials, seat::Taken, seat::fabric};
use crate::{
    Transform,
    interaction::focus_visible,
    motion::{Present, presence_list},
    prelude::*,
    sounds,
    tooltip::Tooltip,
};
use gpui::{CursorStyle, FontWeight, Role};
use std::rc::Rc;

/// What the end of a passenger's row says of their seat.
#[derive(Clone, PartialEq)]
struct Place {
    seat: SharedString,
    price: SharedString,
}

impl Map {
    pub(super) fn legend(&self, cx: &App) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let entry = |id: ElementId, label: &SharedString, color: Hsla| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap_1p5()
                .child(div().size_3().flex_none().rounded(px(4.)).bg(color))
                .child(text(label.clone()).nowrap().id(id))
        };
        let mut kinds: Vec<SeatType> = Vec::new();
        for row in &self.cabin.rows {
            if !kinds.contains(&row.kind) {
                kinds.push(row.kind);
            }
        }
        let labels = &self.labels;
        let kinds = kinds.iter().map(|kind| {
            entry(
                ("kind", *kind as usize).into(),
                labels.kind(*kind),
                fabric(*kind, Taken::Free, &theme).color(),
            )
        });
        let sold = fabric(SeatType::Standard, Taken::Sold, &theme).color();
        div()
            .id("legend")
            .role(Role::List)
            .aria_label(labels.legend.clone())
            .flex()
            .flex_wrap()
            .justify_center()
            .gap_x_3()
            .gap_y_1p5()
            .type_xs()
            .text_color(theme.muted_foreground)
            .children(kinds)
            .child(entry("selected".into(), &labels.selected, theme.primary))
            .child(entry("taken".into(), &labels.taken, sold))
    }

    pub(super) fn panel(
        self: &Rc<Self>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let last = self.passengers.len().saturating_sub(1);
        let rows: Vec<_> = self
            .passengers
            .iter()
            .enumerate()
            .map(|(at, passenger)| {
                window.with_id(passenger.id.clone(), |window| {
                    self.passenger(passenger, at == last, window, cx)
                })
            })
            .collect();
        let price = |p: &SeatPassenger| Some(self.cabin.seat(self.selection.get(&p.id)?)?.price);
        // `sum` of nothing is -0, and the minus would show.
        let prices = self.passengers.iter().filter_map(price);
        let total = prices.fold(0., |sum, price| sum + price);
        div()
            .rounded_2xl()
            .border_1()
            .border_color(theme.border)
            .child(
                effect(
                    div()
                        .child(
                            div()
                                .id("passengers")
                                .role(Role::List)
                                .aria_label(self.labels.passengers.clone())
                                .children(rows),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .border_t_1()
                                .border_color(theme.border)
                                .px_3()
                                .py_2p5()
                                .child(
                                    div()
                                        .text_color(theme.muted_foreground)
                                        .child(text(self.labels.total.clone()).id("total")),
                                )
                                .child(div().semibold().child(
                                    text(self.price_format.format(total)).tabular().id("sum"),
                                )),
                        ),
                )
                .rounded(px(15.))
                .clip(),
            )
    }

    fn passenger(
        self: &Rc<Self>,
        passenger: &SeatPassenger,
        last: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let labels = &self.labels;
        let seat = self
            .selection
            .get(&passenger.id)
            .and_then(|id| self.cabin.seat(id));
        let active = self.is_active(passenger);
        let switcher = self.passengers.len() > 1;
        let marked = active && switcher;

        let fade = Transition::css(0.2, Ease::TAILWIND);
        let (disc, ink) = if marked {
            (theme.primary, theme.primary_foreground)
        } else {
            (theme.muted, theme.muted_foreground)
        };
        let disc = animated("disc", disc, fade, window, cx);
        let ink = animated("ink", ink, fade, window, cx);
        let tint = alpha(theme.primary, if marked { 0.06 } else { 0. });
        let tint = animated("tint", tint, fade, window, cx);
        let first_name = passenger.name.split(' ').next().unwrap_or_default();
        let note = match seat {
            Some(seat) => {
                let (position, kind) = (labels.position(seat.position), labels.kind(seat.kind));
                format!("{position}, {kind}")
            }
            None if active => labels.hint.replace("{name}", first_name),
            None => labels.no_seat.to_string(),
        };
        let place = seat.map(|seat| Place {
            seat: seat.id.clone(),
            price: self.money(seat.price),
        });
        let mut spoken = format!("{}, {note}", passenger.name);
        if let Some(Place { seat, price }) = &place {
            spoken += &format!(", {seat}, {price}");
        }
        let body = div()
            .relative()
            .flex()
            .min_w_0()
            .flex_1()
            .h_full()
            .items_center()
            .gap_2p5()
            .pl_3()
            .pr_1()
            .child(
                div()
                    .size_7()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(disc)
                    .type_px(10., 10. / 0.7)
                    .semibold()
                    .text_color(ink)
                    .child(text(initials(&passenger.name))),
            )
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .child(
                        div()
                            .medium()
                            .child(text(passenger.name.clone()).truncate()),
                    )
                    .child(
                        div()
                            .type_xs()
                            .text_color(theme.muted_foreground)
                            .child(text(note).truncate()),
                    ),
            )
            .children(places(place, window, cx));

        let body = if switcher {
            let focus = window
                .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
                .read(cx)
                .clone();
            let ringed = focus_visible("ringed", &focus, window, cx);
            let (map, passenger) = (self.clone(), passenger.clone());
            body.id("switch")
                .role(Role::Button)
                .aria_label(spoken)
                .aria_toggled(active.into())
                .cursor(CursorStyle::PointingHand)
                .track_focus(&focus.tab_stop(true))
                .on_click(move |_, _, cx| {
                    if !active {
                        map.play(sounds::SELECT, 1., cx);
                    }
                    map.switch_to(&passenger, cx);
                })
                .when(ringed, |this| {
                    this.child(box_shadow(
                        px(0.),
                        [ring(2., theme.muted_foreground).inset()],
                    ))
                })
                .into_any_element()
        } else {
            body.into_any_element()
        };
        let clear = self.clear_button(passenger, seat.is_some(), window, cx);
        div()
            .id(passenger.id.clone())
            .role(Role::ListItem)
            .flex()
            .h(px(56.))
            .items_center()
            .gap_1()
            .pr_2()
            .bg(tint)
            .when(!last, |this| this.border_b_1().border_color(theme.border))
            .child(body)
            .child(clear)
    }

    fn clear_button(
        self: &Rc<Self>,
        passenger: &SeatPassenger,
        shown: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let label: SharedString = self.labels.clear.replace("{name}", &passenger.name).into();
        let focus = window
            .use_keyed_state("clear-focus", cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let ringed = focus_visible("clear-ringed", &focus, window, cx);
        if !shown {
            // Tab goes on from here after a press on it took it away.
            let place = div().id("clear").absolute().track_focus(&focus);
            return place.into_any_element();
        }
        let pointer = pointer("clear-pointer", window, cx);
        let (color, background) = if pointer.hovered {
            (theme.foreground, theme.muted)
        } else {
            (theme.muted_foreground, alpha(theme.muted, 0.))
        };
        let color = animated("clear-color", color, Transition::CSS, window, cx);
        let background = animated("clear-background", background, Transition::CSS, window, cx);
        let (map, passenger) = (self.clone(), passenger.clone());
        let button = pointer
            .track(div().id("clear"))
            .relative()
            .size_7()
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .text_color(color)
            .bg(background)
            .cursor(CursorStyle::PointingHand)
            .role(Role::Button)
            .aria_label(label.clone())
            .track_focus(&focus.tab_stop(true))
            .on_click(move |_, window, cx| map.clear(&passenger, window, cx))
            .when(ringed, |this| {
                this.child(box_shadow(px(14.), [ring(2., theme.muted_foreground)]))
            })
            .child(lucide::X.size_3p5());
        let tooltip = Tooltip::new("clear-tip").label(label);
        tooltip.child(button).into_any_element()
    }
}

/// The seat and its price at the end of a passenger's row, and those on their way out.
fn places(place: Option<Place>, window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
    let theme = *cx.theme();
    let reduce = motion::reduced_motion(cx);
    let enter = Transition::tween(0.2, Ease::OUT);
    let exit = Transition::tween(0.12, Ease::OUT);
    let places = presence_list("places", place.as_slice(), enter, exit, window, cx);
    let row = bounds_tracker("row", window, cx);
    let left = row.get(cx).map(|bounds| bounds.left());
    let mut elements = vec![row.probe().into_any_element()];
    for Present {
        key,
        presence,
        initial,
    } in places
    {
        let shown = if initial && presence.open {
            1.
        } else {
            presence.progress
        };
        let bounds = bounds_tracker(SharedString::from(format!("at-{}", key.seat)), window, cx);
        let (from, blur) = if reduce { (0., 0.) } else { (6., 4.) };
        let from = if presence.open { from } else { -from };
        let content = div()
            .text_right()
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(text(key.seat).nowrap().tabular()),
            )
            .child(
                div()
                    .type_xs()
                    .text_color(theme.muted_foreground)
                    .child(text(key.price).nowrap().tabular()),
            );
        let content = effect(content)
            .transform(Transform::new().translate(0., from * (1. - shown)))
            .opacity(shown)
            .blur(blur * (1. - shown));
        let element = if presence.open {
            div()
                .relative()
                .flex_none()
                .child(bounds.probe())
                .child(content)
        } else {
            // It leaves from where it was, and what comes after it takes its place at once.
            let at = bounds.get(cx).zip(left);
            let at = at.map_or(px(0.), |(bounds, left)| bounds.left() - left);
            div()
                .absolute()
                .left(at)
                .top_0()
                .h_full()
                .flex()
                .items_center()
                .child(content)
        };
        elements.push(element.into_any_element());
    }
    elements
}

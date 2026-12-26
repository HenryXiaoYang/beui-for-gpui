//! A day's row: the switch, its hours, and what can be done with them.

use super::{
    AvailabilitySchedulerLabels, Day, Format, copy, fill, icon_button,
    model::{DayAvailability, Edge, TimeRange, choices, index},
};
use crate::{
    Transform,
    modal::inert,
    motion::{Present, presence_list},
    movement::{Places, placed},
    prelude::*,
    select::{Select, SelectItem},
    switch::Switch,
    tooltip::Tooltip,
};
use gpui::{Entity, Role};
use jiff::civil::{Time, Weekday};
use std::rc::Rc;

/// Tells a range from the others of its day for as long as it is there.
pub(super) type RangeKey = usize;

pub(super) type OnDay = Rc<dyn Fn(Change, &mut Window, &mut App)>;

/// What someone does to a day.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Change {
    Enabled(bool),
    Add,
    Remove(usize),
    Set(usize, Edge, Time),
    /// Gives its hours to these days too.
    Copy(Vec<Weekday>),
}

/// The one list of times that is open.
pub(super) type Panel = (Weekday, RangeKey, Edge);

/// One of the rows a day shows.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Line {
    Range(RangeKey),
    Unavailable,
}

pub(super) struct Row<'a> {
    pub day: Weekday,
    pub state: &'a Day,
    pub slots: &'a Rc<[i32]>,
    pub labels: &'a Rc<AvailabilitySchedulerLabels>,
    pub format: &'a Format,
    pub panel: &'a Entity<Option<Panel>>,
    pub on_change: OnDay,
    /// Everything is in one row, in a window that is wide enough.
    pub wide: bool,
}

impl Row<'_> {
    pub fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let name = self.labels.weekdays[index(self.day)].clone();
        let toggle = self.on_change.clone();
        let switch = Switch::new("switch")
            .checked(self.state.hours.enabled)
            .aria_label(fill(&self.labels.toggle_day, &name))
            .on_change(move |on, window, cx| toggle(Change::Enabled(on), window, cx));
        let title = div()
            .flex()
            .items_center()
            .gap_2p5()
            .child(effect(switch).transform(Transform::new().scale(0.9)))
            .child(
                div()
                    .type_sm()
                    .medium()
                    .text_color(theme.foreground)
                    .child(text(name.clone())),
            );
        let actions = self.actions(&name, window, cx);
        let hours = self.hours(window, cx);
        let row = div().relative().flex().py_4().w_full();
        if self.wide {
            row.items_start()
                .gap_4()
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .w(px(144.))
                        .items_center()
                        .pt_1()
                        .child(title),
                )
                .child(hours)
                .child(div().flex_none().pt_0p5().child(actions))
        } else {
            let head = div().flex().items_center().justify_between();
            row.flex_col()
                .gap_3()
                .child(head.child(title).child(actions))
                .child(hours)
        }
    }

    fn actions(
        &self,
        name: &SharedString,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let add = self.on_change.clone();
        let button = icon_button("add", None, window, cx)
            .label(fill(&self.labels.add_range, name))
            .on_click(move |window, cx| add(Change::Add, window, cx))
            .icon(lucide::PLUS.size_4());
        let tip = Tooltip::new("add-tip")
            .label(self.labels.add_time.clone())
            .child(button);
        let copy = self.on_change.clone();
        let copy = move |days, window: &mut Window, cx: &mut App| {
            copy(Change::Copy(days), window, cx);
        };
        div()
            .flex()
            .items_center()
            .gap_1()
            .child(tip)
            .child(copy::menu(self.day, self.labels, Rc::new(copy), window, cx))
    }

    /// The day's ranges, or that there are none.
    fn hours(&self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let Day { hours, keys } = self.state;
        let lines = if hours.enabled {
            keys.iter().copied().map(Line::Range).collect()
        } else {
            vec![Line::Unavailable]
        };
        let known = window.use_keyed_state("known", cx, |_, _| Vec::<(RangeKey, TimeRange)>::new());
        let places = window.use_keyed_state("places", cx, |_, _| Places::default());
        let spring = motion::SPRING_LAYOUT;
        let present = presence_list("lines", &lines, spring, spring, window, cx);
        // Ranges that are on their way out show what they last did.
        let known = known.update(cx, |known, _| {
            known.retain(|(key, _)| {
                !keys.contains(key) && present.iter().any(|line| line.key == Line::Range(*key))
            });
            known.extend(keys.iter().copied().zip(hours.ranges.iter().copied()));
            known.clone()
        });
        let rows: Vec<_> = present
            .into_iter()
            .map(|item| {
                let Present {
                    key,
                    presence,
                    initial,
                } = item;
                let id: SharedString = format!("{key:?}").into();
                window.with_id(id.clone(), |window| {
                    let open = presence.open;
                    // Opacity, shift and blur.
                    let away = match (reduce, key, open) {
                        (true, ..) => [0., 0., 0.],
                        (_, Line::Range(_), true) => [0., -6., 4.],
                        (_, Line::Range(_), false) => [0., -4., 4.],
                        (_, Line::Unavailable, _) => [0., -4., 0.],
                    };
                    let here = [1., 0., 0.];
                    let from = if initial { here } else { away };
                    let to = if open { here } else { away };
                    let y = animated_from("y", from[1], to[1], spring, window, cx);
                    let fade = spring.from_rest();
                    let [opacity, _, blur] = animated_from("shown", from, to, fade, window, cx);
                    let line = match key {
                        Line::Unavailable => div()
                            .type_sm()
                            .py(px(if self.wide { 8. } else { 4. }))
                            .text_color(theme.muted_foreground)
                            .child(text(self.labels.unavailable.clone()).id("unavailable"))
                            .into_any_element(),
                        Line::Range(key) => {
                            // One on its way out can't be changed.
                            let nth = keys.iter().position(|known| *known == key);
                            let nth = nth.filter(|_| open);
                            let range = known.iter().find(|(known, _)| *known == key);
                            let range = range.map_or(TimeRange::WORKDAY, |(_, range)| *range);
                            self.range(key, nth, range, window, cx).into_any_element()
                        }
                    };
                    let line = effect(inert(line, !open))
                        .transform(Transform::new().translate(0., y))
                        .opacity(opacity)
                        .blur(blur);
                    let line = div().id(id.clone()).max_w_full().min_w_0().child(line);
                    placed(line, &places, id, open)
                })
            })
            .collect();
        div()
            .id("hours")
            .relative()
            .flex()
            .flex_col()
            .when(self.wide, |this| this.flex_1())
            .min_w_0()
            .gap_2()
            .child(Places::probe(&places))
            .children(rows)
    }

    /// `nth` is `None` for one that is on its way out.
    fn range(
        &self,
        key: RangeKey,
        nth: Option<usize>,
        range: TimeRange,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let [start, end] = [Edge::Start, Edge::End].map(|edge| {
            let field = self.field((self.day, key, edge), nth, range, window, cx);
            div()
                .flex_1()
                .min_w_0()
                .when(self.wide, |this| this.max_w(px(132.)))
                .child(field)
        });
        let remove = self.on_change.clone();
        let button = icon_button("remove", None, window, cx)
            .label(self.labels.remove_range.clone())
            .on_click(move |window, cx| {
                if let Some(nth) = nth {
                    remove(Change::Remove(nth), window, cx);
                }
            })
            .icon(lucide::X.size_4());
        let tip = Tooltip::new("remove-tip")
            .label(self.labels.remove.clone())
            .child(button);
        div()
            .id("range")
            .role(Role::Group)
            .aria_label(format!(
                "{} – {}",
                (self.format)(range.start),
                (self.format)(range.end)
            ))
            .relative()
            .flex()
            .items_center()
            .gap_2()
            .child(start)
            .child(
                div()
                    .flex_none()
                    .type_base()
                    .text_color(theme.muted_foreground)
                    .child(text("–")),
            )
            .child(end)
            .child(tip)
    }

    fn field(
        &self,
        id: Panel,
        nth: Option<usize>,
        range: TimeRange,
        window: &mut Window,
        cx: &mut App,
    ) -> Select {
        let edge = id.2;
        let (time, name, key) = match edge {
            Edge::Start => (range.start, &self.labels.start, "start"),
            Edge::End => (range.end, &self.labels.end, "end"),
        };
        let open = nth.is_some() && *self.panel.read(cx) == Some(id);
        // Until its list opens a field needs no other times than its own. With a short step and
        // many ranges a week would have thousands of them.
        let opened = SharedString::from(format!("{key}-opened"));
        let opened = window.use_keyed_state(opened, cx, |_, _| false);
        let opened = opened.update(cx, |opened, _| {
            *opened |= open;
            *opened
        });
        let options = if opened {
            choices(self.slots, range, edge)
        } else {
            vec![time]
        };
        let items = options
            .iter()
            .map(|time| SelectItem::new(value(*time)).label((self.format)(*time)));
        let (panel, set) = (self.panel.clone(), self.on_change.clone());
        Select::new(key)
            .value(Some(value(time)))
            .items(items)
            .tabular()
            .list_height(px(224.))
            .aria_label(name.clone())
            .open(open)
            .on_open_change(move |open, _, cx| {
                panel.update(cx, |panel, cx| {
                    if open {
                        *panel = Some(id);
                    } else if *panel == Some(id) {
                        *panel = None;
                    }
                    cx.notify();
                });
            })
            .on_change(move |picked, window, cx| {
                let time = options.iter().find(|time| value(**time) == **picked);
                if let Some((nth, time)) = nth.zip(time) {
                    set(Change::Set(nth, edge, *time), window, cx);
                }
            })
    }
}

fn value(time: Time) -> String {
    format!("{:02}:{:02}", time.hour(), time.minute())
}

/// What `change` makes of `hours`, but for [`Change::Copy`], which is about other days.
pub(super) fn apply(hours: &mut DayAvailability, change: &Change, slots: &[i32]) {
    match change {
        Change::Enabled(on) => hours.set_enabled(*on),
        Change::Add => hours.add(),
        Change::Remove(nth) => hours.remove(*nth),
        Change::Set(nth, edge, time) => hours.set(*nth, *edge, *time, slots),
        Change::Copy(_) => {}
    }
}

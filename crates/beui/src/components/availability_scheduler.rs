//! Hours for each day of a week.

mod copy;
mod day;
mod model;

pub use model::{DayAvailability, TimeRange, WeekAvailability};

use crate::{
    Transform,
    interaction::focus_visible,
    movement::{Places, placed},
    prelude::*,
};
use day::{Change, Panel, RangeKey, Row};
use gpui::{CursorStyle, FocusHandle, Role, accesskit::HasPopup};
use jiff::civil::{Time, Weekday};
use model::{WEEKDAYS, index};
use std::rc::Rc;

type Format = Rc<dyn Fn(Time) -> SharedString>;
type OnChange = Rc<dyn Fn(&WeekAvailability, &mut Window, &mut App)>;

/// What an [`AvailabilityScheduler`] says. `{day}` is the name of a weekday.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AvailabilitySchedulerLabels {
    /// Names of the days from Monday on, in the rows and wherever `{day}` stands.
    pub weekdays: [SharedString; 7],
    /// Name of the switch of a day for screen readers, "Toggle {day} availability" by default.
    pub toggle_day: SharedString,
    /// Shown in place of the times of a day that is off, "Unavailable" by default.
    pub unavailable: SharedString,
    /// Tooltip of the plus button of a day, "Add time" by default.
    pub add_time: SharedString,
    /// Name of the plus button for screen readers, "Add time range to {day}" by default.
    pub add_range: SharedString,
    /// Tooltip of the cross beside a range, "Remove" by default.
    pub remove: SharedString,
    /// Name of the cross beside a range for screen readers, "Remove time range" by default.
    pub remove_range: SharedString,
    /// Tooltip of the copy button of a day, "Copy times" by default.
    pub copy_times: SharedString,
    /// Name of the copy button for screen readers, "Copy {day} hours to other days" by default.
    pub copy_day: SharedString,
    /// Heading of the list of days to copy to, "Copy times to" by default.
    pub copy_to: SharedString,
    /// Text of the button that copies to all other days at once, "Every day" by default.
    pub every_day: SharedString,
    /// Text of the button that copies to the days that are ticked, "Apply" by default.
    pub apply: SharedString,
    /// Name of the first time of a range for screen readers, "Start" by default.
    pub start: SharedString,
    /// Name of the second time of a range for screen readers, "End" by default.
    pub end: SharedString,
}

impl Default for AvailabilitySchedulerLabels {
    fn default() -> Self {
        Self {
            weekdays: [
                "Monday".into(),
                "Tuesday".into(),
                "Wednesday".into(),
                "Thursday".into(),
                "Friday".into(),
                "Saturday".into(),
                "Sunday".into(),
            ],
            toggle_day: "Toggle {day} availability".into(),
            unavailable: "Unavailable".into(),
            add_time: "Add time".into(),
            add_range: "Add time range to {day}".into(),
            remove: "Remove".into(),
            remove_range: "Remove time range".into(),
            copy_times: "Copy times".into(),
            copy_day: "Copy {day} hours to other days".into(),
            copy_to: "Copy times to".into(),
            every_day: "Every day".into(),
            apply: "Apply".into(),
            start: "Start".into(),
            end: "End".into(),
        }
    }
}

fn fill(label: &SharedString, day: &str) -> SharedString {
    label.replace("{day}", day).into()
}

/// The hours of a week. Each day is switched on and off, has one or more ranges of time, and can
/// give its hours to other days.
///
/// A range always ends after it starts, on the same day: choosing one end past the other moves
/// that too.
///
/// It keeps its own state, starting from [`default_value`](Self::default_value). Pass
/// [`value`](Self::value) to keep the state yourself.
///
/// ```
/// # use beui::availability_scheduler::{AvailabilityScheduler, WeekAvailability};
/// AvailabilityScheduler::new("hours")
///     .default_value(WeekAvailability::default())
///     .step(15)
///     .on_change(|week, _, _| {
///         for (weekday, day) in week.days() {
///             println!("{weekday:?}: {:?}", day.hours());
///         }
///     });
/// ```
#[derive(IntoElement)]
pub struct AvailabilityScheduler {
    id: ElementId,
    value: Option<WeekAvailability>,
    default_value: WeekAvailability,
    step: u32,
    labels: AvailabilitySchedulerLabels,
    format: Format,
    on_change: Option<OnChange>,
    style: StyleRefinement,
}

impl AvailabilityScheduler {
    /// Starts with Monday to Friday from 9 to 5. `id` must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: WeekAvailability::default(),
            step: 30,
            labels: AvailabilitySchedulerLabels::default(),
            format: Rc::new(|time| time.strftime("%-I:%M %p").to_string().into()),
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// The hours, for controlled use: they then only change when you pass others.
    pub fn value(mut self, value: WeekAvailability) -> Self {
        self.value = Some(value);
        self
    }

    /// The hours it starts with when it keeps its own state.
    pub fn default_value(mut self, value: WeekAvailability) -> Self {
        self.default_value = value;
        self
    }

    /// Called with the whole week when anything in it changes, controlled or not.
    pub fn on_change(
        mut self,
        handler: impl Fn(&WeekAvailability, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Minutes between the times to choose from, 30 by default. A time in between that is already
    /// set can be kept.
    pub fn step(mut self, minutes: u32) -> Self {
        self.step = minutes;
        self
    }

    /// Writes the times another way. "9:00 AM" by default.
    pub fn format(mut self, format: impl Fn(Time) -> SharedString + 'static) -> Self {
        self.format = Rc::new(format);
        self
    }

    /// Replaces the names of the days and the other texts, which are in English.
    pub fn labels(mut self, labels: AvailabilitySchedulerLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl Styled for AvailabilityScheduler {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// A day's hours, with a key for each range that lasts as long as it does.
#[derive(Clone, Default)]
struct Day {
    hours: DayAvailability,
    keys: Vec<RangeKey>,
}

/// The week as it is drawn.
#[derive(Default)]
struct Week {
    days: [Day; 7],
    next: RangeKey,
}

impl Week {
    fn new(week: &WeekAvailability) -> Self {
        let mut this = Self::default();
        this.follow(week);
        this
    }

    /// Takes over `week` and finds out which of its ranges are those from before: the ones at the
    /// start and at the end that are the same, and between them as many as there were.
    fn follow(&mut self, week: &WeekAvailability) {
        for (weekday, hours) in week.days() {
            let day = &mut self.days[index(weekday)];
            let (old, new) = (&day.hours.ranges, &hours.ranges);
            if old.len() != new.len() {
                let least = old.len().min(new.len());
                let same = |(a, b): &(&TimeRange, &TimeRange)| a == b;
                let head = old.iter().zip(new).take_while(same).count();
                let tail = old.iter().rev().zip(new.iter().rev());
                let tail = tail.take(least - head).take_while(same).count();
                let after = day.keys.split_off(old.len() - tail);
                day.keys.truncate(least - tail);
                while day.keys.len() + tail < new.len() {
                    day.keys.push(self.next);
                    self.next += 1;
                }
                day.keys.extend(after);
            }
            if day.hours != *hours {
                day.hours = hours.clone();
            }
        }
    }

    /// Makes `change` to a day, and keeps the keys that go with it.
    fn change(&mut self, weekday: Weekday, change: &Change, slots: &[i32]) {
        let day = &mut self.days[index(weekday)];
        day::apply(&mut day.hours, change, slots);
        if let Change::Remove(nth) = change
            && *nth < day.keys.len()
        {
            day.keys.remove(*nth);
        }
        while day.keys.len() < day.hours.ranges.len() {
            day.keys.push(self.next);
            self.next += 1;
        }
        if let Change::Copy(days) = change {
            let hours = day.hours.clone();
            for target in days {
                let first = self.next;
                self.next += hours.ranges.len();
                self.days[index(*target)] = Day {
                    keys: (first..self.next).collect(),
                    hours: hours.clone(),
                };
            }
        }
    }

    fn value(&self) -> WeekAvailability {
        let mut value = WeekAvailability::closed();
        for weekday in WEEKDAYS {
            value[weekday] = self.days[index(weekday)].hours.clone();
        }
        value
    }

    fn has(&self, (weekday, key, _): Panel) -> bool {
        let day = &self.days[index(weekday)];
        day.hours.enabled && day.keys.contains(&key)
    }
}

impl RenderOnce for AvailabilityScheduler {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let first = self.value.as_ref().unwrap_or(&self.default_value);
            let week = window.use_keyed_state("week", cx, |_, _| Week::new(first));
            if let Some(value) = &self.value {
                week.update(cx, |week, _| week.follow(value));
            }
            let panel = window.use_keyed_state("panel", cx, |_, _| None::<Panel>);
            // A field that is gone can't say that its list is closed.
            let gone = panel.read(cx).is_some_and(|open| !week.read(cx).has(open));
            if gone {
                panel.update(cx, |panel, _| *panel = None);
            }
            let slots: Rc<[i32]> = model::slots(self.step).into();
            let labels = Rc::new(self.labels);
            let wide = window.viewport_size().width >= px(640.);
            let places = window.use_keyed_state("places", cx, |_, _| Places::default());
            let rows: Vec<_> = WEEKDAYS
                .into_iter()
                .map(|weekday| {
                    let key: SharedString = format!("{weekday:?}").into();
                    let state = week.read(cx).days[index(weekday)].clone();
                    let (week, times) = (week.clone(), slots.clone());
                    let on_change = self.on_change.clone();
                    let change = move |change: Change, window: &mut Window, cx: &mut App| {
                        // An app that keeps the week has the last word, but which ranges are left
                        // is only known here.
                        let value = week.update(cx, |week, cx| {
                            week.change(weekday, &change, &times);
                            cx.notify();
                            week.value()
                        });
                        if let Some(on_change) = &on_change {
                            on_change(&value, window, cx);
                        }
                    };
                    window.with_id(key.clone(), |window| {
                        let row = Row {
                            day: weekday,
                            state: &state,
                            slots: &slots,
                            labels: &labels,
                            format: &self.format,
                            panel: &panel,
                            on_change: Rc::new(change),
                            wide,
                        };
                        let row = div()
                            .id(key.clone())
                            .w_full()
                            .role(Role::Group)
                            .aria_label(labels.weekdays[index(weekday)].clone())
                            .when(weekday != Weekday::Sunday, |this| {
                                this.border_b_1().border_color(theme.border)
                            })
                            .child(row.render(window, cx));
                        placed(row, &places, key, true)
                    })
                })
                .collect();
            let mut root = div()
                .id(id)
                .relative()
                .flex()
                .flex_col()
                .w_full()
                .max_w(px(576.))
                .child(Places::probe(&places))
                .children(rows);
            root.style().refine(&self.style);
            root
        })
    }
}

type OnClick = Box<dyn Fn(&mut Window, &mut App)>;

/// A round button for one icon.
fn icon_button(
    id: &'static str,
    focus: Option<&FocusHandle>,
    window: &mut Window,
    cx: &mut App,
) -> IconButton {
    let own = window.with_id(id, |window| {
        window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
    });
    IconButton {
        id,
        focus: focus.unwrap_or(own.read(cx)).clone(),
        label: SharedString::default(),
        expanded: None,
        icon: None,
        on_click: None,
    }
}

#[derive(IntoElement)]
struct IconButton {
    id: &'static str,
    focus: FocusHandle,
    label: SharedString,
    expanded: Option<bool>,
    icon: Option<AnyElement>,
    on_click: Option<OnClick>,
}

impl IconButton {
    fn label(mut self, label: SharedString) -> Self {
        self.label = label;
        self
    }

    fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for IconButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        window.with_id(self.id, |window| {
            let pointer = pointer("pointer", window, cx);
            let (background, color) = if pointer.hovered {
                (theme.muted, theme.foreground)
            } else {
                (gpui::transparent_black(), theme.muted_foreground)
            };
            let background = animated("background", background, Transition::CSS, window, cx);
            let color = animated("color", color, Transition::CSS, window, cx);
            let pressed = pointer.pressed && !motion::reduced_motion(cx);
            let scale = if pressed { 0.86 } else { 1. };
            let scale = animated("scale", scale, motion::SPRING_PRESS, window, cx);
            let ringed = focus_visible("ring", &self.focus, window, cx);
            let button = div()
                .id(self.id)
                .relative()
                .flex()
                .flex_none()
                .size_8()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(background)
                .text_color(color)
                .cursor(CursorStyle::PointingHand)
                .role(Role::Button)
                .aria_label(self.label)
                .when_some(self.expanded, |this, open| {
                    this.aria_expanded(open)
                        .aria(|node| node.set_has_popup(HasPopup::Dialog))
                })
                .track_focus(&self.focus.tab_index(0).tab_stop(true))
                .when(ringed, |this| {
                    this.child(box_shadow(px(16.), [ring(2., theme.ring)]))
                })
                .when_some(self.on_click, |this, on_click| {
                    this.on_click(move |_, window, cx| on_click(window, cx))
                })
                .children(self.icon);
            effect(pointer.track(button)).transform(Transform::new().scale(scale))
        })
    }
}

#[cfg(test)]
mod tests;

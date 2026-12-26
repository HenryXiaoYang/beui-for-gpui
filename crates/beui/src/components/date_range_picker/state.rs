//! What a picker remembers, and the handle its parts and the app work it with.

use super::{
    labels::{DateRangePickerLabels, DateStyle, fill},
    model::{DateRange, DateRangePickerView, Rules, Step, shift_month},
    trigger::Glide,
};
use crate::{popover::PopoverHandle, prelude::*};
use gpui::{Entity, FocusHandle, Task};
use jiff::civil::Date;
use std::{rc::Rc, time::Duration};

pub(super) type OnChange = Rc<dyn Fn(Option<DateRange>, &mut Window, &mut App)>;
pub(super) type OnOpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;
pub(super) type Format = Rc<dyn Fn(Date, DateStyle) -> SharedString>;

pub(super) struct State {
    /// The selection and whether the panel is open, while they aren't controlled.
    pub value: Option<DateRange>,
    pub open: bool,
    /// As last rendered.
    pub was_open: bool,
    pub was_single: bool,
    pub was_view: DateRangePickerView,
    /// The month that is shown and the date Tab reaches in it, before the limits are applied.
    pub month: Date,
    pub cursor: Option<Date>,
    /// The date a range that has only been started would end on.
    pub preview: Option<Date>,
    /// Which way the calendar moved last.
    pub forward: bool,
    pub view: DateRangePickerView,
    pub year_page: i16,
    /// Whether the months or years take the focus as they appear.
    pub focus_choices: bool,
    pub announcement: SharedString,
    pub focus: Focus,
}

struct Today {
    shown: Date,
    _watch: Task<()>,
}

/// The date here. A calendar that stays on screen past midnight goes along.
pub(super) fn today(window: &mut Window, cx: &mut App) -> Date {
    let now = crate::env::now(cx).date();
    let today = window.use_keyed_state("today", cx, |_, cx| Today {
        shown: now,
        // A single timer until midnight would come too late after the computer has slept, or been
        // taken to another time zone.
        _watch: cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_secs(60))
                    .await;
                let looked = this.update(cx, |today: &mut Today, cx| {
                    if crate::env::now(cx).date() != today.shown {
                        cx.notify();
                    }
                });
                if looked.is_err() {
                    break;
                }
            }
        }),
    });
    today.update(cx, |today, _| today.shown = now);
    now
}

#[derive(Clone)]
pub(super) struct Focus {
    /// Whichever date Tab reaches.
    pub grid: FocusHandle,
    /// Whichever month or year Tab reaches.
    pub choices: FocusHandle,
    pub month: FocusHandle,
    pub year: FocusHandle,
}

impl Focus {
    pub fn new(cx: &mut App) -> Self {
        Self {
            grid: cx.focus_handle(),
            choices: cx.focus_handle(),
            month: cx.focus_handle(),
            year: cx.focus_handle(),
        }
    }
}

/// A [`DateRangePicker`](super::DateRangePicker) as it was drawn last, for its parts and for
/// controls of your own. Clone it into listeners.
#[derive(Clone)]
pub struct DateRangePickerHandle {
    pub(super) picker: Rc<Picker>,
    popover: Option<PopoverHandle>,
}

pub(super) struct Picker {
    pub state: Entity<State>,
    pub rules: Rules,
    pub value: Option<DateRange>,
    /// The value, and after it the open state, are the app's.
    pub controlled: [bool; 2],
    pub open: bool,
    pub close_on_select: bool,
    pub on_change: Option<OnChange>,
    pub on_open_change: Option<OnOpenChange>,
    pub presets: Vec<(SharedString, DateRange)>,
    pub label: SharedString,
    pub labels: Rc<DateRangePickerLabels>,
    pub format: Format,
    pub show_summary: bool,
    pub today: Date,
    pub month: Date,
    pub active: Option<Date>,
    /// The selection, or what it would be with a click where the pointer is.
    pub shown: Option<DateRange>,
    pub view: DateRangePickerView,
    pub year_page: i16,
    pub forward: bool,
    pub focus: Focus,
    pub glide: Glide,
}

impl DateRangePickerHandle {
    pub(super) fn new(picker: Picker) -> Self {
        Self {
            picker: Rc::new(picker),
            popover: None,
        }
    }

    pub(super) fn with_popover(&self, popover: &PopoverHandle) -> Self {
        Self {
            picker: self.picker.clone(),
            popover: Some(popover.clone()),
        }
    }

    /// The popover the calendar is in, for a trigger of your own: it should track the popover's
    /// focus handle. `None` for a calendar in the page.
    pub fn popover(&self) -> Option<&PopoverHandle> {
        self.popover.as_ref()
    }

    /// The selection as it was drawn last, or `None`. A range that has only been started has no
    /// last day.
    pub fn value(&self) -> Option<DateRange> {
        self.picker.value
    }

    /// Whether the popover is open. It means nothing for a calendar in the page.
    pub fn is_open(&self) -> bool {
        self.picker.open
    }

    /// Whether the whole picker is disabled. Single dates can be unavailable apart from that: see
    /// [`is_available`](Self::is_available).
    pub fn is_disabled(&self) -> bool {
        self.picker.rules.disabled
    }

    /// The first day of the month that is shown.
    pub fn month(&self) -> Date {
        self.picker.month
    }

    /// Whether days, months or years show now, which is what [`previous`](Self::previous) and
    /// [`next`](Self::next) page through.
    pub fn view(&self) -> DateRangePickerView {
        self.picker.view
    }

    /// The accessible name of the calendar.
    pub fn label(&self) -> SharedString {
        self.picker.label.clone()
    }

    /// `date` as this picker writes it.
    pub fn format(&self, date: Date, style: DateStyle) -> SharedString {
        (self.picker.format)(date, style)
    }

    /// Whether `date` can be picked.
    pub fn is_available(&self, date: Date) -> bool {
        !self.picker.rules.unavailable(date)
    }

    fn current(&self, cx: &App) -> Option<DateRange> {
        if self.picker.controlled[0] {
            self.picker.value
        } else {
            let value = self.picker.state.read(cx).value;
            value.map(|range| self.picker.rules.normal(range))
        }
    }

    /// The month that is shown and the date Tab reaches, now.
    fn place(&self, cx: &App) -> (Date, Option<Date>) {
        let rules = &self.picker.rules;
        let state = self.picker.state.read(cx);
        let month = rules.clamp_month(state.month);
        (month, rules.active(month, state.cursor))
    }

    fn update(&self, cx: &mut App, change: impl FnOnce(&mut State)) {
        self.picker.state.update(cx, |state, cx| {
            change(state);
            cx.notify();
        });
    }

    fn announce(&self, announcement: SharedString, cx: &mut App) {
        self.update(cx, |state| state.announcement = announcement);
    }

    /// Selects a range, or nothing. A range that isn't available changes nothing.
    pub fn set_value(&self, range: Option<DateRange>, window: &mut Window, cx: &mut App) {
        let picker = &self.picker;
        let next = range.map(|range| picker.rules.normal(range));
        if picker.rules.disabled || next.is_some_and(|next| !picker.rules.range_available(next)) {
            return;
        }
        self.update(cx, |state| {
            if !picker.controlled[0] {
                state.value = next;
            }
            state.preview = None;
        });
        if let Some(on_change) = &picker.on_change {
            on_change(next, window, cx);
        }
        let complete = next.is_some_and(|next| next.to.is_some());
        if complete && picker.open && picker.close_on_select {
            self.set_open(false, window, cx);
        }
    }

    /// Opens or closes the popover. A controlled one asks its owner to.
    pub fn set_open(&self, open: bool, window: &mut Window, cx: &mut App) {
        if !self.picker.controlled[1] {
            self.update(cx, |state| state.open = open);
        }
        if let Some(on_open_change) = &self.picker.on_open_change {
            on_open_change(open, window, cx);
        }
    }

    /// What a click on `date` does: it starts a range or ends the one that was started.
    pub fn select(&self, date: Date, window: &mut Window, cx: &mut App) {
        let (rules, labels) = (&self.picker.rules, self.picker.labels.clone());
        if rules.unavailable(date) {
            return;
        }
        self.update(cx, |state| state.cursor = Some(date));
        let written = self.format(date, DateStyle::Full);
        let announcement = match self.current(cx) {
            _ if rules.single => {
                self.set_value(Some(DateRange::day(date)), window, cx);
                fill(&labels.single_selected, &[("date", &written)])
            }
            Some(DateRange { from, to: None }) => {
                let next = DateRange::new(from, date);
                if rules.range_available(next) {
                    self.set_value(Some(next), window, cx);
                    let [from, to] = [from.min(date), from.max(date)]
                        .map(|day| self.format(day, DateStyle::Short));
                    fill(&labels.range_selected, &[("from", &from), ("to", &to)])
                } else {
                    labels.range_unavailable.clone()
                }
            }
            _ => {
                self.set_value(Some(DateRange::starting(date)), window, cx);
                fill(&labels.start_selected, &[("date", &written)])
            }
        };
        self.announce(announcement, cx);
    }

    /// Selects nothing.
    pub fn clear(&self, window: &mut Window, cx: &mut App) {
        let picker = &self.picker;
        if picker.rules.disabled {
            return;
        }
        // The button that was pressed can't keep the focus: it has nothing left to do.
        let focus = match picker.view {
            DateRangePickerView::Days => &picker.focus.grid,
            DateRangePickerView::Months => &picker.focus.month,
            DateRangePickerView::Years => &picker.focus.year,
        };
        focus.focus(window, cx);
        self.set_value(None, window, cx);
        let labels = &picker.labels;
        let cleared = if picker.rules.single {
            &labels.single_cleared
        } else {
            &labels.cleared
        };
        self.announce(cleared.clone(), cx);
    }

    /// Selects a range by its name and shows its first month.
    pub fn select_preset(
        &self,
        name: impl Into<SharedString>,
        range: DateRange,
        window: &mut Window,
        cx: &mut App,
    ) {
        let picker = &self.picker;
        let range = picker.rules.normal(range);
        if !picker.rules.range_available(range) {
            return;
        }
        if picker.view != DateRangePickerView::Days {
            self.close_choices(window, cx);
        }
        self.set_value(Some(range), window, cx);
        let selected = fill(&picker.labels.preset_selected, &[("name", &name.into())]);
        let (month, _) = self.place(cx);
        self.update(cx, |state| {
            state.forward = range.from >= month;
            state.month = range.from.first_of_month();
            state.cursor = Some(range.from);
            state.announcement = selected;
        });
    }

    /// Shows the month of `date`, or the nearest one within the limits.
    pub fn go_to_month(&self, date: Date, window: &mut Window, cx: &mut App) {
        let rules = &self.picker.rules;
        if rules.disabled {
            return;
        }
        let next = rules.clamp_month(date);
        let (month, _) = self.place(cx);
        self.update(cx, |state| {
            state.forward = next >= month;
            state.month = next;
            state.cursor = Some(next);
            state.preview = None;
        });
        if self.picker.view != DateRangePickerView::Days {
            self.close_choices(window, cx);
        }
    }

    /// Moves by months and stays on the same day if both have it.
    fn navigate(&self, from: Date, months: i32, cx: &mut App) {
        let Some(next) = shift_month(from, months) else {
            return;
        };
        if !self.picker.rules.has_month(next.first_of_month()) {
            return;
        }
        self.update(cx, |state| {
            state.forward = months > 0;
            state.month = next.first_of_month();
            state.cursor = Some(next);
            state.preview = None;
        });
    }

    /// Shows the previous month, or the previous year or page of years while choosing one.
    pub fn previous(&self, window: &mut Window, cx: &mut App) {
        if self.has_previous() {
            self.page(-1, window, cx);
        }
    }

    /// Shows the next month, or the next year or page of years while choosing one.
    pub fn next(&self, window: &mut Window, cx: &mut App) {
        if self.has_next() {
            self.page(1, window, cx);
        }
    }

    /// Whether [`previous`](Self::previous) would go anywhere: `false` at the limit of
    /// [`min`](super::DateRangePicker::min) and while disabled.
    pub fn has_previous(&self) -> bool {
        let Picker { rules, view, .. } = &*self.picker;
        !rules.disabled
            && match view {
                DateRangePickerView::Days => self.has_neighbor(-1),
                DateRangePickerView::Months => self.picker.month.year() > rules.years().0,
                DateRangePickerView::Years => self.picker.year_page > rules.year_pages().0,
            }
    }

    /// Whether [`next`](Self::next) would go anywhere: `false` at the limit of
    /// [`max`](super::DateRangePicker::max) and while disabled.
    pub fn has_next(&self) -> bool {
        let Picker { rules, view, .. } = &*self.picker;
        !rules.disabled
            && match view {
                DateRangePickerView::Days => self.has_neighbor(1),
                DateRangePickerView::Months => self.picker.month.year() < rules.years().1,
                DateRangePickerView::Years => self.picker.year_page < rules.year_pages().1,
            }
    }

    fn has_neighbor(&self, step: i32) -> bool {
        shift_month(self.picker.month, step).is_some_and(|month| self.picker.rules.has_month(month))
    }

    fn page(&self, step: i16, window: &mut Window, cx: &mut App) {
        let Picker {
            rules, view, focus, ..
        } = &*self.picker;
        let (month, active) = self.place(cx);
        let forward = step > 0;
        // A button that reaches a limit is disabled and loses the focus.
        let (at_limit, focus) = match view {
            DateRangePickerView::Days => {
                let from = active.unwrap_or(month);
                self.navigate(from, step.into(), cx);
                let at = shift_month(from, step.into()).map(Date::first_of_month);
                let limits = [rules.min, rules.max].map(|limit| limit.map(Date::first_of_month));
                (at.is_some() && limits.contains(&at), &focus.month)
            }
            DateRangePickerView::Months => {
                let next = shift_month(month, i32::from(step) * 12).unwrap_or(month);
                let next = rules.clamp_month(next);
                self.update(cx, |state| {
                    state.forward = forward;
                    state.month = next;
                    state.cursor = Some(next);
                });
                let (first, last) = rules.years();
                (next.year() == first || next.year() == last, &focus.month)
            }
            DateRangePickerView::Years => {
                let now = rules.clamp_year_page(self.picker.state.read(cx).year_page);
                let next = rules.clamp_year_page(now + step * 12);
                self.update(cx, |state| {
                    state.forward = forward;
                    state.year_page = next;
                });
                let (first, last) = rules.year_pages();
                (next == first || next == last, &focus.year)
            }
        };
        self.update(cx, |state| state.focus_choices = false);
        if at_limit {
            focus.focus(window, cx);
        }
    }

    /// Shows the months of the year to choose from, or the days again.
    pub fn choose_month(&self, window: &mut Window, cx: &mut App) {
        self.choose(DateRangePickerView::Months, window, cx);
    }

    /// Shows years to choose from, or the days again.
    pub fn choose_year(&self, window: &mut Window, cx: &mut App) {
        self.choose(DateRangePickerView::Years, window, cx);
    }

    fn choose(&self, view: DateRangePickerView, window: &mut Window, cx: &mut App) {
        let rules = &self.picker.rules;
        if rules.disabled {
            return;
        }
        if self.picker.view == view {
            return self.close_choices(window, cx);
        }
        let (month, _) = self.place(cx);
        self.update(cx, |state| {
            state.preview = None;
            state.focus_choices = true;
            state.year_page = rules.year_page(month.year());
            state.view = view;
        });
    }

    pub(super) fn close_choices(&self, window: &mut Window, cx: &mut App) {
        let focus = &self.picker.focus;
        let trigger = match self.picker.view {
            DateRangePickerView::Years => &focus.year,
            _ => &focus.month,
        };
        trigger.focus(window, cx);
        self.update(cx, |state| state.view = DateRangePickerView::Days);
    }

    /// The pointer or the focus came to `date`.
    pub(super) fn preview(&self, date: Date, cx: &mut App) {
        let started = self.current(cx).is_some_and(|value| value.to.is_none());
        if started && self.picker.state.read(cx).preview != Some(date) {
            self.update(cx, |state| state.preview = Some(date));
        }
    }

    pub(super) fn end_preview(&self, cx: &mut App) {
        if self.picker.state.read(cx).preview.is_some() {
            self.update(cx, |state| state.preview = None);
        }
    }

    /// A press on `date`, before it is a click.
    pub(super) fn press(&self, date: Date, window: &mut Window, cx: &mut App) {
        self.update(cx, |state| state.cursor = Some(date));
        self.preview(date, cx);
        self.picker.focus.grid.focus(window, cx);
    }

    /// Whether `key` was one that moves among the dates.
    pub(super) fn key(&self, key: &str, shift: bool, cx: &mut App) -> bool {
        let (month, active) = self.place(cx);
        let base = active.unwrap_or(month);
        let step = match key {
            "pageup" | "pagedown" => {
                let months = if shift { 12 } else { 1 };
                let months = if key == "pageup" { -months } else { months };
                self.navigate(base, months, cx);
                return true;
            }
            "left" => Step::Days(-1),
            "right" => Step::Days(1),
            "up" => Step::Days(-7),
            "down" => Step::Days(7),
            "home" => Step::WeekStart,
            "end" => Step::WeekEnd,
            _ => return false,
        };
        if let Some(next) = self.picker.rules.step(base, step) {
            let started = self.current(cx).is_some_and(|value| value.to.is_none());
            self.update(cx, |state| {
                state.forward = next.first_of_month() >= month;
                state.month = next.first_of_month();
                state.cursor = Some(next);
                state.preview = started.then_some(next);
            });
        }
        true
    }
}

//! A calendar to pick a day or a range of days, in the page or in a popover.

mod grid;
mod labels;
mod model;
mod parts;
mod state;
mod trigger;

pub use grid::DateRangePickerGrid;
pub use labels::{DateRangePickerLabels, DateStyle};
pub use model::{DateRange, DateRangePickerView};
pub use parts::{
    DateRangePickerCalendar, DateRangePickerClear, DateRangePickerFooter, DateRangePickerHeader,
    DateRangePickerPreset, DateRangePickerPresets, DateRangePickerSelection,
    DateRangePickerSummary,
};
pub use state::DateRangePickerHandle;
pub use trigger::DateRangePickerTrigger;

use crate::{
    overlay::{Align, Side},
    popover::MorphPopover,
    prelude::*,
};
use jiff::civil::{Date, Weekday};
use model::Rules;
use state::{Focus, Format, OnChange, OnOpenChange, Picker, State};
use std::rc::Rc;
use trigger::Glide;

type Part = Box<dyn FnOnce(&DateRangePickerHandle, &mut Window, &mut App) -> AnyElement>;

/// A calendar to pick a range of days, or with [`single`](Self::single) one day.
///
/// The first click starts a range and the second one ends it, in either order. The buttons above
/// the dates go to the months around, or to any month and year.
///
/// It is a calendar in the page, or with [`dropdown`](Self::dropdown) a button that opens one. To
/// arrange either differently, give it a [`trigger`](Self::trigger) and
/// [`content`](Self::content) made of its parts.
///
/// It keeps its own state, starting from [`default_value`](Self::default_value). Pass
/// [`value`](Self::value) to keep the state yourself.
///
/// `Styled` applies to the calendar, or to the panel of the popover.
///
/// ```
/// # use beui::date_range_picker::{DateRange, DateRangePicker};
/// use jiff::civil::{Weekday, date};
///
/// DateRangePicker::dropdown("stay")
///     .default_value(DateRange::new(date(2027, 3, 1), date(2027, 3, 5)))
///     .min(date(2027, 1, 1))
///     .first_day_of_week(Weekday::Monday)
///     .date_disabled(|date| date.weekday() == Weekday::Sunday)
///     .on_change(|range, _, _| {
///         if let Some(to) = range.and_then(|range| range.to) {
///             println!("until {to}");
///         }
///     });
/// ```
#[derive(IntoElement)]
pub struct DateRangePicker {
    id: ElementId,
    rules: Rules,
    value: Option<Option<DateRange>>,
    default_value: Option<DateRange>,
    default_month: Option<Date>,
    presets: Vec<(SharedString, DateRange)>,
    label: Option<SharedString>,
    labels: DateRangePickerLabels,
    format: Format,
    auto_focus: Option<bool>,
    show_summary: Option<bool>,
    open: Option<bool>,
    default_open: bool,
    close_on_select: bool,
    side: Side,
    align: Align,
    on_change: Option<OnChange>,
    on_open_change: Option<OnOpenChange>,
    trigger: Option<Part>,
    content: Option<Part>,
    style: StyleRefinement,
}

impl DateRangePicker {
    /// A calendar in the page.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            rules: Rules::default(),
            value: None,
            default_value: None,
            default_month: None,
            presets: Vec::new(),
            label: None,
            labels: DateRangePickerLabels::default(),
            format: Rc::new(|date, style| style.format(date)),
            auto_focus: None,
            show_summary: None,
            open: None,
            default_open: false,
            close_on_select: false,
            side: Side::Bottom,
            align: Align::Start,
            on_change: None,
            on_open_change: None,
            trigger: None,
            content: None,
            style: StyleRefinement::default(),
        }
    }

    /// A button that shows the selection and opens the calendar.
    pub fn dropdown(id: impl Into<ElementId>) -> Self {
        Self::new(id).trigger(|picker, _, _| DateRangePickerTrigger::new(picker))
    }

    /// Picks a single day. The ranges it takes stand for their first day, and those it reports
    /// have that day as both ends.
    pub fn single(mut self, single: bool) -> Self {
        self.rules.single = single;
        self
    }

    /// The selection, for controlled use: it then only changes when you pass another one.
    pub fn value(mut self, value: Option<DateRange>) -> Self {
        self.value = Some(value);
        self
    }

    /// The selection it starts with when it keeps its own state. None by default.
    pub fn default_value(mut self, value: DateRange) -> Self {
        self.default_value = Some(value);
        self
    }

    /// Called with the new selection, or `None` when it is cleared, controlled or not. A range
    /// that has only been started has no last day.
    pub fn on_change(
        mut self,
        handler: impl Fn(Option<DateRange>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Any date in the month that is shown first. By default the selection's, or today's.
    pub fn default_month(mut self, date: Date) -> Self {
        self.default_month = Some(date);
        self
    }

    /// The first date that can be picked.
    pub fn min(mut self, date: Date) -> Self {
        self.rules.min = Some(date);
        self
    }

    /// The last date that can be picked.
    pub fn max(mut self, date: Date) -> Self {
        self.rules.max = Some(date);
        self
    }

    /// Whether a date can neither be picked nor be inside a range. Asked often, so it should be
    /// quick.
    pub fn date_disabled(mut self, disabled: impl Fn(Date) -> bool + 'static) -> Self {
        self.rules.is_disabled = Some(Rc::new(disabled));
        self
    }

    /// The day in the first column. [`Weekday::Sunday`] by default.
    pub fn first_day_of_week(mut self, day: Weekday) -> Self {
        self.rules.first_day = day.to_sunday_zero_offset();
        self
    }

    /// Adds a button below the dates that selects this range.
    pub fn preset(mut self, label: impl Into<SharedString>, range: DateRange) -> Self {
        self.presets.push((label.into(), range));
        self
    }

    /// Adds a button below the dates for each label and range, as [`preset`](Self::preset) does.
    /// The labels must differ.
    pub fn presets(
        self,
        presets: impl IntoIterator<Item = (impl Into<SharedString>, DateRange)>,
    ) -> Self {
        let add = |this: Self, (label, range)| this.preset(label, range);
        presets.into_iter().fold(self, add)
    }

    /// Names the calendar and its trigger for assistive technology.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Replaces every text that isn't a date, for translation. For the dates themselves use
    /// [`format`](Self::format).
    pub fn labels(mut self, labels: DateRangePickerLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Writes the dates in another language. They are in American English by default.
    pub fn format(mut self, format: impl Fn(Date, DateStyle) -> SharedString + 'static) -> Self {
        self.format = Rc::new(format);
        self
    }

    /// Stops everything in it from being used.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.rules.disabled = disabled;
        self
    }

    /// Whether a date takes the focus as the calendar appears. By default it does in a popover.
    pub fn auto_focus(mut self, auto_focus: bool) -> Self {
        self.auto_focus = Some(auto_focus);
        self
    }

    /// Whether the first and the last date are shown above the calendar. By default they are
    /// unless it is in a popover, whose trigger shows them.
    pub fn show_summary(mut self, show: bool) -> Self {
        self.show_summary = Some(show);
        self
    }

    /// Whether the popover is open, for controlled use.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether the popover starts open when it isn't controlled.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Called when the popover opens or closes, or asks to when controlled.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Closes the popover once a day, a whole range or a preset has been picked.
    pub fn close_on_select(mut self, close_on_select: bool) -> Self {
        self.close_on_select = close_on_select;
        self
    }

    /// The side of the trigger the popover prefers: [`Side::Bottom`], which is the default, or
    /// [`Side::Top`].
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// The edge of the trigger the popover lines up with, [`Align::Start`] by default.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Puts the calendar in a popover that this opens: a [`DateRangePickerTrigger`], or an element
    /// of your own that tracks the focus handle of [`DateRangePickerHandle::popover`].
    pub fn trigger<E: IntoElement>(
        mut self,
        trigger: impl FnOnce(&DateRangePickerHandle, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.trigger = Some(Box::new(move |picker, window, cx| {
            trigger(picker, window, cx).into_any_element()
        }));
        self
    }

    /// Takes the place of the calendar, in the popover or in the page. Usually a
    /// [`DateRangePickerCalendar`] with children.
    ///
    /// ```
    /// # use beui::{date_range_picker::*, prelude::*};
    /// DateRangePicker::new("period").content(|picker, _, _| {
    ///     DateRangePickerCalendar::new(picker)
    ///         .child(DateRangePickerHeader::new(picker))
    ///         .child(DateRangePickerGrid::new(picker))
    /// });
    /// ```
    pub fn content<E: IntoElement>(
        mut self,
        content: impl FnOnce(&DateRangePickerHandle, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Some(Box::new(move |picker, window, cx| {
            content(picker, window, cx).into_any_element()
        }));
        self
    }

    /// Brings what it remembers up to date and gives what the parts need. Call it inside the id.
    fn picker(&mut self, window: &mut Window, cx: &mut App) -> DateRangePickerHandle {
        let rules = std::mem::take(&mut self.rules);
        let today = state::today(window, cx);
        let (default_value, default_open) = (self.default_value, self.default_open);
        let first = |value: Option<DateRange>| {
            self.default_month
                .or(value.map(|value| value.from))
                .unwrap_or(rules.clamp(today))
        };
        let glide = Glide::new(window, cx);
        let auto_focus = self.auto_focus.unwrap_or(false) && self.trigger.is_none();
        let state = window.use_keyed_state("state", cx, |window, cx| {
            let start = first(self.value.unwrap_or(default_value));
            let focus = Focus::new(cx);
            if auto_focus {
                let grid = focus.grid.clone();
                // It has to be on screen to take the focus.
                window.defer(cx, move |window, cx| grid.focus(window, cx));
            }
            State {
                value: default_value,
                open: default_open,
                was_open: default_open,
                was_single: rules.single,
                was_view: DateRangePickerView::default(),
                month: start.first_of_month(),
                cursor: Some(match self.value.unwrap_or(default_value) {
                    Some(value) => value.from,
                    None => start,
                }),
                preview: None,
                forward: true,
                view: DateRangePickerView::default(),
                year_page: 0,
                focus_choices: false,
                announcement: SharedString::default(),
                focus,
            }
        });
        let value = self.value.unwrap_or(state.read(cx).value);
        let value = value.map(|value| rules.normal(value));
        let open = self.open.unwrap_or(state.read(cx).open);
        let relayout = state.update(cx, |state, _| {
            if state.was_single != rules.single {
                state.was_single = rules.single;
                state.announcement = SharedString::default();
                state.preview = None;
            }
            let turned = std::mem::replace(&mut state.was_open, open) != open;
            if turned && open {
                // It starts afresh and keeps only the selection.
                let start = first(value);
                state.month = start.first_of_month();
                state.cursor = Some(value.map_or(start, |value| value.from));
                state.preview = None;
                state.view = DateRangePickerView::Days;
                state.focus_choices = false;
                state.announcement = SharedString::default();
            }
            state.month = rules.clamp_month(state.month);
            state.cursor = rules.active(state.month, state.cursor);
            turned || std::mem::replace(&mut state.was_view, state.view) != state.view
        });
        if relayout {
            glide.release(cx);
        }
        let now = state.read(cx);
        let preview = value
            .filter(|value| value.to.is_none())
            .zip(now.preview)
            .map(|(value, preview)| DateRange::new(value.from, preview))
            .filter(|range| rules.range_available(*range));
        let label = self.label.take().unwrap_or_else(|| {
            let labels = &self.labels;
            let label = if rules.single {
                &labels.single_label
            } else {
                &labels.label
            };
            label.clone()
        });
        DateRangePickerHandle::new(Picker {
            value,
            controlled: [self.value.is_some(), self.open.is_some()],
            open,
            close_on_select: self.close_on_select,
            on_change: self.on_change.take(),
            on_open_change: self.on_open_change.take(),
            presets: std::mem::take(&mut self.presets),
            label,
            labels: Rc::new(self.labels.clone()),
            format: self.format.clone(),
            show_summary: self.show_summary.unwrap_or(self.trigger.is_none()),
            today,
            month: now.month,
            active: now.cursor,
            shown: preview.or(value),
            view: now.view,
            year_page: rules.clamp_year_page(now.year_page),
            forward: now.forward,
            focus: now.focus.clone(),
            glide,
            rules,
            state,
        })
    }
}

impl Styled for DateRangePicker {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for DateRangePicker {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let picker = self.picker(window, cx);
            let single = picker.picker.rules.single;
            let announced = single.then(|| picker.picker.state.read(cx).announcement.clone());
            let root = div()
                .id(id)
                .relative()
                .children(announced.map(|says| parts::spoken("announcement", says)));
            let Some(trigger) = self.trigger else {
                let Some(content) = self.content else {
                    let mut calendar = DateRangePickerCalendar::new(&picker);
                    *calendar.style() = self.style;
                    return root.child(calendar).into_any_element();
                };
                let mut root = root.child(content(&picker, window, cx));
                root.style().refine(&self.style);
                return root.into_any_element();
            };
            let content = self.content.unwrap_or_else(|| {
                Box::new(|picker, _, _| {
                    DateRangePickerCalendar::new(picker)
                        .w_full()
                        .rounded_none()
                        .border_0()
                        .into_any_element()
                })
            });
            let (for_trigger, for_content) = (picker.clone(), picker.clone());
            let (grid, glide) = (
                picker.picker.focus.grid.clone(),
                picker.picker.glide.clone(),
            );
            let auto_focus = self.auto_focus.unwrap_or(true);
            let mut popover = MorphPopover::new("popover")
                .side(self.side)
                .align(self.align)
                .shadow(false)
                .aria_label(picker.label())
                .disabled(picker.is_disabled())
                .w(px(320.).min(window.viewport_size().width - px(24.)))
                .open(picker.is_open())
                .on_open_auto_focus(move |window, cx| {
                    if auto_focus {
                        grid.focus(window, cx);
                    }
                })
                .map_anchor(move |anchor, cx| glide.anchor(anchor, cx))
                .trigger(move |popover, window, cx| {
                    trigger(&for_trigger.with_popover(popover), window, cx)
                })
                .content(move |popover, window, cx| {
                    content(&for_content.with_popover(popover), window, cx)
                })
                .on_open_change(move |open, window, cx| picker.set_open(open, window, cx));
            popover.style().refine(&self.style);
            root.max_w_full().child(popover).into_any_element()
        })
    }
}

#[cfg(test)]
mod tests;

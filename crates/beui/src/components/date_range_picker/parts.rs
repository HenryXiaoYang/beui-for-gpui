//! The calendar's surface and everything on it but the dates.

use super::{
    grid::DateRangePickerGrid,
    labels::{DateStyle, fill},
    model::{DateRange, DateRangePickerView as View},
    state::DateRangePickerHandle,
};
use crate::{
    interaction::focus_visible, overlay::Side, prelude::*, text::tracking, tooltip::Tooltip,
};
use gpui::{CursorStyle, Div, FocusHandle, Role, Stateful, Toggled};

/// Background and text, at rest and under the pointer.
type Colors = [(Hsla, Hsla); 2];

/// A round button of the calendar, still without content, size and `on_click`.
pub(super) fn control(
    id: impl Into<ElementId>,
    [rest, over]: Colors,
    disabled: bool,
    focus: Option<&FocusHandle>,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let id = id.into();
    let ring_color = cx.theme().ring;
    window.with_id(id.clone(), |window| {
        let own = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
        let focus = focus.unwrap_or(own.read(cx)).clone();
        let pointer = pointer("pointer", window, cx);
        // As in beUI, a disabled one still answers the pointer.
        let (background, color) = if pointer.hovered { over } else { rest };
        let background = animated("background", background, Transition::CSS, window, cx);
        let color = animated("color", color, Transition::CSS, window, cx);
        let ringed = focus_visible("ring", &focus, window, cx) && !disabled;
        let button = div()
            .id(id)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(background)
            .text_color(color)
            .role(Role::Button)
            .when(disabled, |this| this.aria(|node| node.set_disabled()))
            .when(ringed, |this| {
                this.child(box_shadow(px(9999.), [ring(2., ring_color)]))
            })
            .track_focus(&focus.tab_index(0).tab_stop(!disabled))
            .when(!disabled, |this| this.cursor(CursorStyle::PointingHand));
        pointer.track(button)
    })
}

/// Read out when it changes, and not shown.
pub(super) fn spoken(id: &'static str, says: SharedString) -> impl IntoElement {
    div()
        .absolute()
        .size(px(1.))
        .overflow_hidden()
        .opacity(0.)
        .child(text(says).id(id).live())
}

macro_rules! part {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(IntoElement)]
        pub struct $name {
            picker: DateRangePickerHandle,
            style: StyleRefinement,
        }

        impl $name {
            /// `picker` is what the closure of
            /// [`DateRangePicker::content`](super::DateRangePicker::content) is given, whose
            /// selection and limits this part follows.
            pub fn new(picker: &DateRangePickerHandle) -> Self {
                Self {
                    picker: picker.clone(),
                    style: StyleRefinement::default(),
                }
            }
        }

        part!(styled: $name);
    };
    (styled: $name:ident) => {
        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.style
            }
        }
    };
    (parent: $name:ident) => {
        impl ParentElement for $name {
            fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
                self.children.extend(elements);
            }
        }
    };
}
pub(super) use part;

/// The surface around the other parts. Without children it has all of them.
#[derive(IntoElement)]
pub struct DateRangePickerCalendar {
    picker: DateRangePickerHandle,
    show_summary: Option<bool>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl DateRangePickerCalendar {
    /// `picker` is what the closure of
    /// [`DateRangePicker::content`](super::DateRangePicker::content) is given. The surface is 320px
    /// wide, or as wide as its parent if that is less.
    pub fn new(picker: &DateRangePickerHandle) -> Self {
        Self {
            picker: picker.clone(),
            show_summary: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Whether it starts with a [`DateRangePickerSummary`] when it has no children: as the picker
    /// says, unless set here.
    pub fn show_summary(mut self, show: bool) -> Self {
        self.show_summary = Some(show);
        self
    }
}

part!(parent: DateRangePickerCalendar);
part!(styled: DateRangePickerCalendar);

impl RenderOnce for DateRangePickerCalendar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let picker = &self.picker;
        let inner = &picker.picker;
        let month = picker.format(picker.month(), DateStyle::MonthYear);
        // The picker itself says what became of a single date, since its popover may close.
        let announced = (!inner.rules.single).then(|| inner.state.read(cx).announcement.clone());
        let mut calendar = div()
            .id("calendar")
            .relative()
            .w_80()
            .max_w_full()
            .rounded_2xl()
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .text_color(theme.foreground)
            .p_3p5()
            .role(Role::Group)
            .aria_label(picker.label())
            .child(spoken("month", month))
            .children(announced.map(|says| spoken("announcement", says)));
        calendar = if self.children.is_empty() {
            let summary = self.show_summary.unwrap_or(inner.show_summary);
            calendar
                .children(summary.then(|| DateRangePickerSummary::new(picker)))
                .child(DateRangePickerHeader::new(picker))
                .child(DateRangePickerGrid::new(picker))
                .child(DateRangePickerFooter::new(picker))
        } else {
            calendar.children(self.children)
        };
        calendar.style().refine(&self.style);
        calendar
    }
}

part! {
    /// The first and the last date in a box.
    DateRangePickerSummary
}

impl RenderOnce for DateRangePickerSummary {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let labels = &self.picker.picker.labels;
        let value = self.picker.value();
        let single = self.picker.picker.rules.single;
        let side = |id: &'static str,
                    name: &SharedString,
                    date: Option<jiff::civil::Date>,
                    muted: bool| {
            let written = match date {
                Some(date) => self.picker.format(date, DateStyle::Short),
                None => labels.select_date.clone(),
            };
            div()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .mb_1()
                        .type_ratio(11.)
                        .medium()
                        .text_color(theme.muted_foreground)
                        .child(text(name.to_uppercase()).tracking(tracking::WIDER).id(id)),
                )
                .child(
                    div()
                        .type_sm()
                        .medium()
                        .when(muted, |this| this.text_color(theme.muted_foreground))
                        .child(text(written).tabular().id((id, 1usize))),
                )
        };
        let from = value.map(|value| value.from);
        let to = value.and_then(|value| value.to);
        let first = if single {
            &labels.single_summary_label
        } else {
            &labels.start_date
        };
        let mut summary = div()
            .mb_2p5()
            .flex()
            .items_center()
            .gap_2()
            .rounded_2xl()
            .border_1()
            .border_color(theme.border)
            .bg(alpha(theme.muted, 0.3))
            .px_3p5()
            .py_2()
            .child(side("from", first, from, false))
            .when(!single, |this| {
                this.child(
                    div()
                        .flex_none()
                        .text_color(alpha(theme.muted_foreground, 0.6))
                        .child(lucide::ARROW_RIGHT.px(14.)),
                )
                .child(side("to", &labels.end_date, to, to.is_none()))
            });
        summary.style().refine(&self.style);
        summary
    }
}

part! {
    /// The month and the year, which open lists to choose from, and the buttons beside them.
    DateRangePickerHeader
}

impl DateRangePickerHeader {
    /// Opens the months or the years.
    fn chooser(&self, view: View, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let picker = &self.picker;
        let inner = &picker.picker;
        let open = inner.view == view;
        let clear = gpui::transparent_black();
        let (id, name, color, focus) = match view {
            View::Years => {
                let colors = (theme.muted_foreground, theme.foreground);
                ("year", &inner.labels.choose_year, colors, &inner.focus.year)
            }
            _ => {
                let colors = (theme.foreground, theme.foreground);
                let (name, focus) = (&inner.labels.choose_month, &inner.focus.month);
                ("month", name, colors, focus)
            }
        };
        let colors = [(clear, color.0), (theme.muted, color.1)];
        let disabled = picker.is_disabled();
        let content = match view {
            View::Years if open => {
                let years = inner.rules.page_years(inner.year_page);
                text(format!("{}–{}", years.start(), years.end())).tabular()
            }
            View::Years => text(picker.month().year().to_string()).tabular(),
            _ => text(picker.format(picker.month(), DateStyle::Month)),
        };
        let chevron = lucide::CHEVRON_DOWN.px(12.);
        let chevron = if open { chevron.rotate(180.) } else { chevron };
        let button = control(id, colors, disabled, Some(focus), window, cx)
            .aria_label(name.clone())
            .aria_expanded(open)
            .gap_1p5()
            .px_3()
            .py_1p5()
            .type_sm()
            .medium()
            .child(content.nowrap())
            .child(
                div()
                    .flex_none()
                    .when(view == View::Months, |this| {
                        this.text_color(theme.muted_foreground)
                    })
                    .child(chevron),
            )
            .when(!disabled, |this| {
                let picker = picker.clone();
                this.on_click(move |_, window, cx| match view {
                    View::Years => picker.choose_year(window, cx),
                    _ => picker.choose_month(window, cx),
                })
            });
        effect(button).opacity(if disabled { 0.4 } else { 1. })
    }

    fn pager(&self, forward: bool, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = *cx.theme();
        let picker = self.picker.clone();
        let (view, labels) = (picker.view(), &picker.picker.labels);
        let disabled = !if forward {
            picker.has_next()
        } else {
            picker.has_previous()
        };
        if forward && view == View::Years && disabled {
            return gpui::Empty.into_any_element();
        }
        let label = match (view, forward) {
            (View::Days, false) => &labels.previous_month,
            (View::Days, true) => &labels.next_month,
            (View::Months, false) => &labels.previous_year,
            (View::Months, true) => &labels.next_year,
            (View::Years, false) => &labels.previous_years,
            (View::Years, true) => &labels.next_years,
        }
        .clone();
        let (id, tip, icon) = if forward {
            ("next", "next-tip", lucide::CHEVRON_RIGHT)
        } else {
            ("previous", "previous-tip", lucide::CHEVRON_LEFT)
        };
        let rest = (gpui::transparent_black(), theme.muted_foreground);
        let over = if disabled {
            rest
        } else {
            (theme.muted, theme.foreground)
        };
        let button = control(id, [rest, over], disabled, None, window, cx)
            .aria_label(label.clone())
            .size_8()
            .child(icon.px(16.))
            .when(!disabled, |this| {
                this.on_click(move |_, window, cx| {
                    if forward {
                        picker.next(window, cx);
                    } else {
                        picker.previous(window, cx);
                    }
                })
            });
        Tooltip::new(tip)
            .side(Side::Top)
            .label(label)
            .child(effect(button).opacity(if disabled { 0.3 } else { 1. }))
            .into_any_element()
    }
}

impl RenderOnce for DateRangePickerHeader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        window.with_id("date-range-header", |window| {
            let months = self.picker.view() != View::Years;
            let month = months.then(|| self.chooser(View::Months, window, cx));
            let mut header = div()
                .id("date-range-header")
                .mb_2()
                .flex()
                .items_center()
                .justify_between()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .min_w_0()
                        .items_center()
                        .gap_0p5()
                        .children(month)
                        .child(self.chooser(View::Years, window, cx)),
                )
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .gap_0p5()
                        .child(self.pager(false, window, cx))
                        .child(self.pager(true, window, cx)),
                );
            header.style().refine(&self.style);
            header
        })
    }
}

part! {
    /// How many days are selected, or which date to choose next. Nothing for a single date.
    DateRangePickerSelection
}

impl RenderOnce for DateRangePickerSelection {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let picker = &self.picker.picker;
        let labels = &picker.labels;
        let says = match (picker.value, picker.value.and_then(|value| value.days())) {
            (_, Some(1)) => fill(&labels.day_selected, &[("count", "1")]),
            (_, Some(days)) => fill(&labels.days_selected, &[("count", &days.to_string())]),
            (Some(_), None) => labels.choose_end_date.clone(),
            (None, None) => labels.choose_start_date.clone(),
        };
        let mut selection = div()
            .type_xs()
            .text_color(cx.theme().muted_foreground)
            .when(!picker.rules.single, |this| {
                this.child(text(says).id("date-range-selection"))
            });
        selection.style().refine(&self.style);
        selection
    }
}

/// Selects nothing when pressed. It says "Clear" unless it has children.
#[derive(IntoElement)]
pub struct DateRangePickerClear {
    picker: DateRangePickerHandle,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl DateRangePickerClear {
    /// `picker` is what the closure of
    /// [`DateRangePicker::content`](super::DateRangePicker::content) is given. The button is dimmed
    /// while nothing is selected.
    pub fn new(picker: &DateRangePickerHandle) -> Self {
        Self {
            picker: picker.clone(),
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }
}

part!(parent: DateRangePickerClear);
part!(styled: DateRangePickerClear);

impl RenderOnce for DateRangePickerClear {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let picker = self.picker;
        let labels = picker.picker.labels.clone();
        let disabled = picker.is_disabled() || picker.value().is_none();
        let colors = [
            (gpui::transparent_black(), theme.muted_foreground),
            (theme.muted, theme.foreground),
        ];
        let name = if picker.picker.rules.single {
            &labels.single_clear_label
        } else {
            &labels.clear_label
        };
        let mut button = control("date-range-clear", colors, disabled, None, window, cx)
            .aria_label(name.clone())
            .px_2p5()
            .py_1()
            .type_xs();
        button = if self.children.is_empty() {
            button.child(text(labels.clear.clone()).nowrap())
        } else {
            button.children(self.children)
        };
        button.style().refine(&self.style);
        if !disabled {
            button = button.on_click(move |_, window, cx| picker.clear(window, cx));
        }
        effect(button).opacity(if disabled { 0.3 } else { 1. })
    }
}

/// What is under the dates. Without children it has the selection, the clear button and the
/// presets.
#[derive(IntoElement)]
pub struct DateRangePickerFooter {
    picker: DateRangePickerHandle,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl DateRangePickerFooter {
    /// `picker` is what the closure of
    /// [`DateRangePicker::content`](super::DateRangePicker::content) is given. Children take the
    /// place of everything it has by default.
    pub fn new(picker: &DateRangePickerHandle) -> Self {
        Self {
            picker: picker.clone(),
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }
}

part!(parent: DateRangePickerFooter);
part!(styled: DateRangePickerFooter);

impl RenderOnce for DateRangePickerFooter {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut footer = div()
            .mt_2p5()
            .border_t_1()
            .border_color(cx.theme().border)
            .pt_2p5();
        footer = if self.children.is_empty() {
            footer
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(DateRangePickerSelection::new(&self.picker))
                        .child(DateRangePickerClear::new(&self.picker)),
                )
                .child(DateRangePickerPresets::new(&self.picker))
        } else {
            footer.children(self.children)
        };
        footer.style().refine(&self.style);
        footer
    }
}

part! {
    /// A [`DateRangePickerPreset`] for each of the picker's presets.
    DateRangePickerPresets
}

impl RenderOnce for DateRangePickerPresets {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let presets = &self.picker.picker.presets;
        let mut row = div();
        if !presets.is_empty() {
            row = row
                .mt_2p5()
                .flex()
                .flex_wrap()
                .justify_center()
                .gap_1p5()
                .children(presets.iter().map(|(label, range)| {
                    DateRangePickerPreset::new(&self.picker, label.clone(), *range)
                }));
            row.style().refine(&self.style);
        }
        row
    }
}

/// Selects a range when pressed.
#[derive(IntoElement)]
pub struct DateRangePickerPreset {
    picker: DateRangePickerHandle,
    label: SharedString,
    range: DateRange,
    disabled: bool,
    style: StyleRefinement,
}

impl DateRangePickerPreset {
    /// `label` has to be unique among the presets.
    pub fn new(
        picker: &DateRangePickerHandle,
        label: impl Into<SharedString>,
        range: DateRange,
    ) -> Self {
        Self {
            picker: picker.clone(),
            label: label.into(),
            range,
            disabled: false,
            style: StyleRefinement::default(),
        }
    }

    /// Dims it, which it also is while its range can't be picked.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

part!(styled: DateRangePickerPreset);

impl RenderOnce for DateRangePickerPreset {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let Self {
            picker,
            label,
            range,
            ..
        } = self;
        let rules = &picker.picker.rules;
        let range = rules.normal(range);
        let selected = picker.value() == Some(range);
        let disabled = self.disabled || !rules.range_available(range);
        let colors = if selected {
            [(theme.primary, theme.primary_foreground); 2]
        } else {
            [
                (alpha(theme.muted, 0.6), theme.muted_foreground),
                (theme.muted, theme.foreground),
            ]
        };
        let id = SharedString::from(format!("date-range-preset-{label}"));
        let mut button = control(id, colors, disabled, None, window, cx)
            .aria_label(label.clone())
            .aria_toggled(Toggled::from(selected))
            .px_3()
            .py_1p5()
            .type_xs()
            .medium()
            .child(text(label.clone()).nowrap());
        button.style().refine(&self.style);
        if !disabled {
            button = button.on_click(move |_, window, cx| {
                picker.select_preset(label.clone(), range, window, cx);
            });
        }
        effect(button).opacity(if disabled { 0.4 } else { 1. })
    }
}

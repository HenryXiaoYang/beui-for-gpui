//! The dates of a month, and the months and years that take their place.

use super::{
    labels::{DateStyle, fill},
    model::DateRangePickerView as View,
    parts::part,
    state::DateRangePickerHandle,
};
use crate::{
    Transform,
    interaction::focus_visible,
    modal::inert,
    motion::{Present, presence_list},
    overlay::overlay,
    prelude::*,
    scope::scoped,
    vector::{Placement, SvgPath, drawing},
};
use gpui::{
    CursorStyle, FocusHandle, HoverListenerMode, KeyDownEvent, MouseButton, Role, Toggled,
    accesskit::AriaCurrent,
};
use jiff::civil::{Date, date};
use std::rc::Rc;

part! {
    /// The dates of a month in weeks, which slide when the month changes.
    ///
    /// Tab reaches one date. The arrow keys move from there by days and weeks, Home and End within
    /// the week, Page Up and Page Down by months and with Shift by years.
    DateRangePickerGrid
}

/// What is shown. A different one slides in and the old one out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Days(Date),
    Months(i16),
    Years(i16),
}

impl Page {
    fn id(self) -> SharedString {
        format!("{self:?}").into()
    }
}

/// A page with the picker as it was when it last was the current one.
struct Sheet {
    page: Page,
    picker: DateRangePickerHandle,
    /// How far it moves as it leaves, once it does.
    leaves: Option<f32>,
}

impl RenderOnce for DateRangePickerGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let inner = self.picker.picker.clone();
        window.with_id("date-range-grid", |window| {
            let page = match inner.view {
                View::Days => Page::Days(inner.month),
                View::Months => Page::Months(inner.month.year()),
                View::Years => Page::Years(inner.year_page),
            };
            let reduce = motion::reduced_motion(cx);
            let direction = match (reduce, inner.forward) {
                (true, _) => 0.,
                (false, true) => 1.,
                (false, false) => -1.,
            };
            let enter = Transition::tween(if reduce { 0.1 } else { 0.18 }, Ease::OUT);
            let exit = Transition::tween(0.12, Ease::OUT);
            let present = presence_list("pages", &[page], enter, exit, window, cx);
            let sheets = window.use_keyed_state("sheets", cx, |_, _| Vec::<Sheet>::new());
            let shown: Vec<_> = sheets.update(cx, |sheets, _| {
                sheets.retain(|sheet| {
                    sheet.page != page && present.iter().any(|item| item.key == sheet.page)
                });
                for sheet in sheets.iter_mut() {
                    sheet.leaves.get_or_insert(direction * -8.);
                }
                sheets.push(Sheet {
                    page,
                    picker: self.picker.clone(),
                    leaves: None,
                });
                present
                    .into_iter()
                    .filter_map(|item| {
                        let sheet = sheets.iter().find(|sheet| sheet.page == item.key)?;
                        Some((item, sheet.picker.clone(), sheet.leaves.unwrap_or(0.)))
                    })
                    .collect()
            });
            let pages: Vec<_> = shown
                .into_iter()
                .map(
                    |(
                        Present {
                            key,
                            presence,
                            initial,
                        },
                        picker,
                        to,
                    )| {
                        scoped(key.id(), window, |window| {
                            let from = if initial { 0. } else { direction * 12. };
                            let transition = if presence.open { enter } else { exit };
                            let x = animated_from("x", from, to, transition, window, cx);
                            let opacity = if presence.open && initial {
                                1.
                            } else {
                                presence.progress
                            };
                            let content = match key {
                                Page::Days(month) => {
                                    days(&picker, month, presence.open, window, cx)
                                }
                                Page::Months(_) | Page::Years(_) => {
                                    choices(&picker, presence.open, window, cx)
                                }
                            };
                            let content = inert(content, !presence.open);
                            let content = effect(div().w_full().child(content))
                                .transform(Transform::new().translate(x, 0.))
                                .opacity(opacity);
                            // A page on its way out leaves its place to the next one.
                            div()
                                .w_full()
                                .when(!presence.open, |this| this.absolute().top_0().left_0())
                                .child(content)
                        })
                    },
                )
                .collect();
            let picker = self.picker;
            let mut grid = div()
                .id("date-range-grid")
                .relative()
                .overflow_hidden()
                .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
                .on_hover(move |over, _, cx| {
                    if !over {
                        picker.end_preview(cx);
                    }
                })
                .children(pages);
            grid.style().refine(&self.style);
            grid
        })
    }
}

/// Between the rows, and above and below them.
const SPACING: f32 = 4.;

fn days(
    picker: &DateRangePickerHandle,
    month: Date,
    current: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = *cx.theme();
    let inner = &picker.picker;
    let focus = inner.focus.grid.clone().tab_index(0).tab_stop(true);
    if current {
        // Tab and focus from code end a range that was started, as the pointer does.
        let focused = focus.is_focused(window);
        let had = window.use_keyed_state("had-focus", cx, |_, _| false);
        let came = had.update(cx, |had, _| focused && !std::mem::replace(had, focused));
        if let Some(active) = inner.active.filter(|_| came) {
            let picker = picker.clone();
            window.defer(cx, move |_, cx| picker.preview(active, cx));
        }
    }
    let ringed = focus_visible("ring", &focus, window, cx) && current;
    let weekdays = inner.rules.weekdays().map(|weekday| {
        // 4 January 2026 was a Sunday.
        let day = date(2026, 1, 4 + weekday.to_sunday_zero_offset());
        div()
            .id(picker.format(day, DateStyle::Weekday))
            .role(Role::ColumnHeader)
            .aria_label(picker.format(day, DateStyle::Weekday))
            .flex_1()
            .min_w_0()
            .h_6()
            // Browsers round the half pixel above the text up.
            .pt(px(0.5))
            .pb_1p5()
            .flex()
            .items_center()
            .justify_center()
            .type_ratio(11.)
            .medium()
            .text_color(theme.muted_foreground)
            .child(text(picker.format(day, DateStyle::ShortWeekday)).nowrap())
    });
    let weeks = inner.rules.weeks(month);
    let rows = weeks.into_iter().enumerate().map(|(row, week)| {
        let cells: Vec<_> = (0..7)
            .map(|column| match week[column] {
                Some(date) => {
                    let focus = (current && inner.active == Some(date)).then_some(&focus);
                    let cell = Cell {
                        picker,
                        date,
                        column,
                        alone: column == 0 || week[column - 1].is_none(),
                        last: column == 6 || week[column + 1].is_none(),
                        focus,
                        ringed: ringed && focus.is_some(),
                    };
                    cell.render(window, cx)
                }
                None => div().flex_1().min_w_0().h_8().into_any_element(),
            })
            .collect();
        div()
            .id(("week", row))
            .role(Role::Row)
            .flex()
            .children(cells)
    });
    let rows: Vec<_> = rows.collect();
    div()
        .id("dates")
        .role(Role::Grid)
        .aria_label(picker.format(month, DateStyle::MonthYear))
        .aria_description(inner.labels.help.clone())
        .when(current && inner.active.is_none(), |this| {
            this.track_focus(&focus)
        })
        .flex()
        .flex_col()
        .gap(px(SPACING))
        .py(px(SPACING))
        .child(div().flex().children(weekdays))
        .children(rows)
        .into_any_element()
}

/// A date in the grid.
struct Cell<'a> {
    picker: &'a DateRangePickerHandle,
    date: Date,
    column: usize,
    /// Nothing is before it in its week, or after it.
    alone: bool,
    last: bool,
    /// It is the one Tab reaches.
    focus: Option<&'a FocusHandle>,
    ringed: bool,
}

impl Cell<'_> {
    /// The bar behind it that shows the range.
    fn bar(&self, cx: &App) -> Option<AnyElement> {
        let inner = &self.picker.picker;
        let date = self.date;
        let shown = inner.shown.filter(|shown| shown.contains(date))?;
        let to = shown.to.unwrap_or(shown.from);
        let endpoint = self.endpoint();
        // It ends under the circle of the first and the last date.
        let from_middle = endpoint && (date == shown.from || self.alone);
        let to_middle = endpoint && (date == to || self.last);
        if from_middle && to_middle {
            return None;
        }
        let round_left = self.column == 0 || date == shown.from;
        let round_right = self.column == 6 || date == to;
        let color = alpha(cx.theme().primary, 0.1);
        let bar = drawing(move |bounds, window, _| {
            let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
            bar_path(w, h, round_left, round_right).fill(
                Placement::at(bounds.origin, 1.),
                color,
                window,
            );
        });
        let middle = gpui::relative(0.5);
        let bar = bar
            .absolute()
            .top_0()
            .bottom_0()
            .left_0()
            .right_0()
            .when(from_middle, |this| this.left(middle))
            .when(to_middle, |this| this.right(middle));
        Some(bar.into_any_element())
    }

    fn endpoint(&self) -> bool {
        self.picker
            .value()
            .is_some_and(|value| value.from == self.date || value.to == Some(self.date))
    }

    fn render(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = *cx.theme();
        let (picker, date) = (self.picker, self.date);
        let inner = &picker.picker;
        let disabled = !picker.is_available(date);
        let endpoint = self.endpoint();
        let in_range = inner.shown.is_some_and(|shown| shown.contains(date));
        let selected = picker.value().is_some_and(|value| value.contains(date));
        let today = date == inner.today;
        let id = ElementId::from(("day", date.day() as usize));
        window.with_id(id.clone(), |window| {
            let pointer = pointer("pointer", window, cx);
            let pressed = pointer.pressed && !disabled && !motion::reduced_motion(cx);
            let scale = if pressed { 0.9 } else { 1. };
            let scale = animated("scale", scale, motion::SPRING_PRESS, window, cx);
            let color = if endpoint {
                theme.primary_foreground
            } else {
                theme.foreground
            };
            // Fading a lone number needs no layer of its own.
            let faded = disabled && !endpoint;
            let color = if faded { alpha(color, 0.3) } else { color };
            let button = div()
                .id("button")
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .h_8()
                .w_full()
                .max_w_8()
                .rounded_full()
                .type_xs()
                .text_color(color)
                .role(Role::Button)
                .aria_label(picker.format(date, DateStyle::Full))
                .aria(move |node| {
                    if disabled {
                        node.set_disabled();
                    }
                    if today {
                        node.set_aria_current(AriaCurrent::Date);
                    }
                })
                .when(self.ringed, |this| {
                    let rings = [ring(2., theme.background), ring(4., theme.muted_foreground)];
                    this.child(box_shadow(px(16.), rings))
                })
                .when(endpoint, |this| this.bg(theme.primary).medium())
                .when(
                    !endpoint && !in_range && !disabled && pointer.hovered,
                    |this| this.bg(theme.muted),
                )
                .when(today && !endpoint, |this| {
                    this.medium().child(
                        div()
                            .absolute()
                            .bottom_1()
                            .size(px(3.))
                            .rounded_full()
                            .bg(color),
                    )
                })
                .child(text(date.day().to_string()).tabular())
                .when_some(self.focus, |this, focus| this.track_focus(focus));
            let button = pointer.track(button).when(!disabled, |this| {
                let (press, click, keys) = (picker.clone(), picker.clone(), picker.clone());
                this.cursor(CursorStyle::PointingHand)
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        press.press(date, window, cx);
                        window.prevent_default();
                    })
                    .on_click(move |_, window, cx| click.select(date, window, cx))
                    .on_key_down(move |event: &KeyDownEvent, _, cx| {
                        let modifiers = event.keystroke.modifiers;
                        if modifiers.alt || modifiers.control || modifiers.platform {
                            return;
                        }
                        if keys.key(&event.keystroke.key, modifiers.shift, cx) {
                            cx.stop_propagation();
                        }
                    })
            });
            let button = effect(button)
                .transform(Transform::new().scale(scale))
                .opacity(if disabled && endpoint { 0.3 } else { 1. });
            let over = picker.clone();
            div()
                .id(id)
                .relative()
                .flex_1()
                .min_w_0()
                .h_8()
                .flex()
                .justify_center()
                .role(Role::GridCell)
                .aria_selected(selected)
                .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
                .on_hover(move |entered, _, cx| {
                    if *entered && !disabled {
                        over.preview(date, cx);
                    }
                })
                .children(self.bar(cx))
                .child(button)
                .into_any_element()
        })
    }
}

/// A bar with round ends where asked. GPUI's own corners are at most half as wide as the bar, but
/// CSS lets one side have them whole.
fn bar_path(w: f32, h: f32, left: bool, right: bool) -> SvgPath {
    let round = |on: bool| {
        let share = if left && right { w / 2. } else { w };
        if on { share.min(h / 2.) } else { 0. }
    };
    let (l, r) = (round(left), round(right));
    SvgPath::builder()
        .move_to(l, 0.)
        .line_to(w - r, 0.)
        .arc_to(r, r, false, true, [w, r])
        .line_to(w, h - r)
        .arc_to(r, r, false, true, [w - r, h])
        .line_to(l, h)
        .arc_to(l, l, false, true, [0., h - l])
        .line_to(0., l)
        .arc_to(l, l, false, true, [l, 0.])
        .close()
        .build()
}

/// A month or a year to choose.
#[derive(Clone)]
struct Choice {
    /// Its first month, which the calendar goes to.
    month: Date,
    name: SharedString,
    short: SharedString,
    selected: bool,
    disabled: bool,
}

fn choices_of(picker: &DateRangePickerHandle) -> (SharedString, Vec<Choice>) {
    let inner = &picker.picker;
    let (rules, month, labels) = (&inner.rules, inner.month, &inner.labels);
    let year = month.year();
    if inner.view == View::Months {
        let choices = (1..=12)
            .filter_map(|number| Date::new(year, number, 1).ok())
            .map(|date| Choice {
                month: date,
                name: picker.format(date, DateStyle::Month),
                short: picker.format(date, DateStyle::ShortMonth),
                selected: date == month,
                disabled: !rules.has_month(date),
            });
        let label = fill(&labels.month_choices, &[("year", &year.to_string())]);
        return (label, choices.collect());
    }
    let years = rules.page_years(inner.year_page);
    let (start, end) = (years.start().to_string(), years.end().to_string());
    let label = fill(&labels.year_choices, &[("start", &start), ("end", &end)]);
    let choices = years
        .filter_map(|choice| Date::new(choice, month.month(), 1).ok())
        .map(|date| Choice {
            month: date,
            name: date.year().to_string().into(),
            short: date.year().to_string().into(),
            selected: date.year() == year,
            disabled: rules.disabled,
        });
    (label, choices.collect())
}

const COLUMNS: isize = 3;

/// The choice that `key` goes to from the one at `from`, past those that are disabled.
fn next_choice(disabled: &[bool], from: usize, key: &str) -> Option<usize> {
    let last = disabled.len() as isize - 1;
    let (mut at, step) = match key {
        "left" => (from as isize - 1, -1),
        "right" => (from as isize + 1, 1),
        "up" => (from as isize - COLUMNS, -1),
        "down" => (from as isize + COLUMNS, 1),
        "home" => (0, 1),
        "end" => (last, -1),
        _ => return None,
    };
    while (0..=last).contains(&at) {
        if !disabled[at as usize] {
            return Some(at as usize);
        }
        at += step;
    }
    None
}

fn choices(
    picker: &DateRangePickerHandle,
    current: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = *cx.theme();
    let inner = &picker.picker;
    let (label, choices) = choices_of(picker);
    let focus = inner.focus.choices.clone().tab_index(0).tab_stop(true);
    let takes_focus = inner.state.read(cx).focus_choices;
    let cursor = window.use_keyed_state("cursor", cx, |window, cx| {
        if takes_focus {
            let focus = focus.clone();
            // It has to be on screen to take the focus.
            window.defer(cx, move |window, cx| focus.focus(window, cx));
        }
        None::<usize>
    });
    let disabled: Rc<[bool]> = choices.iter().map(|choice| choice.disabled).collect();
    let enabled = |at: &usize| disabled.get(*at) == Some(&false);
    let active = cursor
        .read(cx)
        .filter(enabled)
        .or_else(|| {
            choices
                .iter()
                .position(|choice| choice.selected)
                .filter(enabled)
        })
        .or_else(|| disabled.iter().position(|disabled| !disabled));
    let ringed = focus_visible("ring", &focus, window, cx) && current;
    // Escape goes to the topmost layer first, which has to be this and not the popover.
    let escape = (current && focus.is_focused(window)).then(|| {
        let picker = picker.clone();
        overlay("choices", div()).on_dismiss(move |_, window, cx| picker.close_choices(window, cx))
    });
    let cells: Vec<_> = choices
        .into_iter()
        .enumerate()
        .map(|(at, choice)| {
            let focused = active == Some(at) && current;
            let id = ElementId::from(("choice", at));
            window.with_id(id.clone(), |window| {
                let pointer = pointer("pointer", window, cx);
                let pressed = pointer.pressed && !choice.disabled && !motion::reduced_motion(cx);
                let scale = if pressed { 0.96 } else { 1. };
                let scale = animated("scale", scale, motion::SPRING_PRESS, window, cx);
                let (background, color) = if choice.selected {
                    (theme.primary, theme.primary_foreground)
                } else if pointer.hovered && !choice.disabled {
                    (theme.muted, theme.foreground)
                } else {
                    (gpui::transparent_black(), theme.foreground)
                };
                let background = animated("background", background, Transition::CSS, window, cx);
                let color = animated("color", color, Transition::CSS, window, cx);
                let pill = div()
                    .relative()
                    .flex()
                    .items_center()
                    .justify_center()
                    .h_9()
                    .min_w(px(56.))
                    .px_3()
                    .rounded_full()
                    .bg(background)
                    .text_color(color)
                    .when(choice.selected, |this| this.medium())
                    .when(ringed && focused, |this| {
                        let rings = [ring(2., theme.background), ring(4., theme.muted_foreground)];
                        this.child(box_shadow(px(18.), rings))
                    })
                    .child(text(choice.short).tabular().nowrap());
                let button = div()
                    .id(id)
                    .flex()
                    .h(px(52.))
                    .w_full()
                    .items_center()
                    .justify_center()
                    .type_sm()
                    .role(Role::Button)
                    .aria_label(choice.name)
                    .aria_toggled(Toggled::from(choice.selected))
                    .when(choice.disabled, |this| {
                        this.aria(|node| node.set_disabled())
                    })
                    .when(focused, |this| this.track_focus(&focus))
                    .child(pill);
                let button = pointer.track(button).when(!choice.disabled, |this| {
                    let (press, keys) = (cursor.clone(), cursor.clone());
                    let (focus, disabled) = (focus.clone(), disabled.clone());
                    let picker = picker.clone();
                    this.cursor(CursorStyle::PointingHand)
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            press.write(cx, Some(at));
                            focus.focus(window, cx);
                            window.prevent_default();
                        })
                        .on_click(move |_, window, cx| {
                            picker.go_to_month(choice.month, window, cx);
                        })
                        .on_key_down(move |event: &KeyDownEvent, _, cx| {
                            let modifiers = event.keystroke.modifiers;
                            if modifiers.alt || modifiers.control || modifiers.platform {
                                return;
                            }
                            let now = keys.read(cx).unwrap_or(at);
                            let key = event.keystroke.key.as_str();
                            if let Some(next) = next_choice(&disabled, now, key) {
                                keys.write(cx, Some(next));
                                cx.stop_propagation();
                            }
                        })
                });
                effect(button)
                    .transform(Transform::new().scale(scale))
                    .opacity(if choice.disabled { 0.25 } else { 1. })
            })
        })
        .collect();
    div()
        .id("choices")
        .role(Role::Group)
        .aria_label(label)
        .grid()
        .grid_cols(COLUMNS as u16)
        .content_start()
        .gap_2()
        .min_h(px(244.))
        .pt_1()
        .children(cells)
        .children(escape)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_go_past_disabled_choices() {
        // November and December are after the last month.
        let disabled = std::array::from_fn::<_, 12, _>(|month| month > 9 || month == 4);
        let next = |from, key| next_choice(&disabled, from, key);
        assert_eq!(next(3, "right"), Some(5));
        assert_eq!(next(1, "down"), Some(5));
        assert_eq!(next(7, "up"), Some(3));
        assert_eq!(next(9, "right"), None);
        assert_eq!(next(9, "down"), None);
        assert_eq!(next(3, "end"), Some(9));
        assert_eq!(next(3, "home"), Some(0));
        assert_eq!(next(3, "a"), None);
        assert_eq!(next_choice(&[], 0, "end"), None);
    }
}

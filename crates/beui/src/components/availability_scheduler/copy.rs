//! The menu that gives a day's hours to other days.

use super::{
    AvailabilitySchedulerLabels, fill, icon_button,
    model::{WEEKDAYS, index},
};
use crate::{
    Transform, checkbox::Checkbox, interaction::focus_visible, motion::presence_list,
    popover::MorphPopover, prelude::*, tooltip::Tooltip,
};
use gpui::{CursorStyle, Entity, Role, Task};
use jiff::civil::Weekday;
use std::{rc::Rc, time::Duration};

/// How long the button says that it has copied.
const COPIED: Duration = Duration::from_millis(1200);

#[derive(Default)]
struct Menu {
    open: bool,
    picked: Vec<Weekday>,
    /// They have been used, but still show in the panel while it closes.
    applied: bool,
    copied: Option<Task<()>>,
}

pub(super) type OnApply = Rc<dyn Fn(Vec<Weekday>, &mut Window, &mut App)>;

pub(super) fn menu(
    from: Weekday,
    labels: &Rc<AvailabilitySchedulerLabels>,
    on_apply: OnApply,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let state = window.use_keyed_state("copying", cx, |_, _| Menu::default());
    let (toggle, shown) = (state.clone(), state.clone());
    let (for_trigger, for_panel) = (labels.clone(), labels.clone());
    let open = state.read(cx).open;
    MorphPopover::new("copy-menu")
        .w(px(208.))
        .aria_label(labels.copy_to.clone())
        .p_2()
        .open(open)
        .on_open_change(move |open, _, cx| {
            toggle.update(cx, |menu, cx| {
                menu.open = open;
                if open && std::mem::take(&mut menu.applied) {
                    menu.picked.clear();
                }
                cx.notify();
            });
        })
        // As in beUI the focus stays on the button, from where Tab goes to the panel.
        .on_open_auto_focus(|_, _| {})
        .trigger(move |popover, window, cx| {
            let copied = shown.read(cx).copied.is_some();
            let icon = icon(copied, window, cx);
            let name = &for_trigger.weekdays[index(from)];
            let button = icon_button("copy", Some(&popover.focus_handle), window, cx)
                .label(fill(&for_trigger.copy_day, name))
                .expanded(popover.open)
                .icon(icon);
            Tooltip::new("copy-tip")
                .label(for_trigger.copy_times.clone())
                .child(button)
        })
        .content(move |_, window, cx| panel(from, &for_panel, &state, on_apply, window, cx))
}

/// Two sheets, and for a while a check mark in their place.
fn icon(copied: bool, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let press = motion::SPRING_PRESS;
    let reduce = motion::reduced_motion(cx);
    let icons = presence_list("icon", &[copied], press, press, window, cx);
    let icons = icons.into_iter().map(|icon| {
        let shown = if icon.initial && icon.presence.open {
            1.
        } else {
            icon.presence.progress
        };
        let scale = if reduce { 1. } else { 0.5 + 0.5 * shown };
        let drawn = if icon.key {
            lucide::CHECK.size_4().text_color(theme.foreground)
        } else {
            lucide::COPY.size_4()
        };
        let drawn = div()
            .when(!icon.presence.open, |this| this.absolute().top_0().left_0())
            .child(drawn);
        effect(drawn)
            .transform(Transform::new().scale(scale))
            .opacity(shown)
    });
    div().relative().children(icons.collect::<Vec<_>>())
}

fn apply(
    state: &Entity<Menu>,
    days: Vec<Weekday>,
    on_apply: &OnApply,
    window: &mut Window,
    cx: &mut App,
) {
    if days.is_empty() {
        return;
    }
    on_apply(days, window, cx);
    state.update(cx, |menu, cx| {
        menu.open = false;
        menu.applied = true;
        menu.copied = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(COPIED).await;
            this.update(cx, |menu, cx| {
                menu.copied = None;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    });
}

fn panel(
    from: Weekday,
    labels: &AvailabilitySchedulerLabels,
    state: &Entity<Menu>,
    on_apply: OnApply,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let others: Vec<_> = WEEKDAYS.into_iter().filter(|day| *day != from).collect();
    let picked = state.read(cx).picked.clone();
    let days: Vec<_> = others
        .iter()
        .map(|&day| {
            let label = labels.weekdays[index(day)].clone();
            choice(day, label, picked.contains(&day), state, window, cx)
        })
        .collect();
    let none = picked.is_empty();
    let (every, some) = (state.clone(), state.clone());
    let (on_every, on_some) = (on_apply.clone(), on_apply);
    let every = button("every", labels.every_day.clone(), false, false, window, cx)
        .on_click(move |_, window, cx| apply(&every, others.clone(), &on_every, window, cx));
    let some = button("apply", labels.apply.clone(), true, none, window, cx).when(!none, |this| {
        this.on_click(move |_, window, cx| apply(&some, picked.clone(), &on_some, window, cx))
    });
    let hover = pointer("apply-hover", window, cx);
    let faded = match (none, hover.hovered) {
        (true, _) => 0.4,
        (_, true) => 0.9,
        _ => 1.,
    };
    let faded = animated("apply-opacity", faded, Transition::CSS, window, cx);
    let some = hover.track(div().id("apply-hover").child(some));
    div()
        .child(
            div()
                .px_2()
                .py_1p5()
                .type_xs()
                .medium()
                .text_color(theme.muted_foreground)
                .child(text(labels.copy_to.clone())),
        )
        .child(div().flex().flex_col().children(days))
        .child(
            div()
                .mt_1()
                .flex()
                .items_center()
                .gap_2()
                .border_t_1()
                .border_color(theme.border)
                .px_1()
                .pt_2()
                .child(div().flex_1().child(every))
                .child(div().flex_1().child(effect(some).opacity(faded))),
        )
}

/// A day to give the hours to.
fn choice(
    day: Weekday,
    label: SharedString,
    picked: bool,
    state: &Entity<Menu>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let id = ("day", index(day));
    window.with_id(id, |window| {
        let pointer = pointer("pointer", window, cx);
        let background = if pointer.hovered {
            theme.muted
        } else {
            gpui::transparent_black()
        };
        let background = animated("background", background, Transition::CSS, window, cx);
        let state = state.clone();
        let checkbox = Checkbox::new("checkbox")
            .small()
            .checked(picked)
            .label(label)
            .w_full()
            .flex_row_reverse()
            .justify_between()
            .px_3()
            .py_1p5()
            .on_change(move |on, _, cx| {
                state.update(cx, |menu, cx| {
                    menu.picked.retain(|picked| *picked != day);
                    if *on {
                        menu.picked.push(day);
                    }
                    cx.notify();
                });
            });
        let row = div().id(id).rounded_full().bg(background).child(checkbox);
        pointer.track(row)
    })
}

fn button(
    id: &'static str,
    label: SharedString,
    primary: bool,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Stateful<gpui::Div> {
    let theme = *cx.theme();
    window.with_id(id, |window| {
        let focus = window
            .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let ringed = focus_visible("ring", &focus, window, cx) && !disabled;
        let pointer = pointer("pointer", window, cx);
        let (background, color) = match (primary, pointer.hovered, ringed) {
            (true, ..) => (theme.primary, theme.primary_foreground),
            (_, true, _) => (theme.muted, theme.foreground),
            (_, _, true) => (theme.muted, theme.muted_foreground),
            _ => (gpui::transparent_black(), theme.muted_foreground),
        };
        let background = animated("background", background, Transition::CSS, window, cx);
        let color = animated("color", color, Transition::CSS, window, cx);
        let button = div()
            .id(id)
            .relative()
            .flex()
            .justify_center()
            .rounded_full()
            .px_2()
            .py_1p5()
            .type_xs()
            .medium()
            .bg(background)
            .text_color(color)
            .role(Role::Button)
            .aria_label(label.clone())
            .when(disabled, |this| this.aria(|node| node.set_disabled()))
            .track_focus(&focus.tab_index(0).tab_stop(!disabled))
            .when(!disabled, |this| this.cursor(CursorStyle::PointingHand))
            .when(ringed && primary, |this| {
                this.child(box_shadow(px(9999.), [ring(2., theme.ring)]))
            })
            .child(text(label).nowrap());
        pointer.track(button)
    })
}

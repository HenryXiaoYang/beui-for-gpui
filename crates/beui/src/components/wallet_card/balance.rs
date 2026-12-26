//! What the balance last changed by.

use super::TWO_DECIMALS;
use crate::{palette, prelude::*};
use beui_enhance::Transform;

const POP: Transition = Transition::tween(0.2, Ease::OUT);

#[derive(Clone, Copy, PartialEq)]
struct Change {
    nth: usize,
    amount: f64,
}

struct State {
    balance: f64,
    latest: Option<Change>,
    /// The one on screen, which leaves before the latest comes.
    shown: Option<Change>,
}

pub(super) fn change(
    balance: f64,
    first: f64,
    prefix: &SharedString,
    hidden: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let state = window.use_keyed_state("change", cx, |_, _| {
        let first = (first != 0. && !first.is_nan()).then_some(Change {
            nth: 0,
            amount: first,
        });
        State {
            balance,
            latest: first,
            shown: first,
        }
    });
    let latest = state.update(cx, |state, _| {
        let amount = balance - state.balance;
        // Sums of `f64`s differ by less than can be shown, which in beUI is a change of $0.00.
        if amount.abs() >= 0.005 {
            let nth = state.latest.map_or(0, |change| change.nth) + 1;
            state.latest = Some(Change { nth, amount });
        }
        if amount.abs() >= 0.005 || state.balance.is_nan() {
            state.balance = balance;
        }
        state.latest
    });
    let row = div().mt_2().flex().h_7().items_center().justify_center();
    if hidden {
        let stars = text("*****").tracking(0.3);
        return row.child(
            div()
                .relative()
                .top(px(3.))
                .type_px(14., 14.)
                .medium()
                .text_color(theme.muted_foreground)
                .child(stars),
        );
    }

    let mut shown = state.read(cx).shown;
    let mut progress = shown.map_or(0., |change| presence_of(change, latest, window, cx));
    if shown != latest && progress == 0. {
        shown = latest;
        state.update(cx, |state, _| state.shown = shown);
        progress = shown.map_or(0., |change| presence_of(change, latest, window, cx));
    }
    let Some(change) = shown else {
        return row;
    };
    let up = change.amount > 0.;
    let (hue, color) = match (up, theme.dark) {
        (true, true) => (palette::EMERALD_500, palette::EMERALD_400),
        (true, false) => (palette::EMERALD_500, palette::EMERALD_600),
        (false, true) => (palette::RED_500, palette::RED_400),
        (false, false) => (palette::RED_500, palette::RED_600),
    };
    let icon = if up {
        lucide::TRENDING_UP
    } else {
        lucide::TRENDING_DOWN
    };
    let sign = if up { "+" } else { "-" };
    let amount = TWO_DECIMALS.format(change.amount.abs());
    let pill = div()
        .flex()
        .flex_none()
        .items_center()
        .gap_1()
        .rounded_full()
        .bg(alpha(hue, 0.15))
        .px_2p5()
        .py_1()
        .type_xs()
        .medium()
        .text_color(color)
        .child(icon.size_3p5())
        .child(
            text(format!("{sign}{prefix}{amount}"))
                .id("change")
                .tabular()
                .nowrap(),
        );
    let (y, scale) = if motion::reduced_motion(cx) {
        (0., 1.)
    } else {
        let from = if Some(change) == latest { 6. } else { -6. };
        (from * (1. - progress), 0.9 + 0.1 * progress)
    };
    row.child(
        effect(pill)
            .opacity(progress)
            .transform(Transform::new().translate(0., y).scale(scale)),
    )
}

fn presence_of(change: Change, latest: Option<Change>, window: &mut Window, cx: &mut App) -> f32 {
    let target = if Some(change) == latest { 1. } else { 0. };
    animated_from(("pop", change.nth), 0., target, POP, window, cx)
}

//! The dot for one rank, which says how it came about.

use super::Model;
use crate::{
    Transform,
    interaction::focus_visible,
    prelude::*,
    shared::xy::{fill, on_focus_change},
    tooltip::Tooltip,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{CursorStyle, Point, Role};
use std::{rc::Rc, time::Duration};

/// How large it is to the pointer. What shows of it is smaller.
pub(super) const SIZE: f32 = 28.;
const RADIUS: f32 = 10.;
const BORDER: f32 = 1.5;
/// [`motion::SPRING_PRESS`] for what beUI moves with a CSS string, which always starts from rest.
const PRESS: Transition = Transition::Spring {
    stiffness: 500.,
    damping: 30.,
    mass: 0.6,
    delay: 0.,
    cutoff: Some(0.6),
};

/// The dot of a series in one period, which has a rank then, at `origin` in the window. It is drawn
/// exactly there, where GPUI would move it to device pixels.
pub(super) fn dot(
    model: &Rc<Model>,
    (series, period): (usize, usize),
    rank: u32,
    origin: Point<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let row = &model.data.rows[series];
    let (id, color) = (row.id.clone(), row.color);
    let still = motion::reduced_motion(cx);
    let focus = window
        .use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone();
    {
        let (model, id) = (model.clone(), id.clone());
        on_focus_change(&focus, window, cx, move |focused, cx| {
            model.focus(focused.then_some(id), cx);
        });
    }
    let ringed = focus_visible("ring", &focus, window, cx);
    let pointer = pointer("pointer", window, cx);

    let from = |hidden: f32, rest: f32| if still { rest } else { hidden };
    let scale = if pointer.hovered && !still { 1.12 } else { 1. };
    let scale = animated_from("scale", from(0.85, scale), scale, PRESS, window, cx);
    let opacity = if model.is_dimmed(&id) { 0.22 } else { 1. };
    let fade = Transition::tween(0.18, Ease::OUT);
    let opacity = animated_from("opacity", from(0., opacity), opacity, fade, window, cx);
    let glow = if model.is_highlighted(&id) { 0.12 } else { 0. };
    let glow = animated("glow", glow, Transition::tween(0.15, Ease::OUT), window, cx);
    let wait = period.min(8) as f32 * 0.025 + series.min(4) as f32 * 0.015;
    let arrive = if still {
        Transition::NONE
    } else {
        PRESS.delay(wait)
    };
    let arrived = animated_from("arrive", from(0.85, 1.), 1., arrive, window, cx);

    let circle = |radius: f32| {
        let (left, right) = (SIZE / 2. - radius, SIZE / 2. + radius);
        SvgPath::builder()
            .move_to(left, SIZE / 2.)
            .arc_to(radius, radius, false, true, [right, SIZE / 2.])
            .arc_to(radius, radius, false, true, [left, SIZE / 2.])
            .close()
            .build()
    };
    let halo = drawing(move |_, window, _| {
        if glow > 0. {
            let at = Placement::at(origin, 1.);
            circle(SIZE / 2.).fill(at, color.opacity(glow), window);
        }
    });
    let disc = drawing(move |_, window, _| {
        let at = Placement::at(origin, 1.);
        circle(RADIUS).fill(at, theme.background, window);
        circle(RADIUS - BORDER / 2.).stroke(Stroke::new(BORDER), at, color, window);
    });
    let face = div()
        .size_full()
        // Chrome rounds the quarter pixel over the rank up.
        .pt(px(0.5))
        .flex()
        .items_center()
        .justify_center()
        .mono()
        .type_ratio(11.)
        .medium()
        .text_color(color)
        .child(disc.cover())
        .child(text(rank.to_string()));
    let spoken = fill(
        &model.labels.point,
        &[
            ("name", &row.name),
            ("period", &model.data.periods[period]),
            ("rank", &rank.to_string()),
        ],
    );
    let (keys, toggle) = (model.clone(), model.clone());
    let button = pointer
        .track(div().id("button"))
        .role(Role::Button)
        .aria_label(spoken)
        .aria_toggled(model.is_pinned(&id).into())
        .track_focus(&focus)
        .cursor(CursorStyle::PointingHand)
        .on_key_down(move |event, window, cx| keys.on_key(event, window, cx))
        .on_click(move |_, window, cx| toggle.toggle(&id, window, cx))
        .relative()
        .size(px(SIZE))
        .rounded_full()
        .when(ringed, |this| {
            let ring = div().absolute().inset(px(-4.)).rounded_full();
            this.child(ring.border_2().border_color(theme.ring))
        })
        .child(halo.cover())
        .child(effect(face).transform(Transform::new().scale(arrived)));
    let let_go = model.clone();
    Tooltip::new("tip")
        // An open tooltip keeps Escape to itself, where in beUI the dot hears of it too. Nothing
        // else closes it from the keyboard while the dot has focus.
        .on_open_change(move |open, window, cx| {
            if !open && focus.is_focused(window) && window.last_input_was_keyboard() {
                let_go.release(window, cx);
            }
        })
        .delay(Duration::from_millis(60))
        .min_w(px(156.))
        .content(content(model, (series, period), rank, cx))
        .child(
            effect(button)
                .opacity(opacity)
                .transform(Transform::new().scale(scale)),
        )
}

fn content(
    model: &Model,
    (series, period): (usize, usize),
    rank: u32,
    cx: &App,
) -> impl IntoElement + use<> {
    /// The line height of 11px text in `text-xs`, which sets it as a ratio.
    const LINE: f32 = 11. * 4. / 3.;
    let muted = cx.theme().muted_foreground;
    let (row, labels) = (&model.data.rows[series], &model.labels);
    let before = period
        .checked_sub(1)
        .and_then(|period| Some((row.ranks[period]?, period)));
    let change = match before.map(|(before, _)| i64::from(before) - i64::from(rank)) {
        None => labels.no_previous.clone(),
        Some(0) => labels.no_change.clone(),
        Some(gain) => model.change(gain),
    };
    let line = || div().flex().justify_between().gap_4();
    let small = || div().type_px(11., LINE).text_color(muted);
    let previously = before.map(|(rank, period)| {
        let rank = rank.to_string();
        let values = [("rank", &*rank), ("period", &*model.data.periods[period])];
        small()
            .mt_1()
            .child(text(fill(&labels.previously, &values)))
    });
    div()
        .child(
            small().child(
                line()
                    .items_center()
                    .child(text(row.name.clone()).nowrap())
                    .child(text(model.data.periods[period].clone()).nowrap()),
            ),
        )
        .child(
            line()
                .mt_2()
                .items_start()
                .child(
                    div()
                        .mono()
                        .type_lg()
                        .medium()
                        .text_color(row.color)
                        .child(text(format!("#{rank}"))),
                )
                // On the baseline of the rank.
                .child(div().pt_2().type_xs().child(text(change).nowrap())),
        )
        .children(previously)
}

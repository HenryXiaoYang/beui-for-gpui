//! The dot for one rank, which says how it came about.

use super::Model;
use crate::{
    Transform,
    interaction::focus_visible,
    prelude::*,
    shared::xy::{fill, on_focus_change, scroll_to},
    tooltip::Tooltip,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{Bounds, CursorStyle, Point, Role, ScrollHandle};
use std::{rc::Rc, time::Duration};

/// How large it is to the pointer. What shows of it is smaller.
pub(super) const SIZE: f32 = 28.;
const RADIUS: f32 = 10.;
const BORDER: f32 = 1.5;
/// How everything of a series appears, and steps back for another one.
pub(super) const FADE: Transition = Transition::tween(0.18, Ease::OUT);
/// [`motion::SPRING_PRESS`] for what beUI moves with a CSS string, which always starts from rest.
const PRESS: Transition = motion::SPRING_PRESS.from_rest();

/// Whether a dot at `origin` in the window can be seen, as far as the plot is scrolled.
pub(super) fn shows(origin: Point<Pixels>, scroll: &ScrollHandle) -> bool {
    let view = scroll.bounds();
    origin.x < view.right() && origin.x + px(SIZE) > view.left()
}

/// The dot of a series in one period, which has a rank then, at `origin` in the window. It is drawn
/// exactly there, where GPUI would move it to device pixels. While it can't be seen, it is only
/// there for the keyboard, and only if that can get to it from where it is.
#[expect(clippy::too_many_arguments, reason = "all of it is this dot's")]
pub(super) fn dot(
    model: &Rc<Model>,
    (series, period): (usize, usize),
    rank: u32,
    origin: Point<Pixels>,
    near: bool,
    scroll: &ScrollHandle,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let still = motion::reduced_motion(cx);
    let visible = shows(origin, scroll);
    // Scrolling to it doesn't let it appear again.
    let there = window.use_keyed_state("there", cx, |_, _| still);
    let there = there.update(cx, |there, _| {
        *there |= !visible;
        *there
    });
    if !near {
        return None;
    }
    let theme = *cx.theme();
    let row = &model.data.rows[series];
    let (id, color) = (row.id.clone(), row.color);
    let focus = window
        .use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone();
    let keyboard = window.last_input_was_keyboard();
    {
        let (model, scroll) = (model.clone(), scroll.clone());
        let place = (id.clone(), Some(model.data.keys[period].clone()));
        on_focus_change(&focus, window, cx, move |focused, cx| {
            if focused && keyboard {
                scroll_to(&scroll, Bounds::new(origin, size(px(SIZE), px(SIZE))));
            }
            model.focus(focused.then_some(place), cx);
        });
    }
    let spoken = fill(
        &model.labels.point,
        &[
            ("name", &row.name),
            ("period", &model.data.periods[period]),
            ("rank", &rank.to_string()),
        ],
    );
    let (keys, toggle) = (model.clone(), model.clone());
    let toggled = id.clone();
    let button = div()
        .id("button")
        .size(px(SIZE))
        .role(Role::Button)
        .aria_label(spoken)
        .aria_toggled(model.is_pinned(&id).into())
        .track_focus(&focus)
        .on_key_down(move |event, window, cx| keys.on_key(event, window, cx))
        .on_click(move |_, window, cx| toggle.toggle(&toggled, window, cx));
    if !visible {
        return Some(button.into_any_element());
    }

    let ringed = focus_visible("ring", &focus, window, cx);
    let pointer = pointer("pointer", window, cx);

    let from = |hidden: f32, rest: f32| if there { rest } else { hidden };
    let scale = if pointer.hovered && !still { 1.12 } else { 1. };
    let scale = animated_from("scale", from(0.85, scale), scale, PRESS, window, cx);
    let opacity = animated_from("opacity", from(0., 1.), 1., FADE, window, cx);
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
    let button = pointer
        .track(button)
        .cursor(CursorStyle::PointingHand)
        .relative()
        .rounded_full()
        .when(ringed, |this| {
            let ring = div().absolute().inset(px(-4.)).rounded_full();
            this.child(ring.border_2().border_color(theme.ring))
        })
        .child(halo.cover())
        .child(effect(face).transform(Transform::new().scale(arrived)));
    let tip = Tooltip::new("tip")
        .delay(Duration::from_millis(60))
        // The focus was here before the dot could be seen.
        .default_open(keyboard && focus.is_focused(window))
        .min_w(px(156.))
        .content(
            div()
                .relative()
                .child(content(model, (series, period), rank, cx))
                .child(over_tip(model, id)),
        )
        .child(
            effect(button)
                .opacity(opacity)
                .transform(Transform::new().scale(scale)),
        );
    Some(tip.into_any_element())
}

/// Covers a tooltip up to its edge and tells when the pointer is on it.
fn over_tip(model: &Rc<Model>, id: SharedString) -> impl IntoElement + use<> {
    let model = model.clone();
    div()
        .id("over")
        .absolute()
        // The tooltip's own padding and border.
        .left(px(-13.))
        .right(px(-13.))
        .top(px(-5.))
        .bottom(px(-5.))
        .on_hover(move |over, _, cx| model.read(&id, *over, cx))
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

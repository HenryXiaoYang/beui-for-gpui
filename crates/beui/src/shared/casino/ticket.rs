//! The receipt at the end of a round: a ticket stub, notched at a dashed tear line, over the
//! dimmed game.

use crate::{
    Filter, Transform,
    interaction::focus_visible,
    modal::inert,
    prelude::*,
    text::tracking,
    vector::{Placement, SvgPath, drawing},
};
use gpui::{FocusHandle, Role};
use std::rc::Rc;

/// The tear line sits this far down, and the notches are cut there.
const TEAR: f32 = 104.;
const NOTCH: f32 = 8.9;
const CORNER: f32 = 16.;
const WIDTH: f32 = 272.;
const ENTER: Transition = Transition::tween(0.2, Ease::OUT);
const LEAVE: Transition = Transition::tween(0.15, Ease::OUT);
/// Its parts arrive in reading order.
const PART: Transition = Transition::tween(0.25, Ease::OUT);

/// A round's outcome that is shown or on its way out.
pub(crate) struct Shown<T> {
    pub outcome: Rc<T>,
    pub open: bool,
    /// Counts the receipts shown, for the ids of what moves in one.
    pub serial: usize,
    backdrop: f32,
    /// Opacity, distance down and scale.
    card: [f32; 3],
}

/// Follows the receipt for `outcome`, which is drawn while it is given and until it has left.
pub(crate) fn shown<T: 'static>(
    outcome: Option<Rc<T>>,
    window: &mut Window,
    cx: &mut App,
) -> Option<Shown<T>> {
    let last = window.use_keyed_state("receipt", cx, |_, _| (0, None::<Rc<T>>));
    let open = outcome.is_some();
    let (serial, outcome) = last.update(cx, |(serial, last), _| {
        if let Some(outcome) = outcome {
            *serial += usize::from(last.is_none());
            *last = Some(outcome);
        }
        (*serial, last.clone())
    });
    let outcome = outcome?;
    let (target, fade) = if open { (1., ENTER) } else { (0., LEAVE) };
    let backdrop = animated_from(("backdrop", serial), 0., target, fade, window, cx);
    let still = [0., 0., 1.];
    let (from, to, transition) = match (open, motion::reduced_motion(cx)) {
        // Rises with a little settle, and leaves quickly.
        (true, false) => (LOW, SHOWN, Transition::spring_for(0.4, 0.15)),
        (true, true) => (still, SHOWN, Transition::tween(0.2, Ease::CSS_OUT)),
        (false, false) => (LOW, [0., 8., 0.98], LEAVE),
        (false, true) => (still, still, LEAVE),
    };
    let card = animated_from(("card", serial), from, to, transition, window, cx);
    if !open && backdrop == 0. && card == to {
        last.update(cx, |(_, last), _| *last = None);
        return None;
    }
    Some(Shown {
        outcome,
        open,
        serial,
        backdrop,
        card,
    })
}

const LOW: [f32; 3] = [0., 16., 0.96];
const SHOWN: [f32; 3] = [1., 0., 1.];

/// What stands behind a ticket.
pub(crate) struct Backdrop<'a> {
    /// What pressing it does, for assistive technology.
    pub label: SharedString,
    pub focus: &'a FocusHandle,
    /// The corners of the game it covers.
    pub radius: f32,
    pub ring: crate::shadow::Shadow,
}

impl<T> Shown<T> {
    /// Covers a positioned parent. Pressing anywhere calls `on_close`.
    pub(crate) fn element(
        &self,
        name: SharedString,
        backdrop: Backdrop,
        ticket: Ticket,
        window: &mut Window,
        cx: &mut App,
        on_close: impl Fn(&mut Window, &mut App) + 'static,
    ) -> AnyElement {
        let theme = *cx.theme();
        let focus = backdrop.focus.clone();
        let radius = px(backdrop.radius);
        let ringed = focus_visible("backdrop-ring", &focus, window, cx) && self.open;
        let surface = div()
            .id("backdrop")
            .relative()
            .size_full()
            .rounded(radius)
            .bg(alpha(theme.background, 0.55))
            .role(Role::Button)
            .aria_label(backdrop.label)
            .when(ringed, |this| {
                this.child(box_shadow(radius, [backdrop.ring]))
            })
            .when(self.open, |this| {
                this.track_focus(&focus.tab_index(0).tab_stop(true))
                    .on_click(move |_, window, cx| on_close(window, cx))
            });
        let [opacity, y, scale] = self.card;
        let shadow = |y, blur, opacity| Filter::DropShadow {
            x: 0.,
            y,
            blur,
            color: gpui::black().opacity(opacity),
        };
        let card = div()
            .id("ticket")
            .w_full()
            .max_w(px(WIDTH))
            .role(Role::Group)
            .aria_label(name)
            .child(ticket.element(self.serial, window, cx));
        let card = effect(card)
            .filter(shadow(1., 1., 0.12))
            .filter(shadow(12., 16., 0.3))
            .opacity(opacity.clamp(0., 1.))
            .transform(Transform::new().translate(0., y).scale(scale));
        let surface = effect(surface)
            .rounded(radius)
            .backdrop(Filter::Blur(2.))
            .opacity(self.backdrop);
        let stand = div()
            .cover()
            .flex()
            .items_center()
            .justify_center()
            .p_4()
            .child(card);
        div()
            .cover()
            .child(inert(div().cover().child(surface), !self.open))
            .child(inert(stand, true))
            .into_any_element()
    }
}

/// What a ticket says.
pub(crate) struct Ticket {
    /// The color behind the outcome.
    pub tint: Hsla,
    pub title: SharedString,
    pub title_color: Hsla,
    /// The multiplier, in 30px type.
    pub readout: AnyElement,
    pub rows: Vec<(SharedString, SharedString)>,
    /// A picture of the round, beside the rows.
    pub miniature: Option<AnyElement>,
    /// Shrinks it to fit a small game.
    pub scale: f32,
}

impl Ticket {
    fn element(self, serial: usize, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let mut part = |nth: usize, delay: f32, child: AnyElement| {
            let enter = PART.delay(if reduce { 0. } else { delay });
            let id = ElementId::from(("part", serial * 4 + nth));
            let p = animated_from(id, 0., 1., enter, window, cx);
            let y = if reduce { 0. } else { 6. * (1. - p) };
            effect(child)
                .opacity(p)
                .transform(Transform::new().translate(0., y))
        };
        let title = text(self.title.to_uppercase())
            .tracking(tracking::WIDE)
            .nowrap();
        let title = div()
            .type_xs()
            .medium()
            .text_color(self.title_color)
            .child(title);
        let readout = div().type_3xl().semibold().child(self.readout);
        let rows = self.rows.into_iter().map(|(label, value)| {
            let label = text(label).nowrap();
            div()
                .flex()
                .justify_between()
                .gap_2()
                .child(div().text_color(theme.muted_foreground).child(label))
                .child(
                    div()
                        .flex_auto()
                        .text_right()
                        .medium()
                        .child(text(value).tabular().nowrap()),
                )
        });
        let rows = div()
            .flex()
            .flex_col()
            .gap_1p5()
            .type_xs()
            .children(rows)
            .into_any_element();
        let top = div()
            .h(px(TEAR))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_1()
            .px_5()
            .bg(self.tint)
            .child(part(0, 0.05, title.into_any_element()))
            .child(part(1, 0.1, readout.into_any_element()));
        let bottom = div()
            .flex()
            .items_center()
            .gap_4()
            .px_5()
            .pt_4()
            .pb_5()
            .child(div().flex_1().child(part(2, 0.18, rows)))
            .children(
                (self.miniature).map(|miniature| div().flex_none().child(part(3, 0.24, miniature))),
            );
        let ticket = div()
            .w_full()
            .bg(theme.card)
            .text_color(theme.foreground)
            .child(top)
            .child(tear_line(theme.border))
            .child(bottom);
        effect(ticket)
            .mask(outline())
            .transform(Transform::new().scale(self.scale))
    }
}

/// CSS's `border-dashed` of 2px, whose gaps stretch so that a dash ends each side.
fn tear_line(color: Hsla) -> impl IntoElement {
    let line = drawing(move |bounds, window, _| {
        let mut path = SvgPath::builder();
        for x in dashes(bounds.size.width.into()) {
            path = path
                .move_to(x, 0.)
                .line_to(x + DASH, 0.)
                .line_to(x + DASH, 2.)
                .line_to(x, 2.)
                .close();
        }
        path.build()
            .fill(Placement::at(bounds.origin, 1.), color, window);
    });
    div().mx_4().h(px(2.)).child(line.size_full())
}

const DASH: f32 = 4.;
const DASH_GAP: f32 = 2.;

/// Where the dashes of a line start: as many as come closest to the usual gap.
fn dashes(width: f32) -> impl Iterator<Item = f32> {
    let fewer = ((width + DASH_GAP) / (DASH + DASH_GAP)).floor().max(2.);
    let gap = |count: f32| (width - count * DASH) / (count - 1.);
    let (few, more) = (gap(fewer), gap(fewer + 1.));
    let (count, gap) = if more <= 0. || (few - DASH_GAP).abs() < (more - DASH_GAP).abs() {
        (fewer, few)
    } else {
        (fewer + 1., more)
    };
    (0..count as usize).map(move |nth| nth as f32 * (DASH + gap))
}

/// The ticket's shape: round corners and a notch at each end of the tear line.
fn outline() -> impl IntoElement {
    drawing(|bounds, window, _| {
        let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        let (c, n) = (CORNER, NOTCH);
        SvgPath::builder()
            .move_to(c, 0.)
            .line_to(w - c, 0.)
            .arc_to(c, c, false, true, [w, c])
            .line_to(w, TEAR - n)
            .arc_to(n, n, false, false, [w, TEAR + n])
            .line_to(w, h - c)
            .arc_to(c, c, false, true, [w - c, h])
            .line_to(c, h)
            .arc_to(c, c, false, true, [0., h - c])
            .line_to(0., TEAR + n)
            .arc_to(n, n, false, false, [0., TEAR - n])
            .line_to(0., c)
            .arc_to(c, c, false, true, [c, 0.])
            .close()
            .build()
            .fill(Placement::at(bounds.origin, 1.), gpui::white(), window);
    })
    .size_full()
}

/// Where the line through a text starts: two thirds up from the baseline, less half the line.
pub(crate) const STRIKE_2XL: f32 = 15.5;
pub(crate) const STRIKE_3XL: f32 = 18.5;

/// A lost multiplier, struck through with a 2px line `top` pixels down.
pub(crate) fn struck(label: String, top: f32, color: Hsla) -> impl IntoElement {
    let line = div()
        .absolute()
        .left_0()
        .right_0()
        .top(px(top))
        .h(px(2.))
        .bg(color);
    div()
        .relative()
        .flex_none()
        .text_color(color)
        .child(text(label).tabular().nowrap())
        .child(line)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dashes_reach_both_ends() {
        let starts: Vec<_> = dashes(240.).collect();
        assert_eq!(starts.len(), 40);
        assert!((starts[39] + DASH - 240.).abs() < 1e-3);
    }
}

//! The ring.

use super::{
    Model,
    model::{CENTER, SIZE, ring},
};
use crate::{
    prelude::*,
    shared::xy::{in_view, measured},
    vector::{Placement, Stroke, drawing},
};
use gpui::{Bounds, CursorStyle, Role};
use std::rc::Rc;

/// Seconds the ring takes to turn and grow in.
const SWEEP: f32 = 0.9;

/// The ring of a donut chart. Its children, usually a
/// [`DonutChartCenter`](super::DonutChartCenter), show in its middle. Goes inside a
/// [`DonutChart`](super::DonutChart).
#[derive(IntoElement)]
pub struct DonutChartPlot {
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl DonutChartPlot {
    /// Only the ring: add a [`DonutChartCenter`](super::DonutChartCenter) as a child for the
    /// readout. Panics when it is drawn outside a [`DonutChart`](super::DonutChart).
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }
}

impl ParentElement for DonutChartPlot {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// As wide as there is room for, up to 256px by default.
impl Styled for DonutChartPlot {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for DonutChartPlot {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let children = self.children;
        let mut plot = measured("plot", move |bounds, window, cx| {
            plot(&model, children, bounds, window, cx)
        })
        .mx_auto()
        .max_w(px(256.))
        .aspect_square();
        plot.style().refine(&self.style);
        plot
    }
}

fn plot(
    model: &Rc<Model>,
    children: Vec<AnyElement>,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let reduce = motion::reduced_motion(cx);
    let seen = window.use_keyed_state("seen", cx, |_, _| false);
    let shown = seen.update(cx, |seen, _| {
        *seen |= reduce || in_view(bounds, 0.4, window);
        *seen
    });
    // While it waits to be seen nothing moves.
    let sweeps_for = if shown { SWEEP } else { 0. };
    let since = motion::elapsed("since", shown, Some(sweeps_for), window, cx);
    // Segments come one after the other only in the first sweep.
    let entered = shown && since >= SWEEP;
    let sweep = if reduce || entered {
        1.
    } else if shown {
        Ease::OUT.at(since / SWEEP)
    } else {
        0.
    };

    let segments: Vec<_> = model
        .placed
        .iter()
        .enumerate()
        .map(|(index, segment)| {
            let focused = model.active.as_ref() == Some(&segment.id);
            let opacity = match shown {
                false => 0.,
                true if model.active.is_some() && !focused => 0.3,
                true => 1.,
            };
            let delay = if entered {
                0.
            } else {
                0.15 + index as f32 * 0.06
            };
            let (fade, pop) = if reduce {
                (Transition::NONE, Transition::NONE)
            } else {
                let fade = Transition::tween(0.4, Ease::OUT).delay(delay);
                (fade, motion::SPRING_LAYOUT)
            };
            let hidden = if reduce { opacity } else { 0. };
            let scale = if focused && shown { 1.05 } else { 1. };
            window.with_id(segment.id.clone(), |window| {
                let opacity = animated_from("opacity", hidden, opacity, fade, window, cx);
                let scale = animated_from("scale", 1., scale, pop, window, cx);
                (segment.path(model.radius), segment.color, opacity, scale)
            })
        })
        .collect();

    let (radius, thickness) = (model.radius, model.thickness);
    let track = alpha(cx.theme().muted, 0.6);
    let drawing = drawing(move |bounds, window, _| {
        let fit = Placement::fit(bounds, SIZE, SIZE);
        ring(radius).stroke(Stroke::new(thickness), fit, track, window);
        for (path, color, opacity, scale) in segments {
            // Both the ring and the segment scale around the ring's center.
            let scale = scale * (0.88 + 0.12 * sweep);
            let offset = px(CENTER * fit.scale * (1. - scale));
            let at = Placement {
                origin: fit.origin + point(offset, offset),
                scale: fit.scale * scale,
                ..fit
            };
            let at = at.rotated(-90. * (1. - sweep));
            let color = color.opacity((opacity * sweep).clamp(0., 1.));
            path.stroke(Stroke::round(thickness), at, color, window);
        }
    });

    div()
        .size_full()
        .relative()
        .child(
            div()
                .id("ring")
                .cover()
                .role(Role::Image)
                .aria_label(model.label.clone())
                .child(drawing.size_full()),
        )
        .when(shown, |this| this.child(pointer_layer(model, bounds, cx)))
        .when(!children.is_empty(), |this| {
            this.child(
                div()
                    .cover()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_center()
                    .children(children),
            )
        })
        .into_any_element()
}

/// Finds the segment under the pointer from the arcs as they rest, a little wider than drawn, so
/// that one which pops out doesn't slip from under the pointer.
fn pointer_layer(model: &Rc<Model>, bounds: Bounds<Pixels>, cx: &App) -> impl IntoElement + use<> {
    let over = model.focus.read(cx).over.is_some();
    let (moving, leaving) = (model.clone(), model.clone());
    div()
        .id("pointer")
        .cover()
        .when(over, |this| this.cursor(CursorStyle::PointingHand))
        .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
        .on_mouse_move(move |event, window, cx| {
            let fit = Placement::fit(bounds, SIZE, SIZE);
            let at = event.position - fit.origin;
            let at = [at.x, at.y].map(|length| f32::from(length) / fit.scale);
            let reach = moving.thickness / 2. + 4.;
            // The last one lies on top.
            let hit = moving
                .placed
                .iter()
                .rev()
                .find(|segment| segment.holds(at, moving.radius, reach));
            let next = hit.map(|segment| segment.id.clone());
            moving.point(next, window, cx);
        })
        .on_hover(move |hovered, window, cx| {
            if !hovered {
                leaving.point(None, window, cx);
            }
        })
}

impl Model {
    /// The pointer is now over this segment of the ring.
    fn point(&self, next: Option<SharedString>, window: &mut Window, cx: &mut App) {
        let last = self.focus.update(cx, |focus, _| {
            std::mem::replace(&mut focus.over, next.clone())
        });
        if last == next {
            return;
        }
        match (next, last) {
            (Some(next), _) => self.set_active(Some(next), window, cx),
            (None, Some(last)) => self.leave(&last, window, cx),
            (None, None) => {}
        }
    }
}

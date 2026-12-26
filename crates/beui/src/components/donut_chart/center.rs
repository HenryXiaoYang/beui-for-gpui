//! The readout in the ring's hole.

use super::{DonutPlacedSegment, Model};
use crate::{
    number::{DigitSwap, DigitSwapDirection},
    prelude::*,
};
use gpui::{Role, accesskit::Live, relative};

type Content =
    Box<dyn FnOnce(Option<&DonutPlacedSegment>, f64, &mut Window, &mut App) -> AnyElement>;

/// The value of the focused segment of a donut chart, or the total of all. Goes inside a
/// [`DonutChartPlot`](super::DonutChartPlot).
#[derive(IntoElement)]
pub struct DonutChartCenter {
    total_label: Option<SharedString>,
    content: Option<Content>,
    style: StyleRefinement,
}

impl DonutChartCenter {
    /// Shows the total with a caption, or the focused segment's value, name and share. Panics when
    /// it is drawn outside a [`DonutChart`](super::DonutChart).
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {
            total_label: None,
            content: None,
            style: StyleRefinement::default(),
        }
    }

    /// Caption under the total, in place of
    /// [`DonutChartLabels::total`](super::DonutChartLabels::total).
    pub fn total_label(mut self, label: impl Into<SharedString>) -> Self {
        self.total_label = Some(label.into());
        self
    }

    /// Draws this in place of the value and its caption. It gets the focused segment, or `None`,
    /// and the total.
    pub fn content<E: IntoElement>(
        mut self,
        content: impl FnOnce(Option<&DonutPlacedSegment>, f64, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Some(Box::new(move |segment, total, window, cx| {
            content(segment, total, window, cx).into_any_element()
        }));
        self
    }
}

impl Styled for DonutChartCenter {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The line under the value: of a segment with its color, or of the total.
#[derive(Clone, PartialEq)]
struct Caption {
    color: Option<Hsla>,
    text: SharedString,
}

impl RenderOnce for DonutChartCenter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let active = model.active.as_ref();
        let segment = active.and_then(|id| model.placed.iter().find(|item| item.id == *id));
        let value = segment.map_or(model.total, |segment| segment.value);
        let number = (model.format_value)(value);
        let caption = match segment {
            Some(segment) => Caption {
                color: Some(segment.color),
                text: format!("{} · {}", segment.name, segment.percent()).into(),
            },
            None => Caption {
                color: None,
                text: self.total_label.unwrap_or(model.labels.total.clone()),
            },
        };
        let mut root = div().id("center").relative().max_w(relative(0.56));
        root.style().refine(&self.style);
        if let Some(content) = self.content {
            // What it says itself has to have an id.
            return root
                .role(Role::Status)
                .aria(|node| node.set_live(Live::Polite))
                .child(content(segment, model.total, window, cx));
        }
        let last = window.use_keyed_state("value", cx, |_, _| (value, DigitSwapDirection::Up));
        let direction = last.update(cx, |(last, direction), _| {
            if *last != value {
                *direction = if value > *last {
                    DigitSwapDirection::Up
                } else {
                    DigitSwapDirection::Down
                };
                *last = value;
            }
            *direction
        });
        let label = format!("{number}, {}", caption.text);
        let key = segment.map(|segment| segment.id.clone());
        root.announce(label, Live::Polite)
            .child(
                div().h_8().flex().items_center().justify_center().child(
                    DigitSwap::new("number", number)
                        .direction(direction)
                        .tracking(-0.025)
                        .type_2xl()
                        .medium(),
                ),
            )
            .child(captions(key, caption, window, cx))
    }
}

/// The caption, sliding up past the one it replaces.
fn captions(
    key: Option<SharedString>,
    caption: Caption,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let muted = cx.theme().muted_foreground;
    let reduce = motion::reduced_motion(cx);
    let transition = Transition::tween(if reduce { 0.12 } else { 0.22 }, Ease::OUT);
    let away = if reduce { 0. } else { 1. };
    let line = bounds_tracker("line", window, cx);
    let width = line.get(cx).map(|bounds| bounds.size.width);
    let present = motion::presence_list("captions", &[key], transition, transition, window, cx);
    let lines = present.into_iter().map(|item| {
        let name = match item.key {
            Some(id) => ElementId::from(id),
            None => ElementId::from(0usize),
        };
        window.with_id(name, |window| {
            let open = item.presence.open;
            // One that leaves keeps what it said, and the place it had in the line.
            let last = window.use_keyed_state("last", cx, |_, _| (caption.clone(), width));
            if open {
                last.update(cx, |last, _| *last = (caption.clone(), width));
            }
            let (caption, width) = last.read(cx).clone();
            let start = if item.initial { [1., 0.] } else { [0., away] };
            let target = if open { [1., 0.] } else { [0., -away] };
            let [opacity, y] = animated_from("motion", start, target, transition, window, cx);
            let line = div()
                .map(|this| match width {
                    Some(width) if !open => this.absolute().top_0().left_0().w(width),
                    _ => this,
                })
                .h_4()
                .flex()
                .items_center()
                .justify_center()
                .gap_1p5()
                .children(
                    caption
                        .color
                        .map(|color| div().flex_none().size_2().rounded_full().bg(color)),
                )
                .child(div().min_w_0().child(text(caption.text).truncate()));
            effect(line)
                .opacity(opacity)
                .transform(crate::Transform::new().translate(0., y * 16.))
        })
    });
    div()
        .relative()
        .mt_1()
        .h_4()
        .overflow_hidden()
        .type_xs()
        .text_color(muted)
        .child(line.probe())
        .children(lines.collect::<Vec<_>>())
}

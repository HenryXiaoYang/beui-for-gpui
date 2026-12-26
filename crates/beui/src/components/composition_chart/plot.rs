//! The stacks or bands, and what inspects them.

use super::{CompositionChartView, Model, tooltip};
use crate::{
    format::to_fixed,
    interaction::{DragPhase, draggable, focus_visible},
    prelude::*,
    shared::xy::{RangeInput, measured, sm},
    tooltip::Tooltip,
    vector::{Placement, Stroke, SvgPath, SvgPathBuilder, drawing},
};
use gpui::{Bounds, Context, CursorStyle, Entity, FocusHandle, Subscription};
use std::rc::Rc;

/// The shares of a composition chart and their tooltip. Goes inside a
/// [`CompositionChart`](super::CompositionChart).
#[derive(IntoElement)]
pub struct CompositionChartPlot {
    style: StyleRefinement,
}

impl CompositionChartPlot {
    /// Needs no data of its own: it draws the [`CompositionChart`](super::CompositionChart) around
    /// it, and panics when it is drawn outside of one.
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for CompositionChartPlot {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// How the periods are being inspected.
struct Input {
    focus: FocusHandle,
    /// Whether the tooltip shows.
    open: bool,
    /// A key was pressed since it got focus, which shows the ring also after a click.
    keyed: bool,
    _subscriptions: [Subscription; 2],
}

impl Input {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        // GPUI tells of focus while it is still drawing, when a change wouldn't be drawn.
        let subscriptions = [
            cx.on_focus(&focus, window, |_, window, cx| {
                cx.defer_in(window, |this, _, cx| this.set_open(true, cx));
            }),
            cx.on_blur(&focus, window, |_, window, cx| {
                cx.defer_in(window, |this, _, cx| {
                    this.keyed = false;
                    this.set_open(false, cx);
                });
            }),
        ];
        Self {
            focus,
            open: false,
            keyed: false,
            _subscriptions: subscriptions,
        }
    }

    fn set_open(&mut self, open: bool, cx: &mut Context<Self>) {
        self.open = open;
        cx.notify();
    }
}

impl RenderOnce for CompositionChartPlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let model = Model::of_part();
        let columns = &model.data.columns;
        let mut root = div().flex();
        let (Some(first), Some(last), Some(column), false) = (
            columns.first(),
            columns.last(),
            model.column(),
            model.data.series.is_empty(),
        ) else {
            root = root
                .min_h(px(256.))
                .items_center()
                .justify_center()
                .type_sm()
                .text_color(theme.muted_foreground)
                .child(text(model.labels.empty.clone()));
            root.style().refine(&self.style);
            return root;
        };
        let line = || {
            div()
                .flex()
                .justify_between()
                .type_ratio(11.)
                .text_color(theme.muted_foreground)
        };
        let title = if column.valid {
            column.id.clone()
        } else {
            format!("{} · {}", column.id, model.labels.no_data).into()
        };
        let input = window.use_keyed_state("input", cx, Input::new);
        let (focus, keyed, open) = {
            let input = input.read(cx);
            (input.focus.clone(), input.keyed, input.open)
        };
        let ringed = focus_visible("ring", &focus, window, cx) || keyed;
        let tracker = bounds_tracker("bounds", window, cx);
        let marks = {
            let model = model.clone();
            measured("marks", move |bounds, window, cx| {
                marks(&model, bounds, window, cx)
            })
            .h_full()
        };
        let plot = div()
            .relative()
            .h(px(if sm(window) { 320. } else { 256. }))
            .child(tracker.probe())
            .when(ringed, |this| {
                this.child(
                    div()
                        .absolute()
                        .inset(px(-6.))
                        .border_2()
                        .border_color(theme.ring),
                )
            })
            .child(marks)
            .child(inspector(&model, &input, &tracker, window, cx));
        let mut tip = Tooltip::new("tooltip")
            .follow_cursor(true)
            .anchor_point((model.index as f32 + 0.5) / columns.len() as f32, 0.3)
            .open(open)
            .on_open_change(move |open, _, cx| {
                input.update(cx, |input, cx| input.set_open(open, cx));
            })
            .content(tooltip::content(&model, column))
            .max_w(window.viewport_size().width - px(16.));
        if let Some(bounds) = tracker.get(cx) {
            tip = tip.anchor(bounds);
        }
        root = root
            .min_w_0()
            .flex_col()
            .gap_3()
            .child(
                line()
                    .child(text(title))
                    .child(div().mono().child(text("100%"))),
            )
            .child(plot)
            .child(tip)
            .child(
                line()
                    .gap_4()
                    .child(text(first.id.clone()))
                    .child(text(last.id.clone())),
            );
        root.style().refine(&self.style);
        root
    }
}

/// Takes the pointer and the keyboard for all periods: one stop for Tab, whatever their number.
fn inspector(
    model: &Rc<Model>,
    input: &Entity<Input>,
    tracker: &crate::interaction::BoundsTracker,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let count = model.data.columns.len();
    let range = RangeInput {
        label: model.labels.inspect.clone(),
        value: model.index,
        count,
        text: spoken(model),
        focus: input.read(cx).focus.clone(),
        disabled: false,
    };
    let point = {
        let (model, tracker) = (model.clone(), tracker.clone());
        move |x: Pixels, window: &mut Window, cx: &mut App| {
            let Some(bounds) = tracker.get(cx).filter(|bounds| !bounds.is_empty()) else {
                return;
            };
            let along = ((x - bounds.left()) / bounds.size.width).clamp(0., 1.);
            let index = (along * count as f32) as usize;
            model.select(index.min(count - 1), window, cx);
        }
    };
    let (moving, entering) = (point.clone(), point.clone());
    let (hover, keys, change, drag) = (input.clone(), input.clone(), input.clone(), input.clone());
    let hover_model = model.clone();
    let element = div()
        .id("inspector")
        .cover()
        .cursor(CursorStyle::Crosshair)
        .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
        .on_mouse_move(move |event, window, cx| moving(event.position.x, window, cx))
        .on_hover(move |hovered, window, cx| {
            // A drag goes on outside.
            if hover_model.state.read(cx).dragging {
                return;
            }
            if *hovered {
                entering(window.mouse_position().x, window, cx);
            }
            hover.update(cx, |input, cx| input.set_open(*hovered, cx));
        })
        .on_key_down(move |event, _, cx| {
            keys.update(cx, |input, cx| {
                input.keyed = true;
                if event.keystroke.key == "escape" {
                    input.open = false;
                }
                cx.notify();
            });
        });
    let element = {
        let model = model.clone();
        range.attach(element, move |next, window, cx| {
            model.select(next, window, cx);
            change.update(cx, |input, cx| input.set_open(true, cx));
        })
    };
    let (tracker, dragged) = (tracker.clone(), model.clone());
    draggable("drag", element, window, cx, move |event, window, cx| {
        let inside = tracker
            .get(cx)
            .is_some_and(|bounds| bounds.contains(&event.position));
        dragged.state.update(cx, |state, cx| {
            state.dragging = event.phase != DragPhase::End;
            cx.notify();
        });
        if event.phase == DragPhase::Start || !inside && event.phase == DragPhase::End {
            let open = event.phase == DragPhase::Start;
            drag.update(cx, |input, cx| input.set_open(open, cx));
        }
        if event.phase != DragPhase::End {
            point(event.position.x, window, cx);
        }
    })
}

/// The inspected period in words, with what the tooltip shows.
fn spoken(model: &Model) -> SharedString {
    let Some(column) = model.column() else {
        return SharedString::default();
    };
    if !column.valid {
        return format!("{}. {}", column.id, model.labels.incomplete).into();
    }
    let parts = model.data.series.iter().zip(&column.segments);
    let parts =
        parts.map(|(series, segment)| format!("{} {}%", series.name, to_fixed(segment.share, 1)));
    format!("{}. {}", column.id, parts.collect::<Vec<_>>().join(", ")).into()
}

/// One path for each series, whatever the number of periods.
fn marks(model: &Model, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let reduce = motion::reduced_motion(cx);
    let spring = if reduce {
        Transition::NONE
    } else {
        motion::SPRING_LAYOUT
    };
    let size = bounds.size.map(f32::from);
    let scale = [size.width / 100., size.height / 100.];
    let mut shapes: Vec<(SvgPath, Hsla)> = Vec::new();
    for (index, series) in model.data.series.iter().enumerate() {
        let opacity = if model.dimmed(&series.id) { 0.18 } else { 0.9 };
        window.with_id(series.id.clone(), |window| match model.view {
            CompositionChartView::Area => {
                let fade = Transition::tween(0.18, Ease::CSS_OUT);
                let opacity = animated_from("area", 0., opacity, fade, window, cx);
                shapes.push((model.data.area(index, scale), series.color.opacity(opacity)));
            }
            CompositionChartView::Bar => {
                let opacity = animated("bars", opacity, spring, window, cx);
                let path = bars(model, index, scale, spring, window, cx);
                let color = series.color.opacity(opacity.clamp(0., 1.));
                shapes.push((path.build(), color));
            }
        });
    }
    let count = model.data.columns.len() as f32;
    let middle = (model.index as f32 + 0.5) / count * 100.;
    let cursor = animated("cursor", middle, spring, window, cx) / 100. * size.width;
    drawing(move |bounds, window, _| {
        for y in [0., 0.25, 0.5, 0.75, 1.] {
            let line = Bounds {
                origin: bounds.origin + point(px(0.), bounds.size.height * y - px(0.5)),
                size: gpui::size(bounds.size.width, px(1.)),
            };
            window.paint_quad(gpui::fill(line, theme.border));
        }
        let at = Placement::at(bounds.origin, 1.);
        for (path, color) in shapes {
            path.fill(at, color, window);
        }
        let line = SvgPath::builder()
            .move_to(cursor, 0.)
            .line_to(cursor, size.height);
        let dashed = Stroke::new(1.).dash(3., 3., 0.);
        let color = theme.foreground.opacity(0.7);
        line.build().stroke(dashed, at, color, window);
    })
    .size_full()
    .into_any_element()
}

/// The parts of all stacks that belong to one series. `scale` is a hundredth of the plot's size.
fn bars(
    model: &Model,
    series: usize,
    scale: [f32; 2],
    spring: Transition,
    window: &mut Window,
    cx: &mut App,
) -> SvgPathBuilder {
    let count = model.data.columns.len() as f32;
    let mut path = SvgPath::builder();
    for (index, column) in model.data.columns.iter().enumerate() {
        if !column.valid {
            continue;
        }
        let segment = column.segments[series];
        let [offset, share] = [segment.offset, segment.share].map(|part| part as f32);
        let target = [100. - offset - share, share];
        let [y, height] = animated(column.id.clone(), target, spring, window, cx);
        let (top, bottom) = (y * scale[1], (y + height) * scale[1]);
        let left = (index as f32 * 100. + 10.) / count * scale[0];
        let right = left + 80. / count * scale[0];
        path = path
            .move_to(left, top)
            .line_to(right, top)
            .line_to(right, bottom)
            .line_to(left, bottom)
            .close();
    }
    path
}

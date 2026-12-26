//! The bars.

use super::{Model, StatusBarStatus};
use crate::{
    interaction::{DragPhase, draggable, focus_visible},
    prelude::*,
    shared::xy::{RangeInput, Way, animated_points, fill, in_view, measured, rounded_rect, sm},
    vector::{Placement, Stroke, SvgPath, SvgPathBuilder, drawing},
};
use gpui::{Bounds, Context, CursorStyle, FocusHandle, Subscription};
use std::rc::Rc;

/// A short entrance is spread across the whole history, even with hundreds of periods.
const ENTRANCE_SPAN: f32 = 0.18;
/// When the last bar has surely come to rest.
const ENTRANCE_END: f32 = 1.5;
/// The space that takes the pointer.
const HIT_HEIGHT: f32 = 44.;

/// The bars of a status bar. Goes inside a [`StatusBar`](super::StatusBar).
#[derive(IntoElement)]
pub struct StatusBarPlot {
    bar_height: Pixels,
    bar_radius: Option<Pixels>,
    show_labels: bool,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl StatusBarPlot {
    /// Draws bars 32px high, with the first and the last period named below. Panics when it is
    /// drawn outside a [`StatusBar`](super::StatusBar).
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {
            bar_height: px(32.),
            bar_radius: None,
            show_labels: true,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// How tall the bars are, 32px by default. The pointer finds them in 44px in any case.
    pub fn bar_height(mut self, height: impl Into<Pixels>) -> Self {
        self.bar_height = height.into();
        self
    }

    /// How round the bars' corners are. By default their ends are half circles.
    pub fn bar_radius(mut self, radius: impl Into<Pixels>) -> Self {
        self.bar_radius = Some(radius.into());
        self
    }

    /// Whether the first and the last period are named below, as they are by default.
    pub fn show_labels(mut self, show_labels: bool) -> Self {
        self.show_labels = show_labels;
        self
    }
}

/// Goes below the labels.
impl ParentElement for StatusBarPlot {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for StatusBarPlot {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// How the bars are being inspected.
struct Input {
    focus: FocusHandle,
    model: Rc<Model>,
    focused: bool,
    /// A press is what focused the plot, until it is released.
    pointer_driven: bool,
    /// A key was pressed since it got focus, after which a press no longer hides the ring.
    keyed: bool,
    /// The period the pointer was over last.
    last: Option<usize>,
    _subscriptions: [Subscription; 2],
}

impl Input {
    fn new(model: Rc<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        // GPUI tells of focus while it is still drawing, when a change wouldn't be drawn.
        let subscriptions = [
            cx.on_focus(&focus, window, |_, window, cx| {
                cx.defer_in(window, |this, window, cx| {
                    this.focused = true;
                    if !this.pointer_driven {
                        this.inspect(this.model.active().unwrap_or(0), window, cx);
                    }
                });
            }),
            cx.on_blur(&focus, window, |_, window, cx| {
                cx.defer_in(window, |this, _, cx| {
                    (this.focused, this.pointer_driven, this.keyed) = (false, false, false);
                    this.model.inspection.set_open(false, cx);
                });
            }),
        ];
        Self {
            focus,
            model,
            focused: false,
            pointer_driven: false,
            keyed: false,
            last: None,
            _subscriptions: subscriptions,
        }
    }

    fn inspect(&self, index: usize, window: &mut Window, cx: &mut App) {
        if let Some((datum, _)) = self.model.rows.get(index) {
            let inspection = &self.model.inspection;
            inspection.set_active(Some(datum.id.clone()), window, cx);
            inspection.set_open(true, cx);
        }
    }

    /// The pointer is `along` the plot, as a part of its width.
    fn point(&mut self, along: f32, window: &mut Window, cx: &mut App) {
        let count = self.model.rows.len();
        let index = ((along.clamp(0., 1.) * count as f32) as usize).min(count.saturating_sub(1));
        // Escape hides the tooltip until the pointer reaches another period.
        if self.last.replace(index) != Some(index) {
            self.inspect(index, window, cx);
        }
    }
}

impl RenderOnce for StatusBarPlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let model = Model::of_part();
        let mut root = div().min_w_0().flex().flex_col();
        let (Some((first, _)), Some((last, _))) = (model.rows.first(), model.rows.last()) else {
            root = root
                .py_4()
                .type_sm()
                .text_color(theme.muted_foreground)
                .child(text(model.labels.empty.clone()));
            root.style().refine(&self.style);
            return root;
        };
        let labels = self.show_labels.then(|| {
            div()
                .flex()
                .justify_between()
                .gap_4()
                .type_xs()
                .text_color(theme.muted_foreground)
                .child(text(first.label.clone()))
                .child(text(last.label.clone()))
        });
        let input = window.use_keyed_state("input", cx, {
            let model = model.clone();
            |window, cx| Input::new(model, window, cx)
        });
        input.update(cx, |input, _| input.model = model.clone());
        let focus = input.read(cx).focus.clone();
        let ringed = focus_visible("ring", &focus, window, cx) || input.read(cx).keyed;
        let bars = {
            let model = model.clone();
            let shape = (self.bar_height.into(), self.bar_radius.map(f32::from));
            measured("bars", move |bounds, window, cx| {
                bars(&model, shape, bounds, window, cx)
            })
            .h_full()
        };
        let plot = div()
            .relative()
            .h(px(HIT_HEIGHT))
            .child(model.plot.probe())
            .when(ringed, |this| {
                this.child(
                    div()
                        .absolute()
                        .inset(px(-6.))
                        .rounded(px(12.))
                        .border_2()
                        .border_color(theme.ring),
                )
            })
            .child(bars)
            .child(inspector(&model, input, window, cx));
        root = root
            .gap_1p5()
            .child(plot)
            .children(labels)
            .children(self.children);
        root.style().refine(&self.style);
        root
    }
}

/// Takes the pointer and the keyboard for all bars: one stop for Tab, whatever their number.
fn inspector(
    model: &Rc<Model>,
    input: gpui::Entity<Input>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let index = model.active().unwrap_or(0);
    let (datum, status) = &model.rows[index];
    let spoken = [
        Some(&datum.label),
        Some(&status.label),
        datum.description.as_ref(),
    ]
    .into_iter()
    .flatten()
    .filter(|part| !part.is_empty())
    .map(|part| part.as_ref())
    .collect::<Vec<_>>()
    .join(". ");
    let range = RangeInput {
        label: fill(&model.labels.inspect, &[("label", &model.label)]),
        value: index,
        count: model.rows.len(),
        text: spoken.into(),
        focus: input.read(cx).focus.clone(),
        disabled: false,
    };
    let plot = model.plot.clone();
    let along = move |x: Pixels, cx: &App| {
        let bounds = plot.get(cx)?;
        (bounds.size.width > px(0.)).then(|| (x - bounds.left()) / bounds.size.width)
    };
    let point = {
        let input = input.clone();
        move |x: Pixels, window: &mut Window, cx: &mut App| {
            if let Some(along) = along(x, cx) {
                input.update(cx, |input, cx| input.point(along, window, cx));
            }
        }
    };
    let (moving, leaving, keys, changing) =
        (point.clone(), input.clone(), input.clone(), input.clone());
    let element = div()
        .id("inspector")
        .cover()
        .cursor(CursorStyle::Crosshair)
        .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
        .on_mouse_move(move |event, window, cx| {
            if event.pressed_button.is_none() {
                moving(event.position.x, window, cx);
            }
        })
        .on_hover(move |hovered, _, cx| {
            if !hovered {
                leaving.update(cx, |input, cx| {
                    // A drag goes on outside.
                    if !input.pointer_driven {
                        input.last = None;
                        if !input.focused {
                            input.model.inspection.set_open(false, cx);
                        }
                    }
                });
            }
        })
        .on_key_down(move |event, _, cx| {
            let inspection = keys.update(cx, |input, cx| {
                cx.notify();
                (input.pointer_driven, input.keyed) = (false, true);
                input.model.inspection.clone()
            });
            match event.keystroke.key.as_str() {
                "escape" => inspection.set_open(false, cx),
                "left" | "right" | "up" | "down" | "home" | "end" => inspection.set_open(true, cx),
                _ => {}
            }
        });
    let element = range.attach(element, move |next, window, cx| {
        changing.update(cx, |input, cx| input.inspect(next, window, cx));
    });
    draggable("drag", element, window, cx, move |event, window, cx| {
        match event.phase {
            DragPhase::Start => input.update(cx, |input, _| {
                (input.pointer_driven, input.last) = (true, None);
            }),
            DragPhase::Move => {}
            DragPhase::End => {
                return input.update(cx, |input, _| input.pointer_driven = false);
            }
        }
        point(event.position.x, window, cx);
    })
}

/// Bars that look the same are one path, so a still history is a path per status.
fn bars(
    model: &Model,
    (height, radius): (f32, Option<f32>),
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let still = motion::reduced_motion(cx);
    let seen = window.use_keyed_state("seen", cx, |_, _| false);
    let visible = seen.update(cx, |seen, _| {
        *seen |= in_view(bounds, 0., window);
        *seen
    });
    let since = motion::elapsed(
        "since",
        visible,
        visible.then_some(ENTRANCE_END),
        window,
        cx,
    );
    let entering = visible && since < ENTRANCE_END;

    let count = model.rows.len();
    let area = bounds.size.map(f32::from);
    // beUI's gaps leave nothing of a few hundred bars. They stay a pixel wide here while they can.
    let widest = (area.width / count as f32 - 1.).max(0.);
    let gap = widest.min(if sm(window) { 4. } else { 2. });
    let width = ((area.width - gap * (count - 1) as f32) / count as f32).max(0.);
    // Chromium lays bars out in 64ths of a pixel, and what is left over goes to later ones.
    let before = move |index: usize| {
        let shared = (index as f32 * width * 64. - 0.01).floor() / 64.;
        shared.max(0.) + index as f32 * gap
    };
    let scale = window.scale_factor();
    let snap = move |at: f32| (at * scale).round() / scale;
    let origin = f32::from(bounds.origin.x);
    let foreground = cx.theme().foreground;

    let active = model.active().filter(|_| model.inspection.open);
    let ringed: Vec<_> = (0..count)
        .map(|index| Some([if active == Some(index) { 1. } else { 0. }]))
        .collect();
    let ringed = animated_points("rings", &model.ids, &ringed, Way::Fade(0.1), window, cx);

    let mut fills: Vec<(Hsla, SvgPathBuilder)> = Vec::new();
    let mut rings: Vec<(Hsla, SvgPath)> = Vec::new();
    for (index, (datum, status)) in model.rows.iter().enumerate() {
        let left = snap(origin + before(index));
        let right = snap(origin + before(index + 1) - gap);
        let (x, w) = (left - origin, right - left);
        window.with_id(datum.id.clone(), |window| {
            let layers = crossfade(status, window, cx);
            let (shown, rise) = if entering {
                let delay = if still {
                    0.
                } else {
                    index as f32 / (count - 1).max(1) as f32 * ENTRANCE_SPAN
                };
                let fade = Transition::tween(if still { 0.15 } else { 0.24 }, Ease::OUT);
                let shown = animated_from("shown", 0., 1., fade.delay(delay), window, cx);
                // `motion` moves a text such as this transform from 0 to 100.
                let spring = motion::SPRING_PRESS.delay(delay);
                let rise = animated_from("rise", 0., 100., spring, window, cx) / 100.;
                (shown, if still { 1. } else { rise })
            } else {
                (if visible { 1. } else { 0. }, 1.)
            };
            let stretch = 0.9 + 0.1 * rise;
            let middle = area.height / 2. + 4. * (1. - rise);
            let h = height * stretch;
            let round = radius.unwrap_or(f32::MAX).min(w / 2.).min(height / 2.);
            for (color, opacity) in layers {
                let color = color.opacity(opacity * shown);
                let at = match fills.iter().position(|(known, _)| *known == color) {
                    Some(at) => at,
                    None => {
                        fills.push((color, SvgPath::builder()));
                        fills.len() - 1
                    }
                };
                let path = std::mem::take(&mut fills[at].1);
                let area = [x, middle - h / 2., w, h];
                fills[at].1 = rounded_rect(path, area, [round, round * stretch]);
            }
            let [ring] = ringed[index].unwrap_or_default();
            if ring > 0. {
                // One pixel wide, two pixels away.
                let out = 2.5;
                let area = [x - out, middle - h / 2. - out, w + out * 2., h + out * 2.];
                let path = rounded_rect(SvgPath::builder(), area, [round + out; 2]);
                rings.push((foreground.opacity(0.6 * ring * shown), path.build()));
            }
        });
    }
    drawing(move |bounds, window, _| {
        let at = Placement::at(bounds.origin, 1.);
        for (color, path) in fills {
            path.build().fill(at, color, window);
        }
        for (color, path) in rings {
            path.stroke(Stroke::new(1.), at, color, window);
        }
    })
    .size_full()
    .into_any_element()
}

/// The colors of one bar and how much of each shows. A period keeps still, and only the color
/// fades over when a new status arrives.
fn crossfade(
    status: &StatusBarStatus,
    window: &mut Window,
    cx: &mut App,
) -> impl Iterator<Item = (Hsla, f32)> + use<> {
    let key = (status.id.clone(), status.color);
    let layers = motion::presence_list(
        "colors",
        &[key],
        Transition::tween(0.16, Ease::OUT),
        Transition::tween(0.12, Ease::OUT),
        window,
        cx,
    );
    layers.into_iter().map(|layer| {
        let opacity = if layer.initial && layer.presence.open {
            1.
        } else {
            layer.presence.progress
        };
        (layer.key.1, opacity)
    })
}

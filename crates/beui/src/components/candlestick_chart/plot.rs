//! The candles and the crosshair. Candles fade in one after the other on the first draw. The live
//! candle's body, wick and volume spring to new values, and the line at the last price follows.

use super::{Candle, Data, Model};
use crate::{
    interaction::focus_visible,
    palette,
    prelude::*,
    shared::xy::{Plan, Way, animated_points, backdrop, fill, measured, placed},
    vector::{Placement, Stroke, SvgPath, SvgPathBuilder, drawing},
};
use gpui::{
    Bounds, Context, CursorStyle, Entity, FocusHandle, HoverListenerMode, Role, Subscription,
};
use std::rc::Rc;

/// Space on the right for the prices.
const AXIS: f32 = 64.;
const VOLUME_SHARE: f32 = 0.18;
const GAP: f32 = 8.;

/// The candles, their volume and the price axis. Goes inside a
/// [`CandlestickChart`](super::CandlestickChart).
#[derive(IntoElement)]
pub struct CandlestickChartPlot {
    height: Pixels,
    style: StyleRefinement,
}

impl CandlestickChartPlot {
    /// Needs no data of its own: it draws the candles of the
    /// [`CandlestickChart`](super::CandlestickChart) around it, and panics when it is drawn outside
    /// of one.
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {
            height: px(320.),
            style: StyleRefinement::default(),
        }
    }

    /// Height of the candles and their volume together, 320px by default.
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = height.into();
        self
    }
}

impl Styled for CandlestickChartPlot {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The candles as they are drawn: where they are closer than a pixel, one for all that share it.
#[derive(Clone)]
pub(super) struct Columns {
    data: Rc<Data>,
    /// How many candles are in each.
    per: usize,
    pub keys: Rc<[SharedString]>,
    pub candles: Rc<[Candle]>,
}

impl Columns {
    pub fn new(data: &Rc<Data>, per: usize) -> Self {
        let candles = match per {
            1 => data.candles.clone(),
            _ => data.candles.chunks(per).enumerate().map(merged).collect(),
        };
        Self {
            data: data.clone(),
            per,
            keys: match per {
                1 => data.ids.clone(),
                _ => candles.iter().map(|candle| candle.id.clone()).collect(),
            },
            candles,
        }
    }
}

/// The candle of a longer period, known by its place.
fn merged((place, candles): (usize, &[Candle])) -> Candle {
    let mut drawn = candles.iter().filter(|candle| candle.is_drawn());
    let mut whole = drawn.next().unwrap_or(&candles[0]).clone();
    for candle in drawn {
        whole.high = whole.high.max(candle.high);
        whole.low = whole.low.min(candle.low);
        whole.close = candle.close;
        whole.volume = whole.volume.max(candle.volume);
    }
    whole.id = place.to_string().into();
    whole
}

struct State {
    focus: FocusHandle,
    model: Rc<Model>,
    /// How far down the pointer is, while it is among the prices.
    pointer_y: Option<f32>,
    /// Candles come in one after the other only at first, not when a new one opens.
    entered: bool,
    columns: Columns,
    _blur: Subscription,
}

impl State {
    fn new(model: Rc<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        // GPUI tells of focus while it is still drawing, when a change wouldn't be drawn.
        let blur = cx.on_blur(&focus, window, |_, window, cx| {
            cx.defer_in(window, |this, window, cx| {
                this.model.set_active(None, window, cx);
            });
        });
        Self {
            focus,
            pointer_y: None,
            entered: false,
            columns: Columns::new(&model.data, 1),
            model,
            _blur: blur,
        }
    }

    fn set_pointer(&mut self, y: Option<f32>, cx: &mut Context<Self>) {
        if self.pointer_y != y {
            self.pointer_y = y;
            cx.notify();
        }
    }
}

impl RenderOnce for CandlestickChartPlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let state = window.use_keyed_state("plot-state", cx, {
            let model = model.clone();
            |window, cx| State::new(model, window, cx)
        });
        state.update(cx, |state, _| state.model = model.clone());
        let focus = state.read(cx).focus.clone();
        let ringed = focus_visible("plot-ring", &focus, window, cx);
        let ring = cx.theme().ring;

        let last = model.data.candles.len().saturating_sub(1);
        let spoken = model.focus().map(|candle| {
            let price = |value: f64| (model.format_price)(value);
            fill(
                &model.labels.value_text,
                &[
                    ("label", &candle.label),
                    ("open", &price(candle.open)),
                    ("high", &price(candle.high)),
                    ("low", &price(candle.low)),
                    ("close", &price(candle.close)),
                ],
            )
        });
        let mut root = div()
            .id("plot")
            .role(Role::Slider)
            .aria_label(model.label.clone())
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(last as f64)
            .aria_numeric_value(model.active().unwrap_or(last) as f64)
            .when_some(spoken, |this, spoken| this.aria_value(spoken))
            .track_focus(&focus.tab_stop(true))
            .relative()
            .w_full()
            .h(self.height)
            .rounded_xl()
            .cursor(CursorStyle::Crosshair)
            .on_key_down({
                let state = state.clone();
                move |event, window, cx| {
                    let modifiers = event.keystroke.modifiers;
                    if modifiers.alt || modifiers.control || modifiers.platform {
                        return;
                    }
                    let model = state.read(cx).model.clone();
                    let last = model.data.candles.len().saturating_sub(1);
                    let current = model.active().unwrap_or(last);
                    let next = match event.keystroke.key.as_str() {
                        "left" => Some(current.saturating_sub(1)),
                        "right" => Some((current + 1).min(last)),
                        "home" => Some(0),
                        "end" => Some(last),
                        "escape" => None,
                        _ => return,
                    };
                    cx.stop_propagation();
                    state.update(cx, |state, cx| state.set_pointer(None, cx));
                    model.set_active(next, window, cx);
                }
            });
        root.style().refine(&self.style);
        root.when(ringed, |this| {
            this.child(box_shadow(px(12.), [crate::shadow::ring(2., ring)]))
        })
        .child(
            measured("candles", move |bounds, window, cx| {
                plot(&model, &state, bounds, window, cx)
            })
            .h_full(),
        )
    }
}

fn plot(
    model: &Rc<Model>,
    state: &Entity<State>,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = *cx.theme();
    let [width, height] = [bounds.size.width, bounds.size.height].map(f32::from);
    let plot_width = (width - AXIS).max(0.);
    let price_height = (height * (1. - VOLUME_SHARE) - GAP).max(1.);
    let count = model.data.candles.len();
    let slot = plot_width / count.max(1) as f32;
    let spring = if motion::reduced_motion(cx) {
        Transition::NONE
    } else {
        motion::SPRING_LAYOUT
    };
    let pointer_y = state.read(cx).pointer_y;
    let frame = Frame {
        slot,
        height,
        price_height,
    };
    let candles = if plot_width > 0. {
        candles(model, state, frame, window, cx)
    } else {
        Vec::new()
    };
    let y = |price: f64| model.scale.y(price, price_height);
    let last_y =
        (model.last_price).map(|price| animated("last-price", y(price), spring, window, cx));

    let mut grid = SvgPath::builder();
    for tick in model.scale.ticks() {
        grid = grid.move_to(0., y(tick)).line_to(plot_width, y(tick));
    }
    let grid = grid.build();
    let level = move |y: f32| {
        SvgPath::builder()
            .move_to(0., y)
            .line_to(plot_width, y)
            .build()
    };
    let mut cross = Vec::new();
    if let Some(index) = model.active() {
        let x = (index as f32 + 0.5) * slot;
        cross.push(SvgPath::builder().move_to(x, 0.).line_to(x, height).build());
    }
    cross.extend(pointer_y.map(level));
    let marks = drawing(move |bounds, window, _| {
        let at = Placement::at(bounds.origin, 1.);
        let thin = Stroke::new(1.);
        grid.stroke(thin.dash(2., 6., 0.), at, theme.border, window);
        for (path, color) in candles {
            path.build().fill(at, color, window);
        }
        if let Some(y) = last_y {
            let color = theme.foreground.opacity(0.45);
            level(y).stroke(thin.dash(3., 4., 0.), at, color, window);
        }
        for line in cross {
            line.stroke(thin, at, theme.foreground.opacity(0.3), window);
        }
    });

    // Every price on the axis is centred on its line.
    let price = |value: f64| text((model.format_price)(value)).tabular().nowrap();
    let label = |label: gpui::Div, y: f32| {
        placed(label.mono().type_xs(), move |size, plot, _, _| {
            point(plot.width - size.width, px(y) - size.height / 2.)
        })
    };
    let ticks = model.scale.ticks().map(|tick| {
        let tag = div().pr_1().text_color(theme.muted_foreground);
        label(tag.child(price(tick)), y(tick))
    });
    let last = model.last_price.zip(last_y).map(|(value, y)| {
        let tag = div()
            .relative()
            .child(backdrop(theme.primary, f32::MAX))
            .px_2()
            .py_0p5()
            .text_color(theme.primary_foreground);
        label(tag.child(price(value)), y)
    });
    let pointed = pointer_y.map(|y| {
        let tag = div()
            .relative()
            .child(backdrop(theme.muted, 6.))
            .px_1p5()
            .py_0p5()
            .text_color(theme.foreground);
        label(tag.child(price(model.scale.price_at(y, price_height))), y)
    });

    let (moving, leaving) = (state.clone(), state.clone());
    div()
        .id("surface")
        .relative()
        .size_full()
        .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
        .on_mouse_move(move |event, window, cx| {
            let at = (event.position - bounds.origin).map(f32::from);
            if at.x > plot_width || count == 0 || slot <= 0. {
                return;
            }
            let model = moving.update(cx, |state, cx| {
                state.set_pointer(Some(at.y).filter(|y| *y <= price_height), cx);
                state.model.clone()
            });
            let index = (at.x.max(0.) / slot) as usize;
            model.set_active(Some(index.min(count - 1)), window, cx);
        })
        .on_hover(move |hovered, window, cx| {
            if !hovered {
                let model = leaving.update(cx, |state, cx| {
                    state.set_pointer(None, cx);
                    state.model.clone()
                });
                model.set_active(None, window, cx);
            }
        })
        .child(marks.cover())
        .children(ticks)
        .children(last)
        .children(pointed)
        .into_any_element()
}

#[derive(Clone, Copy)]
struct Frame {
    slot: f32,
    height: f32,
    price_height: f32,
}

/// The tops and heights of a candle's wick, body and volume.
fn shape(model: &Model, candle: &Candle, frame: Frame) -> [f32; 6] {
    let y = |price: f64| model.scale.y(price, frame.price_height);
    let wick = y(candle.high);
    // The highest volume fills its share, also when it is less than 1.
    let share = candle.volume / model.data.volume_max;
    let share = if share.is_finite() { share as f32 } else { 0. };
    let volume = (share * frame.height * VOLUME_SHARE).max(0.5);
    [
        wick,
        (y(candle.low) - wick).max(1.),
        y(candle.open.max(candle.close)),
        (y(candle.open) - y(candle.close)).abs().max(1.),
        frame.height - volume,
        volume,
    ]
}

/// Every candle, as one path for all that share a color and an opacity.
fn candles(
    model: &Model,
    state: &Entity<State>,
    frame: Frame,
    window: &mut Window,
    cx: &mut App,
) -> Vec<(SvgPathBuilder, Hsla)> {
    let still = motion::reduced_motion(cx);
    let per = (1. / frame.slot).ceil().max(1.) as usize;
    let (columns, regrouped, entered) = state.update(cx, |state, _| {
        let regrouped = state.entered && state.columns.per != per;
        if state.columns.per != per || !Rc::ptr_eq(&state.columns.data, &model.data) {
            state.columns = Columns::new(&model.data, per);
        }
        (state.columns.clone(), regrouped, state.entered)
    });
    let active = model.active().map(|active| active / per);

    let mut opacities = Vec::with_capacity(columns.candles.len());
    let mut shapes = Vec::with_capacity(columns.candles.len());
    for (index, candle) in columns.candles.iter().enumerate() {
        let dimmed = active.is_some_and(|active| active != index);
        opacities.push(Some([if dimmed { 0.45 } else { 1. }]));
        shapes.push(candle.is_drawn().then(|| shape(model, candle, frame)));
    }
    let shown = animated_points(
        "opacity",
        &columns.keys,
        &opacities,
        Plan {
            way: if regrouped { Way::Jump } else { Way::Fade(0.3) },
            initial: (!still).then_some([0.]),
            delay: &|index| {
                if still || entered {
                    0.
                } else {
                    ((index * per) as f32 * 0.012).min(0.6)
                }
            },
        },
        window,
        cx,
    );
    if !entered && shown.iter().zip(&opacities).any(|(at, to)| at == to) {
        state.update(cx, |state, _| state.entered = true);
    }
    let way = if still || regrouped {
        Way::Jump
    } else {
        Way::Spring
    };
    let shapes = animated_points("shapes", &columns.keys, &shapes, way, window, cx);

    let mut paths: Vec<(SvgPathBuilder, Hsla)> = Vec::new();
    let mut add = |color: Hsla, boxes: &[[f32; 4]]| {
        let at = match paths.iter().position(|(_, known)| *known == color) {
            Some(at) => at,
            None => {
                paths.push((SvgPath::builder(), color));
                paths.len() - 1
            }
        };
        for [x, y, w, h] in boxes {
            let path = std::mem::take(&mut paths[at].0);
            paths[at].0 = path
                .move_to(*x, *y)
                .line_to(x + w, *y)
                .line_to(x + w, y + h)
                .line_to(*x, y + h)
                .close();
        }
    };
    let slot = frame.slot * per as f32;
    let w = (slot * 0.62).max(1.);
    for (index, candle) in columns.candles.iter().enumerate() {
        let (Some([opacity]), Some(shape)) = (shown[index], shapes[index]) else {
            continue;
        };
        let [wick, wick_height, body, body_height, volume, volume_height] = shape;
        let color: Hsla = if candle.close >= candle.open {
            palette::EMERALD_500.into()
        } else {
            palette::ROSE_500.into()
        };
        let center = (index as f32 + 0.5) * slot;
        let x = center - w / 2.;
        // One shape, so nothing shows through where the body covers the wick.
        let candle = [
            [center - 0.5, wick, 1., wick_height],
            [x, body, w, body_height],
        ];
        add(color.opacity(opacity), &candle);
        add(
            color.opacity(opacity * 0.28),
            &[[x, volume, w, volume_height]],
        );
    }
    paths
}

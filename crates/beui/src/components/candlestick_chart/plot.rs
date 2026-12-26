//! The candles and the crosshair. Candles fade in one after the other on the first draw. The live
//! candle's body, wick and volume spring to new values, and the line at the last price follows.

use super::{Candle, Model};
use crate::{
    interaction::focus_visible,
    palette,
    prelude::*,
    shared::xy::{backdrop, fill, measured, placed},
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

    /// 320px by default.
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

struct State {
    focus: FocusHandle,
    model: Rc<Model>,
    /// How far down the pointer is, while it is among the prices.
    pointer_y: Option<f32>,
    /// Candles come in one after the other only at first, not when a new one opens.
    entered: bool,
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
            model,
            pointer_y: None,
            entered: false,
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

        let last = model.candles.len().saturating_sub(1);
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
                    let last = model.candles.len().saturating_sub(1);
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
    let count = model.candles.len();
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
        spring,
    };
    let candles = candles(model, state, frame, window, cx);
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
    spring: Transition,
}

/// The tops and heights of a candle's wick, body and volume.
fn shape(model: &Model, candle: &Candle, frame: Frame) -> [f32; 6] {
    let y = |price: f64| model.scale.y(price, frame.price_height);
    let wick = y(candle.high);
    let volume = (candle.volume / model.scale.volume_max) as f32 * frame.height * VOLUME_SHARE;
    let volume = volume.max(0.5);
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
    let entered = state.read(cx).entered;
    let active = model.active();
    let mut arrived = false;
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
    for (index, candle) in model.candles.iter().enumerate() {
        let target = if active.is_some_and(|active| active != index) {
            0.45
        } else {
            1.
        };
        let delay = if still || entered {
            0.
        } else {
            (index as f32 * 0.012).min(0.6)
        };
        let color: Hsla = if candle.close >= candle.open {
            palette::EMERALD_500.into()
        } else {
            palette::ROSE_500.into()
        };
        window.with_id(candle.id.clone(), |window| {
            let initial = if still { target } else { 0. };
            let fade = Transition::tween(0.3, Ease::OUT).delay(delay);
            let opacity = animated_from("opacity", initial, target, fade, window, cx);
            arrived |= opacity == target;
            let mut shape = shape(model, candle, frame);
            for (name, value) in [
                "wick",
                "wick-height",
                "body",
                "body-height",
                "volume",
                "volume-height",
            ]
            .into_iter()
            .zip(&mut shape)
            {
                *value = animated(name, *value, frame.spring, window, cx);
            }
            let [wick, wick_height, body, body_height, volume, volume_height] = shape;
            let center = (index as f32 + 0.5) * frame.slot;
            let w = (frame.slot * 0.62).max(1.);
            let x = center - w / 2.;
            // One shape, so nothing shows through where the body covers the wick.
            let candle = [
                [center - 0.5, wick, 1., wick_height],
                [x, body, w, body_height],
            ];
            add(color.opacity(opacity), &candle);
            let bar = [[x, volume, w, volume_height]];
            add(color.opacity(opacity * 0.28), &bar);
        });
    }
    if arrived && !entered {
        state.update(cx, |state, _| state.entered = true);
    }
    paths
}

use super::{
    ColorPickerContext,
    convert::{Hsva, Rgba, hsva_to_rgba},
    surface::{Fill, Surface},
    thumb::{Rail, Step, Thumb, steps},
};
use crate::prelude::*;
use gpui::{CursorStyle, accesskit::Orientation};
use std::rc::Rc;

/// Half a thumb, so that it never leaves the rounded ends of the track.
const INSET: f32 = 9.;

macro_rules! slider {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        ///
        /// Drag it, or use the arrow, Page, Home and End keys. With Shift arrows go ten at a time.
        #[derive(IntoElement)]
        pub struct $name {
            context: ColorPickerContext,
            label: Option<SharedString>,
            style: StyleRefinement,
        }

        impl $name {
            /// `picker` is what the closure of [`ColorPicker::child`](super::ColorPicker::child) is
            /// given. The slider is as wide as its parent and 14px high.
            pub fn new(picker: &ColorPickerContext) -> Self {
                Self {
                    context: picker.clone(),
                    label: None,
                    style: StyleRefinement::default(),
                }
            }

            /// Names the slider for assistive technology.
            pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
                self.label = Some(label.into());
                self
            }
        }

        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.style
            }
        }
    };
}

slider!(
    /// Picks the hue.
    ColorPickerHue
);
slider!(
    /// Picks the opacity. Renders nothing if the picker's colors are always opaque.
    ColorPickerAlpha
);

impl RenderOnce for ColorPickerHue {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let hsva = self.context.hsva();
        let labels = &self.context.0.labels;
        let hue = hsva_to_rgba(Hsva {
            s: 100.,
            v: 100.,
            a: 1.,
            ..hsva
        });
        ChannelSlider {
            id: "hue",
            get: |hsva| hsva.h,
            max: 360.,
            set: |hsva, h| Hsva { h, ..hsva },
            label: self.label.unwrap_or(labels.hue.clone()),
            value_text: labels.hue_value.clone(),
            fill: Fill::Hue,
            track: hue,
            thumb: hue,
            style: self.style,
            context: self.context,
        }
        .render(window, cx)
    }
}

impl RenderOnce for ColorPickerAlpha {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if !self.context.alpha() {
            return gpui::Empty.into_any_element();
        }
        let rgba = self.context.rgba();
        let labels = &self.context.0.labels;
        ChannelSlider {
            id: "alpha",
            get: |hsva| hsva.a * 100.,
            max: 100.,
            set: |hsva, percent| Hsva {
                a: percent.round() / 100.,
                ..hsva
            },
            label: self.label.unwrap_or(labels.opacity.clone()),
            value_text: labels.opacity_value.clone(),
            fill: Fill::Ramp,
            track: Rgba { a: 1., ..rgba },
            thumb: rgba,
            style: self.style,
            context: self.context,
        }
        .render(window, cx)
        .into_any_element()
    }
}

struct ChannelSlider {
    id: &'static str,
    context: ColorPickerContext,
    get: fn(Hsva) -> f64,
    max: f64,
    set: fn(Hsva, f64) -> Hsva,
    label: SharedString,
    value_text: SharedString,
    fill: Fill,
    track: Rgba,
    thumb: Rgba,
    style: StyleRefinement,
}

impl ChannelSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            context,
            get,
            max,
            set,
            ..
        } = self;
        window.with_id(id, |window| {
            let value = get(context.hsva());
            let bounds = bounds_tracker("rail", window, cx);
            let rail = Rail::new(bounds, &context, window, cx);
            let thumb = Thumb {
                color: self.thumb,
                x: (value / max * 100.) as f32,
                y: None,
                dragging: rail.dragging,
                focus: rail.focus.clone(),
            };
            let value = value.round();
            let thumb = thumb
                .render(&context, window, cx)
                .aria_label(self.label)
                .aria_orientation(Orientation::Horizontal)
                .aria_min_numeric_value(0.)
                .aria_max_numeric_value(max)
                .aria_numeric_value(value)
                .aria_value(self.value_text.replace("{value}", &value.to_string()));
            let stepped = context.clone();
            let thumb = steps(thumb, &context, move |step, window, cx| {
                let hsva = stepped.latest(cx);
                let next = match step {
                    Step::Min => 0.,
                    Step::Max => max,
                    Step::X(by) | Step::Y(by) => (get(hsva).round() + by).clamp(0., max),
                };
                stepped.update(set(hsva, next), window, cx);
            });

            let mut track =
                div()
                    .id(id)
                    .relative()
                    .h_3p5()
                    .w_full()
                    .cursor(if context.disabled() {
                        CursorStyle::OperationNotAllowed
                    } else {
                        CursorStyle::PointingHand
                    });
            track.style().refine(&self.style);
            let track = track
                .child(Surface::new(self.fill, self.track, 1000.).cover())
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(px(INSET))
                        .right(px(INSET))
                        .child(rail.bounds.probe())
                        .child(thumb),
                );
            if !context.takes_input() {
                return track;
            }
            let pointed = context.clone();
            let on_point = Rc::new(move |[x, _]: [f64; 2], window: &mut Window, cx: &mut App| {
                pointed.update(set(pointed.latest(cx), x * max), window, cx);
            });
            rail.track(track, &context, on_point, window, cx)
        })
    }
}

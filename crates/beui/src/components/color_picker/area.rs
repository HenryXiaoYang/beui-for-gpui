use super::{
    ColorPickerContext,
    convert::{Hsva, Rgba, hsva_to_rgba},
    popover::grown_box,
    surface::{Fill, Surface},
    thumb::{Rail, Step, Thumb, steps},
};
use crate::{Transform, prelude::*, vector::drawing};
use gpui::CursorStyle;
use std::rc::Rc;

const RADIUS: f32 = 12.;

/// Picks saturation across and brightness up.
///
/// Drag it, or use the arrow, Page, Home and End keys. With Shift arrows go ten at a time.
#[derive(IntoElement)]
pub struct ColorPickerArea {
    context: ColorPickerContext,
    label: Option<SharedString>,
    /// It grows out of the trigger's chip.
    pub(super) morphs: bool,
    style: StyleRefinement,
}

impl ColorPickerArea {
    /// `picker` is what the closure of [`ColorPicker::child`](super::ColorPicker::child) is given.
    /// The area is as wide as its parent and 160px high.
    pub fn new(picker: &ColorPickerContext) -> Self {
        Self {
            context: picker.clone(),
            label: None,
            morphs: false,
            style: StyleRefinement::default(),
        }
    }

    /// Names the thumb for assistive technology.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl Styled for ColorPickerArea {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ColorPickerArea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        window.with_id("area", |window| {
            let context = self.context;
            let picker = &context.0;
            let (hsva, rgba) = (context.hsva(), context.rgba());
            let morphs = self.morphs && !motion::reduced_motion(cx);
            let rail = Rail::new(picker.area.clone(), &context, window, cx);

            let hue = hsva_to_rgba(Hsva {
                s: 100.,
                v: 100.,
                a: 1.,
                ..hsva
            });
            let mut surface = Surface::new(Fill::Area, hue, RADIUS);
            let mut shown = 1.;
            let mut thumb_shown = 1.;
            let mut stretch = Transform::IDENTITY;
            let chip = morphs.then(|| picker.chip.get(cx)).flatten();
            if morphs {
                // Coming from the chip, its color dissolves to reveal the spectrum behind it.
                let dissolve = Transition::tween(0.4, Ease::OUT).delay(0.06);
                let solid = animated_from("solid", 1., 0., dissolve, window, cx);
                surface.cover = rgba.unit();
                surface.cover[3] *= solid;
                let appear = Transition::tween(0.2, Ease::CSS_OUT).delay(0.22);
                thumb_shown = animated_from("thumb-shown", 0., 1., appear, window, cx);
                shown = picker.closing.map_or(1., |gone| motion::crossfade(gone).1);
                if let (Some(chip), Some(area)) = (chip, rail.bounds.get(cx)) {
                    let to = grown_box(chip, area, picker.morph);
                    let from = area.origin;
                    stretch = Transform::new()
                        .translate(f32::from(to.left() - from.x), f32::from(to.top() - from.y))
                        .scale_xy(
                            to.size.width / area.size.width,
                            to.size.height / area.size.height,
                        );
                }
            }
            surface.opacity = shown;
            let morph = picker.morph;
            let paint = drawing(move |bounds, window, _| {
                let to = chip.map_or(bounds, |chip| grown_box(chip, bounds, morph));
                surface.scale = [
                    to.size.width / bounds.size.width,
                    to.size.height / bounds.size.height,
                ];
                surface.paint(to, window);
            });

            let thumb = Thumb {
                color: Rgba { a: 1., ..rgba },
                x: hsva.s as f32,
                y: Some(100. - hsva.v as f32),
                dragging: rail.dragging,
                focus: rail.focus.clone(),
            };
            let (saturation, brightness) = (hsva.s.round(), hsva.v.round());
            let value = picker
                .labels
                .area_value
                .replace("{saturation}", &saturation.to_string())
                .replace("{brightness}", &brightness.to_string());
            let thumb = thumb
                .render(&context, window, cx)
                .aria_label(self.label.unwrap_or(picker.labels.area.clone()))
                .aria_min_numeric_value(0.)
                .aria_max_numeric_value(100.)
                .aria_numeric_value(saturation)
                .aria_value(value);
            let (role, disabled) = (picker.labels.area_role.to_string(), picker.disabled);
            let thumb = thumb.aria(move |node| {
                node.set_role_description(role);
                if disabled {
                    node.set_disabled();
                }
            });
            let stepped = context.clone();
            let thumb = steps(thumb, &context, move |step, window, cx| {
                let hsva = stepped.latest(cx);
                let next = match step {
                    Step::Min => Hsva { s: 0., ..hsva },
                    Step::Max => Hsva { s: 100., ..hsva },
                    Step::X(by) => Hsva {
                        s: hsva.s + by,
                        ..hsva
                    },
                    Step::Y(by) => Hsva {
                        v: hsva.v + by,
                        ..hsva
                    },
                };
                stepped.update(next, window, cx);
            });

            let mut area = div()
                .id("area")
                .relative()
                .h_40()
                .w_full()
                .cursor(if picker.disabled {
                    CursorStyle::OperationNotAllowed
                } else {
                    CursorStyle::Crosshair
                });
            area.style().refine(&self.style);
            let area = area.child(rail.bounds.probe()).child(paint.cover()).child(
                effect(div().cover().child(thumb))
                    .origin(0., 0.)
                    .transform(stretch)
                    .opacity(thumb_shown * shown),
            );
            if !context.takes_input() {
                return area;
            }
            let pointed = context.clone();
            let on_point = Rc::new(move |[x, y]: [f64; 2], window: &mut Window, cx: &mut App| {
                let next = Hsva {
                    s: x * 100.,
                    v: (1. - y) * 100.,
                    ..pointed.latest(cx)
                };
                pointed.update(next, window, cx);
            });
            rail.track(area, &context, on_point, window, cx)
        })
    }
}

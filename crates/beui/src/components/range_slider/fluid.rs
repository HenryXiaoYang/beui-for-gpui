use super::{
    glide,
    shapes::{self, shape},
    state::{Format, Options, slider, slider_options},
};
use crate::{prelude::*, vector::drawing};
use std::rc::Rc;

/// A slider without a thumb: the whole pill is the control. The fill glides to the new value
/// behind a round cap, and the text is inverted wherever the fill has covered it.
///
/// ```
/// # use beui::{range_slider::FluidSlider, prelude::*};
/// FluidSlider::new("brightness").label("Brightness").default_value(35.);
/// ```
#[derive(IntoElement)]
pub struct FluidSlider {
    id: ElementId,
    options: Options,
    label: Option<SharedString>,
    format: Format,
    style: StyleRefinement,
}

impl FluidSlider {
    /// `id` is unique among its siblings: the value is kept under it. It goes from 0 to 100 in
    /// steps of 1, and shows the value with a percent sign.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            options: Options::default(),
            label: None,
            format: Rc::new(|value| format!("{value}%").into()),
            style: StyleRefinement::default(),
        }
    }

    /// Text on the left, which also names the slider for assistive technology.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Formats the value on the right, which has a percent sign otherwise.
    pub fn format<S: Into<SharedString>>(mut self, format: impl Fn(f64) -> S + 'static) -> Self {
        self.format = Rc::new(move |value| format(value).into());
        self
    }
}

slider_options!(FluidSlider);

impl RenderOnce for FluidSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id.clone();
        let mut options = self.options;
        options
            .format_value_text
            .get_or_insert_with(|| self.format.clone());
        options.aria_label = options.aria_label.or_else(|| self.label.clone());
        window.with_id(id.clone(), |window| {
            let slider = slider(options, window, cx);
            let percent = glide(slider.percent, window, cx);
            let grown = slider.dragging && !motion::reduced_motion(cx);
            let grown = if grown { 1.03 } else { 1. };
            let grown = animated("grown", grown, motion::SPRING_PRESS, window, cx);

            let readout = (self.format)(slider.current);
            let row = |color| {
                div()
                    .cover()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_5()
                    .type_sm()
                    .medium()
                    .text_color(color)
                    .child(
                        div()
                            .min_w_0()
                            .children(self.label.clone().map(|label| text(label).truncate())),
                    )
                    .child(div().child(text(readout.clone()).tabular()))
            };
            let covered = drawing(move |bounds, window, _| {
                let [width, height] = [bounds.size.width, bounds.size.height].map(f32::from);
                let pill = shape(
                    0.,
                    0.,
                    f32::max(0., width * percent / 100.),
                    height,
                    theme.primary,
                );
                shapes::paint(bounds, &[pill], window);
            });
            let fill = effect(
                div()
                    .size_full()
                    .bg(theme.primary)
                    .child(row(theme.primary_foreground)),
            )
            .mask(covered.size_full());

            let bounds = bounds_tracker("bounds", window, cx);
            let mut track = div()
                .id(id)
                .relative()
                .h_12()
                .w_full()
                .overflow_hidden()
                .rounded_full()
                .bg(theme.muted)
                .child(bounds.probe())
                .child(row(theme.foreground))
                .child(div().cover().child(fill))
                .when(slider.focused, |this| {
                    let ring = ring(4., alpha(theme.foreground, 0.4)).inset();
                    this.child(box_shadow(px(9999.), [ring]))
                });
            track.style().refine(&self.style);
            let track = slider.track(track, bounds, grown, window, cx);
            // Clipped on its own, because an effect that clips and scales fades its edge twice.
            effect(effect(track).rounded(px(9999.)).clip())
                .transform(crate::Transform::new().scale(grown))
                .opacity(if slider.disabled { 0.5 } else { 1. })
        })
    }
}

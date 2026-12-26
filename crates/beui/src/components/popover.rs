//! Panels that open from a trigger.

mod control;
mod goo;
mod morph;

pub use control::PopoverHandle;
pub use morph::MorphPopover;

use crate::{
    Filter, Transform,
    modal::inert,
    overlay::{Align, Side, overlay},
    prelude::*,
    shared::menu::{Placed, floating},
    vector::{Placement, drawing},
};
use control::{Root, forward};
use goo::Shapes;
use gpui::{HoverListenerMode, Role};
use std::{cell::Cell, rc::Rc};

/// A panel that oozes out of its trigger through a liquid neck, which stretches and pinches off.
///
/// It stays on the side it is given, whatever room there is; [`MorphPopover`] looks for room. A
/// press outside and Escape close it, and focus that was in it goes back to the trigger.
///
/// `Styled` applies to the box around the content, which is as wide as the content up to 320px and
/// has 16px of padding.
///
/// ```
/// # use beui::{popover::Popover, prelude::*};
/// Popover::new("profile")
///     .aria_label("Profile")
///     .trigger(|popover, _, _| {
///         let button = popover.attach(div().id("open"));
///         button.aria_label("Edit profile").child(text("Edit profile"))
///     })
///     .w_72()
///     .content(|popover, _, _| {
///         let popover = popover.clone();
///         let close = move |_: &_, window: &mut _, cx: &mut _| popover.close(window, cx);
///         div().id("done").on_click(close).child(text("Done"))
///     });
/// ```
#[derive(IntoElement)]
pub struct Popover {
    root: Root,
    side: Side,
    align: Align,
    side_offset: Pixels,
    panel_radius: Pixels,
    goo_strength: f32,
    style: StyleRefinement,
}

impl Popover {
    /// Opens below the middle of its [`trigger`](Self::trigger) by click. `id` is unique among its
    /// siblings, and whether it is open is kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            root: Root::new(id.into()),
            side: Side::Bottom,
            align: Align::Center,
            side_offset: px(14.),
            panel_radius: px(16.),
            goo_strength: 8.,
            style: StyleRefinement::default(),
        }
    }

    /// Opens while the pointer rests on the trigger or the panel, and while the trigger has focus,
    /// instead of by click.
    pub fn open_on_hover(mut self, hover: bool) -> Self {
        self.root.hover = hover;
        self
    }

    /// The side of the trigger it comes out of: [`Side::Bottom`], which is the default, or
    /// [`Side::Top`].
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// How it lines up with the trigger, [`Align::Center`] by default.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// The gap between trigger and panel, which is how long the neck gets. 14px by default.
    pub fn side_offset(mut self, offset: impl Into<Pixels>) -> Self {
        self.side_offset = offset.into();
        self
    }

    /// The corner radius of the open panel. 16px by default.
    pub fn panel_radius(mut self, radius: impl Into<Pixels>) -> Self {
        self.panel_radius = radius.into();
        self
    }

    /// The blur that melts trigger and panel together, in pixels. More melts more. 8 by default.
    pub fn goo_strength(mut self, blur: f32) -> Self {
        self.goo_strength = blur;
        self
    }
}

forward!(Popover);

impl Styled for Popover {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Sharpens blurred shapes into solid ones, which leaves a neck where two were close. The color is
/// set rather than kept, since blurring has rounded it.
fn sharpen(color: Hsla) -> Filter {
    let color = gpui::Rgba::from(color);
    let solid = |value| [0., 0., 0., 0., value];
    Filter::ColorMatrix([
        solid(color.r),
        solid(color.g),
        solid(color.b),
        [0., 0., 0., 22., -10.],
    ])
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut root = self.root;
        window.with_id(root.id.clone(), |window| {
            let handle = root.handle(window, cx);
            let open = handle.open;
            let anchor = bounds_tracker("trigger", window, cx);
            let bounds = bounds_tracker("panel", window, cx);
            // The neck needs the effects renderer. Without it the panel only comes and goes.
            let fades = motion::reduced_motion(cx) || !beui_enhance::effects_available();
            let transition = match (fades, open) {
                (true, true) => Transition::tween(0.15, Ease::CSS_OUT),
                (true, false) => Transition::tween(0.12, Ease::CSS_OUT),
                (false, true) => Transition::spring_visual(0.3, 0.15),
                (false, false) => Transition::spring_visual(0.21, 0.15),
            };
            let target = if open { 1. } else { 0. };
            let progress = animated("progress", target, transition, window, cx);
            // A panel that fades has its full size from the start.
            let (progress, opacity) = if fades {
                (1., progress)
            } else {
                (progress, 1.)
            };
            let shows = open || (progress != 0. && opacity != 0.);
            let content = root.content.take().filter(|_| shows);
            let layer = content.map(|content| {
                let theme = *cx.theme();
                let mut panel = control::panel(cx)
                    .id("content")
                    .relative()
                    .role(Role::Dialog)
                    .when_some(root.label.take(), |this, label| this.aria_label(label))
                    .track_focus(&handle.panel(cx))
                    .max_w(px(320.).min(window.viewport_size().width * 0.92))
                    .p_4()
                    .text_color(theme.popover_foreground)
                    .occlude()
                    .when(root.hover, |this| {
                        let handle = handle.clone();
                        this.hover_listener_mode(HoverListenerMode::InputModalityIndependent)
                            .on_hover(move |over, window, cx| handle.hover(*over, window, cx))
                    })
                    .child(bounds.probe())
                    .child(content(&handle, window, cx));
                panel.style().refine(&self.style);

                // Known once the content has been measured, and then used to paint.
                let shapes = Rc::new(Cell::new(None::<Shapes>));
                let paint = |paint: fn(Shapes, f32, Placement, Hsla, &mut Window)| {
                    let (shapes, color) = (shapes.clone(), theme.popover);
                    drawing(move |bounds, window, _| {
                        if let Some(shapes) = shapes.get() {
                            let at = Placement::at(bounds.origin, 1.);
                            paint(shapes, progress, at, color, window);
                        }
                    })
                    .size_full()
                };
                let blob = paint(|shapes, progress, at, color, window| {
                    shapes.at(progress).path().fill(at, color, window);
                })
                .absolute()
                .inset_0();
                let body = if fades {
                    blob.into_any_element()
                } else {
                    let trigger = paint(|shapes, _, at, color, window| {
                        shapes.trigger.path().fill(at, color, window);
                    });
                    // The layer is above the page, so it leaves the trigger out to keep its label
                    // and its focus ring visible.
                    let around_trigger = paint(|shapes, _, at, color, window| {
                        shapes.around_trigger().fill(at, color, window);
                    });
                    effect(div().absolute().inset_0().child(trigger).child(blob))
                        .filter(Filter::Blur(self.goo_strength))
                        .filter(sharpen(theme.popover))
                        .mask(around_trigger)
                        .into_any_element()
                };
                let panel = if progress == 1. {
                    effect(panel).rounded(self.panel_radius).clip()
                } else {
                    effect(panel).mask(paint(|shapes, progress, at, color, window| {
                        shapes.at(progress).path().fill(at, color, window);
                    }))
                };

                let (trigger, (side, align)) = (anchor.clone(), (self.side, self.align));
                let (gap, radius) = (self.side_offset, self.panel_radius);
                let both = effect(inert(div().relative().child(body).child(panel), !open))
                    .opacity(opacity);
                let layer = overlay(
                    "layer",
                    floating(both, move |panel, _, cx| {
                        let trigger = trigger.get(cx)?;
                        let placed = Shapes::new(trigger.size, panel, side, align, gap, radius);
                        shapes.set(Some(placed));
                        Some(Placed {
                            at: trigger.origin - placed.trigger.origin(),
                            transform: Transform::new(),
                            origin: point(px(0.), px(0.)),
                            max_height: Pixels::MAX,
                        })
                    }),
                );
                handle.dismissible(layer, &anchor, &bounds)
            });
            root.render(handle, &anchor, layer, window, cx)
        })
    }
}

#[cfg(test)]
mod tests;

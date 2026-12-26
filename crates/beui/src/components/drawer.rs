//! Drawer.

use crate::modal::{cycle_focus, inert, trap_focus};
use crate::{
    Filter,
    overlay::{Dismiss, overlay},
    prelude::*,
};
use std::rc::Rc;

/// The edge of the window a drawer slides in from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawerSide {
    Left,
    #[default]
    Right,
}

type OnOpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// A panel that slides in from the side of the window, over a scrim that blurs the page.
///
/// It covers the window wherever it is rendered, and takes no space there. Render it while closed
/// too, so that it can slide out. Children stack in a column; style the drawer to pad the panel
/// or change its width. Focus moves into the panel as it opens, stays there, and returns as it
/// closes.
///
/// beUI also closes it with a swipe, but only by finger or pen, which GPUI doesn't tell from a
/// mouse.
///
/// ```
/// # use beui::{drawer::Drawer, prelude::*};
/// # fn render(open: gpui::Entity<bool>, cx: &App) -> impl IntoElement {
/// Drawer::new("settings")
///     .aria_label("Settings")
///     .open(*open.read(cx))
///     .on_open_change(move |value, _, cx| {
///         open.update(cx, |open, cx| {
///             *open = value;
///             cx.notify();
///         })
///     })
///     .p_6()
///     .child(text("Settings"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct Drawer {
    id: ElementId,
    open: bool,
    side: DrawerSide,
    dismissable: bool,
    aria_label: Option<SharedString>,
    close_label: SharedString,
    on_open_change: Option<OnOpenChange>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl Drawer {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: false,
            side: DrawerSide::default(),
            dismissable: true,
            aria_label: None,
            close_label: "Close".into(),
            on_open_change: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Called with `false` when a click on the scrim or Escape asks the drawer to close.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// The right one by default.
    pub fn side(mut self, side: DrawerSide) -> Self {
        self.side = side;
        self
    }

    /// Whether the scrim and Escape close the drawer, which they do by default.
    pub fn dismissable(mut self, dismissable: bool) -> Self {
        self.dismissable = dismissable;
        self
    }

    /// Names the panel for assistive technology.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Names the scrim for assistive technology. "Close" by default.
    pub fn close_label(mut self, label: impl Into<SharedString>) -> Self {
        self.close_label = label.into();
        self
    }
}

impl ParentElement for Drawer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Drawer {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

const SLIDE_IN: Transition = Transition::tween(0.45, Ease::DRAWER);
const SLIDE_OUT: Transition = Transition::tween(0.3, Ease::DRAWER);
const FADE_IN: Transition = Transition::tween(0.2, Ease::OUT);
const FADE_OUT: Transition = Transition::tween(0.15, Ease::OUT);
const SCRIM_IN: Transition = Transition::tween(0.25, Ease::OUT);
const SCRIM_OUT: Transition = Transition::tween(0.2, Ease::OUT);

impl RenderOnce for Drawer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let open = self.open;
        let id = self.id.clone();
        window
            .with_id(id.clone(), |window| {
                let focus = trap_focus(open, window, cx);
                let bounds = bounds_tracker("bounds", window, cx);
                let scrim = presence("scrim", open, SCRIM_IN, SCRIM_OUT, window, cx);
                let (enter, exit) = if reduce {
                    (FADE_IN, FADE_OUT)
                } else {
                    (SLIDE_IN, SLIDE_OUT)
                };
                let panel = presence("panel", open, enter, exit, window, cx)?;

                let dismiss = self.on_open_change.filter(|_| open && self.dismissable);
                let scrim = scrim.map(|scrim| {
                    let dismiss = dismiss.clone();
                    effect(
                        div()
                            .id("scrim")
                            .cover()
                            .bg(alpha(gpui::black(), 0.4))
                            .role(gpui::Role::Button)
                            .aria_label(self.close_label)
                            .when_some(dismiss, |this, dismiss| {
                                this.on_click(move |_, window, cx| dismiss(false, window, cx))
                            }),
                    )
                    .backdrop(Filter::Blur(8.))
                    .opacity(scrim.progress)
                });

                let view = window.viewport_size();
                // Until its first frame has measured it, the panel stays a whole window away.
                let width = bounds
                    .get(cx)
                    .map_or(view.width, |bounds| bounds.size.width + px(1.));
                let (offset, opacity) = if reduce {
                    (px(0.), panel.progress)
                } else {
                    (width * (panel.progress - 1.), 1.)
                };
                let radius = px(16.);
                let radii = match self.side {
                    DrawerSide::Left => gpui::Corners {
                        top_right: radius,
                        bottom_right: radius,
                        ..Default::default()
                    },
                    DrawerSide::Right => gpui::Corners {
                        top_left: radius,
                        bottom_left: radius,
                        ..Default::default()
                    },
                };
                let mut surface = div()
                    .id("panel")
                    .track_focus(&focus)
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .flex()
                    .flex_col()
                    .w_80()
                    .max_w(view.width * 0.85)
                    .bg(theme.background)
                    .border_color(theme.border)
                    .map(|this| match self.side {
                        DrawerSide::Left => this.left(offset).rounded_r(radius).border_r_1(),
                        DrawerSide::Right => this.right(offset).rounded_l(radius).border_l_1(),
                    })
                    .occlude()
                    .role(gpui::Role::Dialog)
                    .aria(|node| node.set_modal())
                    .when_some(self.aria_label, |this, label| this.aria_label(label))
                    .child(
                        box_shadow(
                            radii,
                            [shadow(0., 8., 24., -8., alpha(gpui::black(), 0.16))],
                        )
                        .border(1.),
                    )
                    .child(bounds.probe())
                    .children(self.children)
                    .when(open, |this| {
                        this.on_key_down(move |event, window, cx| {
                            cycle_focus(event, &focus, window, cx)
                        })
                    });
                surface.style().refine(&self.style);

                let layer = overlay(
                    id,
                    div()
                        .size_full()
                        .children(scrim)
                        .child(inert(effect(surface).opacity(opacity), !open)),
                );
                // Its panel tells layers under this one that a press in it is not outside of them.
                let layer = if open {
                    layer.modal().panel(&bounds)
                } else {
                    layer
                };
                Some(match dismiss {
                    Some(dismiss) => {
                        layer.on_dismiss(move |reason, window, cx| {
                            // The scrim takes care of presses, on release.
                            if reason == Dismiss::Escape {
                                dismiss(false, window, cx);
                            }
                        })
                    }
                    None => layer,
                })
            })
            .map_or_else(
                || gpui::Empty.into_any_element(),
                |layer| layer.into_any_element(),
            )
    }
}

#[cfg(test)]
mod tests;

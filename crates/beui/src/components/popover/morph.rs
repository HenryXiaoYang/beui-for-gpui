//! A popover that uncovers its panel from the corner by the trigger.

use super::{
    control::{self, PopoverHandle, Root, forward},
    goo::Shape,
};
use crate::{
    Filter, Transform,
    interaction::focus_visible,
    modal::inert,
    overlay::{Align, Side, overlay},
    prelude::*,
    shared::menu::{self, Placed, floating, focus_first, mounted},
    vector::{Placement, drawing},
};
use gpui::{Bounds, FocusHandle, Role, ScrollHandle};
use std::{cell::Cell, rc::Rc};

/// Without the slow tail of the springs other panels use, as the edge travels a long way.
fn enter() -> Transition {
    Transition::spring_for(0.26, 0.)
}
const EXIT: Transition = Transition::tween(0.2, Ease::OUT);
/// Kept free between the panel and the edges of the window.
const MARGIN: Pixels = px(12.);
/// How much of the panel is covered at first.
const COVERED: f32 = 0.92;

type OnOpenAutoFocus = Rc<dyn Fn(&mut Window, &mut App)>;
type MapAnchor = Box<dyn FnOnce(Bounds<Pixels>, &App) -> Bounds<Pixels>>;

/// A popover whose panel is uncovered from the corner nearest its trigger, and covered again as it
/// closes. Nothing in it is scaled or moves.
///
/// It goes to the other side of the trigger when there is more room, scrolls when there is too
/// little, and stays inside the window. A press outside and Escape close it. Opened with the
/// keyboard it takes the focus, which goes back to the trigger as it closes.
///
/// `Styled` applies to the panel, which has no padding of its own.
///
/// ```
/// # use beui::{popover::MorphPopover, prelude::*};
/// # let rename = |_: &mut Window, _: &mut App| {};
/// MorphPopover::new("options")
///     .trigger(|popover, _, _| popover.attach(div().id("open")).child(text("Options")))
///     .w_48()
///     .p_2()
///     .content(move |popover, _, _| {
///         let popover = popover.clone();
///         div().id("rename").tab_index(0).child(text("Rename")).on_click(move |_, window, cx| {
///             rename(window, cx);
///             popover.close(window, cx);
///         })
///     });
/// ```
#[derive(IntoElement)]
pub struct MorphPopover {
    root: Root,
    side: Side,
    align: Align,
    side_offset: Pixels,
    radius: Pixels,
    shadow: bool,
    on_open_auto_focus: Option<OnOpenAutoFocus>,
    initial_focus: Option<FocusHandle>,
    map_anchor: Option<MapAnchor>,
    style: StyleRefinement,
}

impl MorphPopover {
    /// Opens below its [`trigger`](Self::trigger) by click, in line with its right edge. `id` is
    /// unique among its siblings, and whether it is open is kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            root: Root::new(id.into()),
            side: Side::Bottom,
            align: Align::End,
            side_offset: px(8.),
            radius: px(16.),
            shadow: true,
            on_open_auto_focus: None,
            initial_focus: None,
            map_anchor: None,
            style: StyleRefinement::default(),
        }
    }

    /// The side it prefers: [`Side::Bottom`], which is the default, or [`Side::Top`].
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// The edge of the trigger it lines up with, [`Align::End`] by default. It opens from both
    /// sides at once with [`Align::Center`].
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// The gap between trigger and panel. 8px by default.
    pub fn side_offset(mut self, offset: impl Into<Pixels>) -> Self {
        self.side_offset = offset.into();
        self
    }

    /// The panel's corner radius. 16px by default.
    pub fn radius(mut self, radius: impl Into<Pixels>) -> Self {
        self.radius = radius.into();
        self
    }

    /// Whether the panel has a shadow. It does by default.
    pub fn shadow(mut self, shadow: bool) -> Self {
        self.shadow = shadow;
        self
    }

    /// Called each time it has opened, once its content can take the focus. With this it moves no
    /// focus on its own.
    pub fn on_open_auto_focus(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_open_auto_focus = Some(Rc::new(handler));
        self
    }

    /// What takes the focus when it is opened with the keyboard, instead of the first thing in it
    /// that Tab reaches.
    pub fn initial_focus(mut self, focus: &FocusHandle) -> Self {
        self.initial_focus = Some(focus.clone());
        self
    }

    /// Changes the box the panel is placed by, which is the trigger's. It is called after the
    /// trigger has been laid out, in the same frame. For triggers that animate their own layout:
    /// beUI measures those where they still are drawn.
    // Only some components use it.
    #[cfg_attr(not(feature = "all"), allow(dead_code))]
    pub(crate) fn map_anchor(
        mut self,
        map: impl FnOnce(Bounds<Pixels>, &App) -> Bounds<Pixels> + 'static,
    ) -> Self {
        self.map_anchor = Some(Box::new(map));
        self
    }
}

forward!(MorphPopover);

impl Styled for MorphPopover {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What is uncovered of a panel when `progress` of the way is done.
fn uncovered(panel: Shape, side: Side, align: Align, progress: f32) -> Shape {
    let shown = 1. - COVERED * (1. - progress);
    let Shape { w, h, r, .. } = panel;
    let (width, height) = (w * shown, h * shown);
    let x = match align {
        Align::Start => 0.,
        Align::Center => (w - width) / 2.,
        Align::End => w - width,
    };
    let y = if side == Side::Top { h - height } else { 0. };
    Shape {
        x,
        y,
        w: width,
        h: height,
        r,
    }
}

impl MorphPopover {
    /// Gives the focus to something in the panel once the panel is on screen.
    fn answer(
        &self,
        opened: usize,
        handle: &PopoverHandle,
        focus: FocusHandle,
        window: &mut Window,
        cx: &mut App,
    ) {
        let answered = window.use_keyed_state("answered", cx, |_, _| 0);
        if !handle.open || *answered.read(cx) == opened {
            return;
        }
        answered.update(cx, |answered, _| *answered = opened);
        let by_key = handle.takes_focus(cx);
        if let Some(custom) = self.on_open_auto_focus.clone() {
            window.defer(cx, move |window, cx| custom(window, cx));
        } else if by_key {
            let initial = self.initial_focus.clone();
            window.defer(cx, move |window, cx| match initial {
                Some(initial) => initial.focus(window, cx),
                None => focus_first(&focus, window, cx),
            });
        }
    }

    fn panel(
        &mut self,
        content: AnyElement,
        focus: &FocusHandle,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::Stateful<gpui::Div> {
        let theme = *cx.theme();
        let scroll = window
            .use_keyed_state("scroll", cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        let ringed = focus_visible("ring", focus, window, cx);
        // The panel keeps its border still, so its padding belongs to what scrolls.
        let padding = std::mem::take(&mut self.style.padding);
        let mut content = div()
            .id("scroll")
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .child(content);
        content.style().padding.refine(&padding);
        // Content reaches the rounded corners only when it scrolls or has no padding.
        let content = effect(content)
            .rounded((self.radius - px(1.)).max(px(0.)))
            .clip();
        let mut panel = control::panel(cx)
            .id("panel")
            .relative()
            .flex()
            .flex_col()
            .max_h_full()
            .rounded(self.radius)
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .role(Role::Dialog)
            .when_some(self.root.label.take(), |this, label| this.aria_label(label))
            .track_focus(focus)
            .occlude()
            .child(content)
            .when(ringed, |this| {
                let ring = ring(2., theme.ring).inset();
                this.child(box_shadow(self.radius, [ring]).border(1.))
            });
        panel.style().refine(&self.style);
        panel
    }
}

impl RenderOnce for MorphPopover {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        window.with_id(self.root.id.clone(), |window| {
            let handle = self.root.handle(window, cx);
            let anchor = bounds_tracker("trigger", window, cx);
            let bounds = bounds_tracker("panel", window, cx);
            let content = self.root.content.take();
            let (state, mount) = mounted(handle.open, window, cx);
            let layer = content.filter(|_| mount.shown).and_then(|content| {
                window.with_id(("stay", mount.stay), |window| {
                    let reduce = motion::reduced_motion(cx);
                    let transition = match (reduce, handle.open) {
                        (true, _) => Transition::tween(0.12, Ease::CSS_OUT),
                        (false, true) => enter(),
                        (false, false) => EXIT,
                    };
                    let target = if handle.open { 1. } else { 0. };
                    let progress = animated_from("progress", 0., target, transition, window, cx);
                    if !handle.open && progress == 0. {
                        state.update(cx, |mount, _| mount.shown = false);
                        return None;
                    }
                    let focus = handle.panel(cx);
                    self.answer(mount.opened, &handle, focus.clone(), window, cx);
                    let content = content(&handle, window, cx);
                    let panel = self.panel(content, &focus, window, cx).child(
                        // Positioned children sit inside the border, which is part of the panel.
                        div().absolute().inset(px(-1.)).child(bounds.probe()),
                    );

                    let held = window
                        .use_keyed_state("placement", cx, |_, _| None::<(menu::Placement, bool)>);
                    let (side, align, radius) = (self.side, self.align, self.radius);
                    // The side it goes to is only known once the panel has been measured.
                    let went = Rc::new(Cell::new(side));
                    let panel = if reduce || progress == 1. {
                        effect(panel)
                    } else {
                        let went = went.clone();
                        let mask = drawing(move |bounds, window, _| {
                            let panel = Shape::of(bounds.size, radius);
                            let shape = uncovered(panel, went.get(), align, progress);
                            let at = Placement::at(bounds.origin, 1.);
                            shape.path().fill(at, gpui::black(), window);
                        });
                        effect(panel).mask(mask.size_full())
                    };
                    let opacity = if reduce { progress } else { progress / 0.15 };
                    let open = handle.open;
                    // What isn't painted at all can't take the focus.
                    let opacity = opacity.max(0.001);
                    let panel = effect(inert(panel, !open)).opacity(opacity);
                    let panel = if self.shadow {
                        panel.filter(Filter::DropShadow {
                            x: 0.,
                            y: 10.,
                            blur: 18.,
                            color: gpui::black().opacity(0.14),
                        })
                    } else {
                        panel
                    };
                    let gap = self.side_offset;
                    let trigger = anchor.clone();
                    let map_anchor = self.map_anchor.take();
                    let layer = floating(panel, move |size, window, cx| {
                        // A panel on its way out stays where it was as it began to close.
                        let placed = match (*held.read(cx), trigger.get(cx)) {
                            (Some((held, false)), _) if !open => held,
                            (_, Some(anchor)) => {
                                let view = window.viewport_size();
                                let anchor = match map_anchor {
                                    Some(map) => map(anchor, cx),
                                    None => anchor,
                                };
                                menu::place(anchor, size, side, align, gap, MARGIN, view)
                            }
                            _ => return None,
                        };
                        held.update(cx, |held, _| *held = Some((placed, open)));
                        went.set(placed.side);
                        Some(Placed {
                            at: placed.at,
                            transform: Transform::new(),
                            origin: placed.origin,
                            max_height: placed.max_height,
                        })
                    });
                    let layer = overlay("layer", layer);
                    Some(handle.dismissible(layer, &anchor, &bounds))
                })
            });
            self.root.render(handle, &anchor, layer, window, cx)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_uncovered_from_the_corner_by_the_trigger() {
        let panel = Shape::of(size(px(200.), px(100.)), px(16.));
        let at = |side, align, progress| {
            let Shape { x, y, w, h, .. } = uncovered(panel, side, align, progress);
            [x, y, w, h].map(|v| (v * 10.).round() / 10.)
        };
        assert_eq!(at(Side::Bottom, Align::Start, 0.), [0., 0., 16., 8.]);
        assert_eq!(at(Side::Top, Align::End, 0.), [184., 92., 16., 8.]);
        assert_eq!(at(Side::Bottom, Align::Center, 0.), [92., 0., 16., 8.]);
        assert_eq!(at(Side::Top, Align::End, 1.), [0., 0., 200., 100.]);
    }
}

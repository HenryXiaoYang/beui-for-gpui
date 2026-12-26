//! Bottom sheet.

use crate::modal::{OnOpenChange, Part, cycle_focus, inert, part, trap_focus};
use crate::{
    Filter,
    interaction::{DragEvent, DragPhase, draggable},
    overlay::{Dismiss, overlay},
    prelude::*,
};
use gpui::CursorStyle;
use std::rc::Rc;

/// How tall a sheet is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SnapPoint {
    /// A share of the window's height, from 0 to 1.
    Fraction(f32),
    /// As tall as its content, up to 92% of the window.
    Auto,
}

impl From<f32> for SnapPoint {
    fn from(fraction: f32) -> Self {
        Self::Fraction(fraction)
    }
}

pub use crate::modal::ModalHandle;

/// A sheet that slides up from the bottom of the window, over a scrim that blurs the page.
///
/// Dragging its handle, or flinging it, moves it between its snap points and dismisses it below
/// the lowest. It covers the window wherever it is rendered, and only its trigger takes space
/// there. Children scroll under the title. Focus moves into the sheet as it opens, stays there,
/// and returns as it closes.
///
/// To keep whether it is open yourself, pass [`open`](Self::open), also while that is `false`, so
/// that it can slide out.
///
/// ```
/// # use beui::{bottom_sheet::BottomSheet, prelude::*};
/// # use beui::button::Button;
/// BottomSheet::new("actions")
///     .title("Quick actions")
///     .snap_points([0.4, 0.85])
///     .trigger(|sheet, _, _| {
///         let sheet = sheet.clone();
///         Button::new("open")
///             .label("Actions")
///             .on_click(move |_, window, cx| sheet.toggle(window, cx))
///     })
///     .child(text("Share"));
/// ```
#[derive(IntoElement)]
pub struct BottomSheet {
    id: ElementId,
    open: Option<bool>,
    default_open: bool,
    snap_points: Vec<SnapPoint>,
    default_snap: usize,
    dismiss_threshold: f32,
    title: Option<SharedString>,
    description: Option<SharedString>,
    aria_label: SharedString,
    close_label: SharedString,
    on_open_change: Option<OnOpenChange>,
    trigger: Option<Part>,
    content: Option<Part>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl BottomSheet {
    /// Starts closed and without a title. `id` must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: None,
            default_open: false,
            snap_points: vec![SnapPoint::Fraction(0.5), SnapPoint::Fraction(0.92)],
            default_snap: 0,
            dismiss_threshold: 120.,
            title: None,
            description: None,
            aria_label: "Bottom sheet".into(),
            close_label: "Close bottom sheet".into(),
            on_open_change: None,
            trigger: None,
            content: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Makes it controlled: it shows exactly while this is `true`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether it is open at first.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Called with the new state when it opens or closes, or asks to when controlled.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// What opens it, which stays in the page. One that the app opens needs none.
    pub fn trigger<E: IntoElement>(
        mut self,
        trigger: impl FnOnce(&ModalHandle, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.trigger = Some(part(trigger));
        self
    }

    /// Something in it that can close it, after the children. Only built while it shows.
    pub fn content<E: IntoElement>(
        mut self,
        content: impl FnOnce(&ModalHandle, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Some(part(content));
        self
    }

    /// The heights the sheet can rest at, from low to high. Half and 92% of the window by default.
    pub fn snap_points<P: Into<SnapPoint>>(mut self, points: impl IntoIterator<Item = P>) -> Self {
        self.snap_points = points.into_iter().map(Into::into).collect();
        self
    }

    /// Which snap point the sheet opens at. The first by default.
    pub fn default_snap(mut self, index: usize) -> Self {
        self.default_snap = index;
        self
    }

    /// How many pixels down a drag has to go to dismiss the sheet. 120 by default.
    pub fn dismiss_threshold(mut self, distance: impl Into<Pixels>) -> Self {
        self.dismiss_threshold = f32::from(distance.into());
        self
    }

    /// Heading at the top of the sheet, also its accessible name.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Text under the title, also the sheet's accessible description.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Names a sheet that has no title. "Bottom sheet" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = label.into();
        self
    }

    /// Names the scrim for assistive technology. "Close bottom sheet" by default.
    pub fn close_label(mut self, label: impl Into<SharedString>) -> Self {
        self.close_label = label.into();
        self
    }
}

impl ParentElement for BottomSheet {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for BottomSheet {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// One clean deceleration, for the sheet and the scrim alike.
const SLIDE: Transition = Transition::tween(0.5, Ease::DRAWER);
const FADE: Transition = Transition::tween(0.18, Ease::DRAWER);
/// A press becomes a drag after this many pixels.
const DRAG_START: f64 = 3.;

#[derive(Default)]
struct Sheet {
    open: bool,
    snap: usize,
    /// Where the sheet is below its resting place, as last rendered.
    y: f32,
    grab: Option<Grab>,
    /// It is on its way back from a drag, and not from being closed.
    rebounds: bool,
}

/// A press on the handle.
struct Grab {
    /// Where the sheet was.
    from: f32,
    dragging: bool,
}

/// Follows the pointer, but gives way only a little upwards and less than half downwards.
fn resist(y: f32) -> f32 {
    if y < 0. { y * 0.02 } else { y * 0.4 }
}

/// Where a drag that ends `offset` pixels lower at `velocity` leaves the sheet: at a snap point,
/// or dismissed.
fn release(snap: usize, last: usize, offset: f32, velocity: f32, threshold: f32) -> Option<usize> {
    if velocity > 600. || offset > threshold {
        let dismissed = snap == 0 || velocity >= 800. || offset >= threshold * 1.6;
        return (!dismissed).then(|| snap - 1);
    }
    let up = velocity < -500. || offset < -80.;
    Some(if up {
        (snap + 1).min(last)
    } else if offset > 80. {
        snap.saturating_sub(1)
    } else {
        snap
    })
}

impl RenderOnce for BottomSheet {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let on_open_change = self.on_open_change.take();
            let modal = ModalHandle::new(self.open, self.default_open, on_open_change, window, cx);
            let trigger = self.trigger.take();
            let trigger = trigger.map(|trigger| trigger(&modal, window, cx));
            let layer = self.layer(modal, window, cx);
            match trigger {
                Some(trigger) => div()
                    .id(id)
                    .flex_none()
                    .child(trigger)
                    .children(layer)
                    .into_any_element(),
                None => layer.unwrap_or_else(|| gpui::Empty.into_any_element()),
            }
        })
    }
}

impl BottomSheet {
    fn layer(
        mut self,
        modal: ModalHandle,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let open = modal.is_open();
        let id = self.id.clone();
        let focus = trap_focus(open, window, cx);
        let state = window.use_keyed_state("sheet", cx, |_, _| Sheet::default());
        let last = self.snap_points.len().saturating_sub(1);
        let default_snap = self.default_snap;
        let (snap, held, rebounds) = state.update(cx, |sheet, _| {
            if open && !sheet.open {
                sheet.snap = default_snap;
                sheet.rebounds = false;
            }
            if !open {
                sheet.grab = None;
            }
            sheet.open = open;
            (
                sheet.snap.min(last),
                sheet.grab.is_some().then_some(sheet.y),
                sheet.rebounds,
            )
        });
        let bounds = bounds_tracker("bounds", window, cx);
        let transition = if reduce { FADE } else { SLIDE };
        let scrim = presence("scrim", open, SLIDE, SLIDE, window, cx);
        let panel = presence("panel", open, transition, transition, window, cx);

        let view = window.viewport_size();
        let snap = self
            .snap_points
            .get(snap)
            .copied()
            .unwrap_or(SnapPoint::Auto);
        let height = match snap {
            SnapPoint::Fraction(fraction) => view.height * fraction,
            // Until its first frame has measured it, the sheet stays a whole window away.
            SnapPoint::Auto => bounds
                .get(cx)
                .map_or(view.height, |bounds| bounds.size.height + px(2.)),
        };
        // How much of its height the sheet is down, how many pixels more, and whether it is
        // closed, so that closing without going down still ends the rebound.
        let (target, transition) = match held {
            Some(y) => ([0., y, 0.], Transition::NONE),
            None if open && rebounds => ([0., 0., 0.], motion::SPRING_REBOUND),
            None if open => ([0., 0., 0.], transition),
            None if reduce => ([0., 0., 1.], transition),
            None if panel.is_some() => ([1., 0., 1.], transition),
            None => ([1., 0., 1.], Transition::NONE),
        };
        let from = [if reduce { 0. } else { 1. }, 0., 1.];
        let [share, dragged, _] = animated_from("y", from, target, transition, window, cx);
        let y = share * f32::from(height) + dragged;
        state.update(cx, |sheet, _| sheet.y = y);
        let panel = panel?;

        if let Some(content) = self.content.take() {
            let content = window.with_id("content", |window| content(&modal, window, cx));
            self.children.push(content);
        }
        let dismiss = Some(modal).filter(|modal| open && modal.closes());
        let scrim = scrim.map(|scrim| {
            let dismiss = dismiss.clone();
            effect(
                div()
                    .id("scrim")
                    .cover()
                    .bg(alpha(theme.background, 0.4))
                    .role(gpui::Role::Button)
                    .aria_label(self.close_label)
                    .when_some(dismiss, |this, dismiss| {
                        this.on_click(move |_, window, cx| dismiss.close(window, cx))
                    }),
            )
            .backdrop(Filter::Blur(8.))
            .opacity(scrim.progress)
        });

        let mut handle = div()
            .id("handle")
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .py_1()
            .cursor(if held.is_some() {
                CursorStyle::ClosedHand
            } else {
                CursorStyle::OpenHand
            })
            .child(
                div()
                    .h_1p5()
                    .w_10()
                    .rounded_full()
                    .bg(alpha(theme.muted_foreground, 0.4)),
            );
        if open {
            let (state, dismiss) = (state.clone(), dismiss.clone());
            let threshold = self.dismiss_threshold;
            handle = draggable("drag", handle, window, cx, move |event, window, cx| {
                let ended = state.update(cx, |sheet, cx| {
                    cx.notify();
                    sheet.drag(event)
                });
                if !ended {
                    return;
                }
                let (offset, velocity) = (event.offset.y.into(), event.velocity.y.into());
                let (state, dismiss) = (state.clone(), dismiss.clone());
                // As in `motion`, the sheet turns back first and learns where to a frame later.
                on_later_frame(motion::now(cx), window, move |window, cx| {
                    let snap = state.read(cx).snap.min(last);
                    match (release(snap, last, offset, velocity, threshold), dismiss) {
                        (Some(snap), _) => state.update(cx, |sheet, cx| {
                            sheet.snap = snap;
                            cx.notify();
                        }),
                        (None, Some(dismiss)) => dismiss.close(window, cx),
                        (None, None) => {}
                    }
                });
            });
        }
        let header = div()
            .flex()
            .flex_none()
            .flex_col()
            .items_center()
            .px_4()
            .pb_2()
            .pt_3()
            .child(handle)
            .when(self.title.is_some() || self.description.is_some(), |this| {
                this.child(
                    div()
                        .mt_2()
                        .w_full()
                        .when_some(self.title.clone(), |this, title| {
                            this.child(
                                div()
                                    .font_family(crate::font::DISPLAY)
                                    .type_base()
                                    .medium()
                                    .text_color(theme.foreground)
                                    .child(text(title)),
                            )
                        })
                        .when_some(self.description.clone(), |this, description| {
                            this.child(
                                div()
                                    .mt_0p5()
                                    .type_sm()
                                    .text_color(theme.muted_foreground)
                                    .child(text(description)),
                            )
                        }),
                )
            });

        let radius = px(16.);
        let radii = gpui::Corners {
            top_left: radius,
            top_right: radius,
            ..Default::default()
        };
        let mut surface = div()
            .id("panel")
            .track_focus(&focus)
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .max_w(px(672.))
            .map(|this| match snap {
                SnapPoint::Fraction(_) => this.h(height),
                SnapPoint::Auto => this.max_h(view.height * 0.92),
            })
            .rounded_t(radius)
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .occlude()
            .role(gpui::Role::Dialog)
            .aria(|node| node.set_modal())
            .aria_label(self.title.unwrap_or(self.aria_label))
            .when_some(self.description, |this, description| {
                this.aria_description(description)
            })
            .child(
                box_shadow(
                    radii,
                    [
                        shadow(0., 20., 25., -5., alpha(gpui::black(), 0.1)),
                        shadow(0., 8., 10., -6., alpha(gpui::black(), 0.1)),
                    ],
                )
                .border(1.),
            )
            .child(bounds.probe())
            .child(header)
            .child(
                div()
                    .id("content")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px_4()
                    .pb_6()
                    .children(self.children),
            )
            .when(open, |this| {
                this.on_key_down(move |event, window, cx| cycle_focus(event, &focus, window, cx))
            });
        surface.style().refine(&self.style);

        let opacity = if reduce { panel.progress } else { 1. };
        let layer = overlay(
            id,
            div().size_full().children(scrim).child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom(px(-y))
                    .flex()
                    .justify_center()
                    .child(inert(effect(surface).opacity(opacity), !open)),
            ),
        );
        // Its panel tells layers under this one that a press in it is not outside of them.
        let layer = if open {
            layer.modal().panel(&bounds)
        } else {
            layer
        };
        let layer = match dismiss {
            Some(dismiss) => {
                layer.on_dismiss(move |reason, window, cx| {
                    // The scrim takes care of presses, on release.
                    if reason == Dismiss::Escape {
                        dismiss.close(window, cx);
                    }
                })
            }
            None => layer,
        };
        Some(layer.into_any_element())
    }
}

impl Sheet {
    /// Returns whether this ends a drag, rather than a press that never became one.
    fn drag(&mut self, event: &DragEvent) -> bool {
        let y = self.y;
        let grab = self.grab.get_or_insert(Grab {
            from: y,
            dragging: false,
        });
        grab.dragging |= event.offset.magnitude() >= DRAG_START;
        if grab.dragging {
            self.y = resist(grab.from + f32::from(event.offset.y));
        }
        self.rebounds = true;
        event.phase == DragPhase::End && self.grab.take().is_some_and(|grab| grab.dragging)
    }
}

/// Runs `then` on the first frame after `since`. A frame can come without time having passed.
fn on_later_frame(
    since: f64,
    window: &mut Window,
    then: impl FnOnce(&mut Window, &mut App) + 'static,
) {
    window.on_next_frame(move |window, cx| {
        if motion::now(cx) > since {
            then(window, cx);
        } else {
            on_later_frame(since, window, then);
        }
    });
}

#[cfg(test)]
mod tests;

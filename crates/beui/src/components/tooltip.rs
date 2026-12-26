//! Tooltips.

mod elements;
mod geometry;
mod state;

use crate::{
    overlay::{Align, Dismiss, Side, overlay},
    prelude::*,
    vector::{Placement, Stroke, drawing},
};
use elements::{Floating, Tip, Trigger};
use geometry::{MARGIN, arrow_shape};
use gpui::{AbsoluteLength, Bounds, Element, GlobalElementId, InspectorElementId, LayoutId};
use state::{Settings, State, TIMING, Timing};
use std::{cell::Cell, panic::Location, rc::Rc, time::Duration};

/// How long beUI measures a tooltip before it fades in, found by comparing the frames after it.
const MEASURING: f32 = 0.008;
/// The same for one that is opened from outside, with an [`anchor`](Tooltip::anchor).
const MEASURING_ANCHORED: f32 = 0.016;

type OnOpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Shows a label by an element while the pointer rests on it, or while it has focus from the
/// keyboard. The element keeps its own place in the layout and all its handlers.
///
/// It stays while the pointer moves onto it, and leaves on Escape or a press anywhere, which also
/// do what they do without it. Nothing links the two for a screen reader: say the same in the
/// trigger's `aria_description`, or in its `aria_label` if it has no text.
///
/// ```
/// # use beui::{prelude::*, tooltip::Tooltip};
/// # let copy = div().child(lucide::COPY);
/// Tooltip::new("copy-tip").label("Copy").child(copy);
/// ```
#[derive(IntoElement)]
pub struct Tooltip {
    id: ElementId,
    child: Option<AnyElement>,
    content: Option<AnyElement>,
    side: Side,
    align: Align,
    side_offset: Option<Pixels>,
    arrow: bool,
    anchor: Option<Bounds<Pixels>>,
    anchor_point: Option<(f32, f32)>,
    follow_cursor: bool,
    delay: Option<Duration>,
    close_delay: Option<Duration>,
    disabled: bool,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OnOpenChange>,
    style: StyleRefinement,
}

impl Tooltip {
    /// A tooltip that shows nothing until it has a [`label`](Self::label) or
    /// [`content`](Self::content). `id` is unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            child: None,
            content: None,
            side: Side::Top,
            align: Align::Center,
            side_offset: None,
            arrow: false,
            anchor: None,
            anchor_point: None,
            follow_cursor: false,
            delay: None,
            close_delay: None,
            disabled: false,
            open: None,
            default_open: false,
            on_open_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// The element it describes.
    pub fn child(mut self, trigger: impl IntoElement) -> Self {
        self.child = Some(trigger.into_any_element());
        self
    }

    /// What it says. Nothing shows for an empty label; to hide one that is showing, prefer
    /// [`disabled`](Self::disabled), which lets it fade out.
    pub fn label(self, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        if label.is_empty() {
            return self;
        }
        self.content(text(label).id("label"))
    }

    /// Any content in place of a [`label`](Self::label).
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// The side it prefers, [`Side::Top`] by default. It goes to the opposite one when only that
    /// has room.
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// How it lines up with the trigger, [`Align::Center`] by default.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// The gap to the trigger: 8px by default, and 12px from a followed cursor.
    pub fn side_offset(mut self, offset: impl Into<Pixels>) -> Self {
        self.side_offset = Some(offset.into());
        self
    }

    /// Draws an arrow that points at the trigger.
    pub fn arrow(mut self, arrow: bool) -> Self {
        self.arrow = arrow;
        self
    }

    /// Shows it by this box, in window coordinates, instead of by a child. Nothing opens it then
    /// but [`open`](Self::open). For charts, whose marks aren't elements.
    pub fn anchor(mut self, bounds: Bounds<Pixels>) -> Self {
        self.anchor = Some(bounds);
        self
    }

    /// Points at one point of the trigger, as fractions of its width and height.
    pub fn anchor_point(mut self, x: f32, y: f32) -> Self {
        self.anchor_point = Some((x, y));
        self
    }

    /// Stays by the pointer while it is over the trigger. Opened by other means it uses the
    /// trigger, or its [`anchor_point`](Self::anchor_point).
    pub fn follow_cursor(mut self, follow_cursor: bool) -> Self {
        self.follow_cursor = follow_cursor;
        self
    }

    /// How long the pointer rests on the trigger before it shows: 120ms, or as the
    /// [`TooltipProvider`] says. Keyboard focus shows it at once.
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = Some(delay);
        self
    }

    /// How long it stays after the pointer has left: not at all, or as the [`TooltipProvider`]
    /// says.
    pub fn close_delay(mut self, delay: Duration) -> Self {
        self.close_delay = Some(delay);
        self
    }

    /// Never shows, for example while the text it repeats is visible.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Makes it controlled: it shows exactly while this is `true`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether it starts open when it isn't controlled.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Called when it opens or closes, or asks to when controlled.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

/// Styles the tooltip's surface.
impl Styled for Tooltip {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Tooltip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let timing = TIMING.get();
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let default_open = self.open.unwrap_or(self.default_open);
            let state = window.use_keyed_state("state", cx, |window, cx| {
                State::new(default_open, window, cx)
            });
            let hidden = self.disabled || self.content.is_none();
            let settings = Settings {
                timing: Timing {
                    delay: self.delay.unwrap_or(timing.delay),
                    close_delay: self.close_delay.unwrap_or(timing.close_delay),
                    skip_delay: timing.skip_delay,
                },
                hidden,
                controlled: self.open.is_some(),
                external: self.anchor.is_some(),
                follow_cursor: self.follow_cursor,
                on_open_change: self.on_open_change,
            };
            let (open, instant, placed) = state.update(cx, |state, cx| {
                state.sync(settings, self.open, window, cx);
                (state.open && !hidden, state.instant, state.placed)
            });
            let side = placed.map_or(self.side, |placed| placed.side);
            let measuring = match self.anchor {
                Some(_) => MEASURING_ANCHORED,
                None => MEASURING,
            };
            let (enter, exit) = match placed {
                _ if instant => (Transition::NONE, Transition::NONE),
                None => (TooltipSurface::ENTER.delay(measuring), TooltipSurface::EXIT),
                Some(_) => (TooltipSurface::ENTER, TooltipSurface::EXIT),
            };
            let presence = presence("presence", open, enter, exit, window, cx);
            let layer = presence.zip(self.content).map(|(presence, content)| {
                let tip = Rc::new(Cell::new(None));
                let bounds = bounds_tracker("surface", window, cx);
                let mut surface = TooltipSurface::new()
                    .progress(presence.progress)
                    .side(side)
                    .max_w(px(320.).min(window.viewport_size().width - MARGIN * 2.))
                    .child(content)
                    .child(div().absolute().inset(px(-1.)).child(bounds.probe()));
                surface.style.refine(&self.style);
                surface.tip = self.arrow.then(|| tip.clone());
                let floating = Floating {
                    state: state.clone(),
                    surface: surface.into_any_element(),
                    placement: (self.side, self.align),
                    side_offset: self.side_offset,
                    anchor_point: self.anchor_point,
                    open: presence.open,
                    follow_cursor: self.follow_cursor,
                    tip: self.arrow.then_some(tip),
                };
                let layer = overlay("layer", floating);
                let layer = if presence.open {
                    let state = state.clone();
                    // With a panel, a press on it isn't outside of what the trigger is in.
                    layer.panel(&bounds).on_dismiss(move |reason, window, cx| {
                        if reason == Dismiss::Escape {
                            state.update(cx, |state, cx| state.finish(true, window, cx));
                            // It is only a label, so what has the focus hears the key too. The
                            // layers below don't.
                            cx.propagate();
                        }
                    })
                } else {
                    layer
                };
                layer.into_any_element()
            });
            if layer.is_none() {
                state.update(cx, |state, _| state.gone());
            }
            Trigger {
                id,
                state,
                child: self.child,
                anchor: self.anchor,
                layer,
            }
        })
    }
}

/// The look of a tooltip, for one that is placed by other means, such as a chart's. [`Tooltip`]
/// does the placing itself.
///
/// ```
/// # use beui::{prelude::*, tooltip::TooltipSurface};
/// # fn readout(open: bool, window: &mut Window, cx: &mut App) -> Option<TooltipSurface> {
/// let (enter, exit) = (TooltipSurface::ENTER, TooltipSurface::EXIT);
/// presence("readout", open, enter, exit, window, cx).map(|presence| {
///     TooltipSurface::new()
///         .progress(presence.progress)
///         .child(text("42 visits"))
/// })
/// # }
/// ```
#[derive(IntoElement)]
pub struct TooltipSurface {
    progress: f32,
    side: Option<Side>,
    tip: Option<Rc<Cell<Option<Tip>>>>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl TooltipSurface {
    /// How a [`Tooltip`] appears, over 180ms, to give to [`presence`].
    pub const ENTER: Transition = Transition::tween(0.18, Ease::OUT);
    /// How a [`Tooltip`] leaves, over 120ms, to give to [`presence`].
    pub const EXIT: Transition = Transition::tween(0.12, Ease::OUT);

    /// An empty surface that has fully appeared. It stays where you put it.
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {
            progress: 1.,
            side: None,
            tip: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// How far it has appeared, from 0 to 1: [`presence`]'s progress.
    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = progress;
        self
    }

    /// The side of its anchor it is on, which it grows out of. From its centre by default.
    pub fn side(mut self, side: Side) -> Self {
        self.side = Some(side);
        self
    }
}

impl ParentElement for TooltipSurface {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for TooltipSurface {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for TooltipSurface {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let mut surface = div()
            .id("surface")
            .role(gpui::Role::Tooltip)
            // Half a line's height: one line reads as a pill, and taller content gets rounded
            // corners instead of round ends.
            .rounded(px(13.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .px_3()
            .py_1()
            // It is drawn apart from the elements around it, so it takes no type from them.
            .font_family(crate::font::SANS)
            .type_xs()
            .medium()
            .text_color(theme.foreground)
            .text_left()
            .whitespace_normal()
            .children(self.children);
        surface.style().refine(&self.style);
        let style = surface.style();
        let radius = style
            .corner_radii
            .top_left
            .unwrap_or(AbsoluteLength::Pixels(px(13.)))
            .to_pixels(window.rem_size());
        let background = style.background.as_ref().and_then(|fill| fill.color());
        let border = style.border_color.unwrap_or(theme.border);
        let arrow = self.tip.map(|tip| {
            drawing(move |bounds, window, _| {
                let Some(tip) = tip.get() else { return };
                let (fill, stroke) = arrow_shape(tip.side, tip.at, bounds.size, radius.into());
                let at = Placement::at(bounds.origin, 1.);
                // Half of the stroke is over the page, so it takes the color the border has over
                // the surface.
                let line = background
                    .and_then(|background| background.as_solid())
                    .filter(|background| background.a == 1.)
                    .map_or(border, |background| background.blend(border));
                if let Some(background) = background {
                    fill.fill(at, background, window);
                }
                stroke.stroke(Stroke::new(1.), at, line, window);
            })
            .cover()
        });
        let (x, y) = match self.side {
            None => (0.5, 0.5),
            Some(Side::Top) => (0.5, 1.),
            Some(Side::Bottom) => (0.5, 0.),
            Some(Side::Left) => (1., 0.5),
            Some(Side::Right) => (0., 0.5),
        };
        let from = if motion::reduced_motion(cx) { 1. } else { 0.97 };
        // The shadow and the arrow are siblings, because GPUI paints borders over children.
        effect(
            div()
                .relative()
                .child(box_shadow(
                    radius,
                    [shadow(0., 8., 24., -8., gpui::black().opacity(0.16))],
                ))
                .child(surface)
                .children(arrow),
        )
        .opacity(self.progress)
        .transform(crate::Transform::new().scale(from + (1. - from) * self.progress))
        .origin(x, y)
    }
}

/// Sets how long the tooltips inside its child wait. They work without one.
pub struct TooltipProvider {
    delay: Option<Duration>,
    close_delay: Option<Duration>,
    skip_delay: Option<Duration>,
    child: AnyElement,
}

impl TooltipProvider {
    /// Wraps one element with all the tooltips in it. What isn't set here comes from a provider
    /// further out, or is the default.
    pub fn new(child: impl IntoElement) -> Self {
        Self {
            delay: None,
            close_delay: None,
            skip_delay: None,
            child: child.into_any_element(),
        }
    }

    /// How long the pointer rests on a trigger before its tooltip shows. 120ms by default.
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = Some(delay);
        self
    }

    /// How long a tooltip stays after the pointer has left. Not at all by default.
    pub fn close_delay(mut self, delay: Duration) -> Self {
        self.close_delay = Some(delay);
        self
    }

    /// For this long after one tooltip has closed, others show at once. 300ms by default.
    pub fn skip_delay(mut self, delay: Duration) -> Self {
        self.skip_delay = Some(delay);
        self
    }

    fn within<R>(&mut self, run: impl FnOnce(&mut AnyElement) -> R) -> R {
        let outer = TIMING.get();
        TIMING.set(Timing {
            delay: self.delay.unwrap_or(outer.delay),
            close_delay: self.close_delay.unwrap_or(outer.close_delay),
            skip_delay: self.skip_delay.unwrap_or(outer.skip_delay),
        });
        let result = run(&mut self.child);
        TIMING.set(outer);
        result
    }
}

impl Element for TooltipProvider {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let layout = self.within(|child| child.request_layout(window, cx));
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        // Lists render their items here.
        self.within(|child| child.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

#[cfg(test)]
mod tests;

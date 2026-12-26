//! Morphing Modal.

mod morph;

use crate::{
    Filter, Transform,
    modal::{cycle_focus, inert, trap_focus},
    overlay::overlay,
    prelude::*,
};
use gpui::{AbsoluteLength, FocusHandle, KeyDownEvent};
use morph::morph;
use std::rc::Rc;

/// Where a modal rests in the window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ModalPlacement {
    /// Near the bottom edge, as on a phone.
    #[default]
    Bottom,
    Center,
}

type OnClose = Rc<dyn Fn(&mut Window, &mut App)>;
type Content = Rc<dyn Fn(&SharedString, &mut Window, &mut App) -> AnyElement>;

/// A dialog that changes its height to fit the view it shows, while one view fades into the next.
///
/// `content` builds the view of a given id. It also builds the views that are on their way out, so
/// it must not depend on which one is current. The modal covers the window wherever it is rendered
/// and takes no space there. Render it while closed too, so that it can fade out.
///
/// Focus goes to the first control of each view, stays inside, and returns as the modal closes.
/// Style the modal to change its panel.
///
/// ```
/// # use beui::{morphing_modal::MorphingModal, prelude::*};
/// # fn render(view: gpui::Entity<Option<SharedString>>, cx: &App) -> impl IntoElement {
/// MorphingModal::new("wallet", |view, _, _| match view.as_ref() {
///     "options" => text("Options").into_any_element(),
///     _ => text("Private key").into_any_element(),
/// })
/// .view_id(view.read(cx).clone())
/// .on_close(move |_, cx| {
///     view.update(cx, |view, cx| {
///         *view = None;
///         cx.notify();
///     })
/// })
/// # }
/// ```
#[derive(IntoElement)]
pub struct MorphingModal {
    id: ElementId,
    view: Option<SharedString>,
    content: Content,
    placement: ModalPlacement,
    aria_label: Option<SharedString>,
    close_label: SharedString,
    on_close: Option<OnClose>,
    style: StyleRefinement,
}

impl MorphingModal {
    pub fn new(
        id: impl Into<ElementId>,
        content: impl Fn(&SharedString, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            view: None,
            content: Rc::new(content),
            placement: ModalPlacement::default(),
            aria_label: None,
            close_label: "Close modal".into(),
            on_close: None,
            style: StyleRefinement::default(),
        }
    }

    /// Which view to show. The modal is closed while this is `None`, as it is by default.
    pub fn view_id(mut self, view: Option<impl Into<SharedString>>) -> Self {
        self.view = view.map(Into::into);
        self
    }

    /// Called when Escape or a click outside the panel asks the modal to close.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// The bottom by default.
    pub fn placement(mut self, placement: ModalPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Names the dialog for assistive technology, usually with the heading of the current view.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Names the area outside the panel for assistive technology. "Close modal" by default.
    pub fn close_label(mut self, label: impl Into<SharedString>) -> Self {
        self.close_label = label.into();
        self
    }
}

impl Styled for MorphingModal {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

const SCRIM_IN: Transition = Transition::tween(0.2, Ease::OUT);
const SCRIM_OUT: Transition = Transition::tween(0.15, Ease::OUT);
const PANEL_OUT: Transition = Transition::tween(0.18, Ease::OUT);
/// Without an effects renderer a layer at zero isn't painted, and its controls can't take focus.
const BARELY: f32 = 0.001;

struct Modal {
    /// The current view, or the last one while the panel leaves. `None` when that is done.
    view: Option<SharedString>,
    /// It has been open since the first render, which `AnimatePresence initial={false}` shows in
    /// place.
    initial: bool,
}

impl RenderOnce for MorphingModal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window
            .with_id(id, |window| self.layer(window, cx))
            .unwrap_or_else(|| gpui::Empty.into_any_element())
    }
}

impl MorphingModal {
    fn layer(self, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let open = self.view.is_some();
        let modal = window.use_keyed_state("modal", cx, |_, _| Modal {
            view: None,
            initial: open,
        });
        let (view, initial) = modal.update(cx, |modal, _| {
            modal.initial &= open;
            if open {
                modal.view = self.view.clone();
            }
            (modal.view.clone(), modal.initial)
        });
        let panel_focus = trap_focus(open, window, cx);
        let leaving = follow_view(self.view.clone(), &panel_focus, window, cx);
        let view = view?;

        let start = if initial { 1. } else { 0. };
        let shown = if open { 1. } else { 0. };
        let (enter, exit) = (motion::SPRING_PANEL, PANEL_OUT);
        let fade = if open { SCRIM_IN } else { SCRIM_OUT };
        let scrim = animated_from("scrim", start, shown, fade, window, cx);
        let away = match self.placement {
            _ if reduce => 0.,
            ModalPlacement::Bottom => 40.,
            ModalPlacement::Center => 20.,
        };
        let [small, smaller] = if reduce { [1., 1.] } else { [0.97, 0.98] };
        let mut moving = |id, hidden: f32, shown, gone| {
            let from = if initial { shown } else { hidden };
            let (to, transition) = if open { (shown, enter) } else { (gone, exit) };
            animated_from(id, from, to, transition, window, cx)
        };
        let opacity = moving("opacity", 0., 1., 0.);
        let y = moving("y", away, 0., away);
        let scale = moving("scale", small, 1., smaller);
        if !open && opacity == 0. {
            modal.update(cx, |modal, _| modal.view = None);
            return None;
        }

        let on_close = self.on_close.filter(|_| open);
        let scrim = effect(
            div()
                .id("scrim")
                .cover()
                .bg(alpha(theme.background, 0.05))
                .role(gpui::Role::Button)
                .aria_label(self.close_label)
                .when_some(on_close.clone(), |this, close| {
                    this.on_click(move |_, window, cx| close(window, cx))
                }),
        )
        .backdrop(Filter::Blur(10.))
        .backdrop(Filter::Saturate(1.4))
        .opacity(scrim);

        let views = self::views(&view, self.content, &leaving, reduce, window, cx);
        let border = |style: &StyleRefinement| style.border_widths.top;
        let mut panel = div()
            .id("panel")
            .track_focus(&panel_focus)
            .relative()
            .w_full()
            .max_w(px(384.))
            .border_1()
            .font_family(crate::font::SANS)
            .type_base()
            .text_color(theme.foreground)
            .occlude()
            .role(gpui::Role::Dialog)
            .when_some(self.aria_label, |this, label| this.aria_label(label));
        panel.style().refine(&self.style);
        let width = match border(panel.style()) {
            Some(AbsoluteLength::Pixels(width)) => width.into(),
            _ => 1.,
        };
        // The surface has the panel's looks, and the panel only its size.
        let style = self.style;
        panel = panel
            .bg(gpui::transparent_black())
            .border_color(gpui::transparent_black())
            .shadow(Vec::new());
        let panel = panel.child(div().p_5().children(views)).when(open, |this| {
            this.on_key_down(move |event, window, cx| {
                cycle_view(event, &panel_focus, &leaving, window, cx)
            })
        });
        let surface = move |size: gpui::Size<Pixels>, transform| {
            let mut surface = div()
                .relative()
                .rounded(px(16.))
                .border_1()
                .border_color(theme.border)
                .bg(theme.background);
            surface.style().refine(&style);
            let corner = |radius: Option<AbsoluteLength>| match radius {
                Some(AbsoluteLength::Pixels(radius)) => radius,
                Some(AbsoluteLength::Rems(rems)) => px(rems.0 * 16.),
                None => px(0.),
            };
            let radii = &surface.style().corner_radii;
            let radii = gpui::Corners {
                top_left: corner(radii.top_left),
                top_right: corner(radii.top_right),
                bottom_right: corner(radii.bottom_right),
                bottom_left: corner(radii.bottom_left),
            };
            let surface = surface
                .min_w_0()
                .min_h_0()
                .max_w(size.width)
                .max_h(size.height)
                .w(size.width)
                .h(size.height)
                .child(
                    box_shadow(
                        radii,
                        [shadow(0., 25., 50., -12., alpha(gpui::black(), 0.25))],
                    )
                    .border(width),
                );
            effect(surface).transform(transform).into_any_element()
        };
        let panel = morph("morph", enter, panel, surface, window, cx)
            .border(width)
            .apart((y, scale) != (0., 1.));
        let panel = effect(inert(panel, !open))
            .transform(Transform::new().translate(0., y).scale(scale))
            .opacity(opacity.max(BARELY));

        let layer = overlay(
            "layer",
            div().size_full().child(scrim).child(
                div()
                    .absolute()
                    .inset_4()
                    .flex()
                    .justify_center()
                    .map(|this| match self.placement {
                        ModalPlacement::Bottom => this.items_end().pb_4(),
                        ModalPlacement::Center => this.items_center(),
                    })
                    .child(panel),
            ),
        );
        let layer = if open { layer.modal() } else { layer };
        let layer = match on_close {
            Some(close) => layer.on_dismiss(move |_, window, cx| close(window, cx)),
            None => layer,
        };
        Some(layer.into_any_element())
    }
}

/// Moves focus to the first control of a view as it comes in, because the one that had it leaves.
/// Returns the handle for the views on their way out.
fn follow_view(
    view: Option<SharedString>,
    panel: &FocusHandle,
    window: &mut Window,
    cx: &mut App,
) -> FocusHandle {
    let state = window.use_keyed_state("view-focus", cx, |_, cx| (None, cx.focus_handle()));
    state.update(cx, |(shown, leaving), _| {
        if view.is_some() && *shown != view {
            let (panel, leaving) = (panel.clone(), leaving.clone());
            // After `trap_focus`, which doesn't know that some controls are leaving.
            window.on_next_frame(move |window, cx| {
                if window.focused(cx).is_none() || panel.contains_focused(window, cx) {
                    focus_view(&panel, &leaving, window, cx);
                }
            });
        }
        *shown = view;
        leaving.clone()
    })
}

fn focus_view(panel: &FocusHandle, leaving: &FocusHandle, window: &mut Window, cx: &mut App) {
    panel.focus(window, cx);
    window.focus_next(cx);
    let first = window.focused(cx);
    while leaving.contains_focused(window, cx) {
        window.focus_next(cx);
        if window.focused(cx) == first {
            return panel.focus(window, cx);
        }
    }
    if !panel.contains_focused(window, cx) {
        panel.focus(window, cx);
    }
}

/// `cycle_focus` past the controls of the views on their way out.
fn cycle_view(
    event: &KeyDownEvent,
    panel: &FocusHandle,
    leaving: &FocusHandle,
    window: &mut Window,
    cx: &mut App,
) {
    cycle_focus(event, panel, window, cx);
    let first = window.focused(cx);
    while event.keystroke.key == "tab" && leaving.contains_focused(window, cx) {
        cycle_focus(event, panel, window, cx);
        if window.focused(cx) == first {
            return panel.focus(window, cx);
        }
    }
}

/// The views that are still fading out, and the current one over them.
fn views(
    current: &SharedString,
    content: Content,
    leaving: &FocusHandle,
    reduce: bool,
    window: &mut Window,
    cx: &mut App,
) -> Vec<AnyElement> {
    let (enter, exit, away, blur) = if reduce {
        (0.18, 0.14, 0., 0.)
    } else {
        (0.24, 0.16, 8., 4.)
    };
    let (enter, exit) = (
        Transition::tween(enter, Ease::OUT),
        Transition::tween(exit, Ease::OUT),
    );
    let keys = std::slice::from_ref(current);
    let present = motion::presence_list("views", keys, enter, exit, window, cx);
    let (mut old, mut new) = (Vec::new(), Vec::new());
    for view in present {
        let open = view.presence.open;
        let id = ElementId::Name(format!("view-{}", view.key).into());
        let from = if view.initial {
            [1., 0., 0.]
        } else {
            [0., away, blur]
        };
        let (to, transition) = if open {
            ([1., 0., 0.], enter)
        } else {
            ([0., -away, blur], exit)
        };
        let shown = window.with_id(id.clone(), |window| {
            let [opacity, y, blur] = animated_from("move", from, to, transition, window, cx);
            let shown = div().id(id).child(content(&view.key, window, cx));
            // One that leaves takes no part in the layout.
            let shown = shown.when(!open, |this| this.absolute().top_0().left_0().right_0());
            effect(shown)
                .transform(Transform::new().translate(0., y))
                .opacity(opacity.max(BARELY))
                .blur(blur)
        });
        if open { &mut new } else { &mut old }.push(shown.into_any_element());
    }
    if !old.is_empty() {
        let old = div()
            .id("leaving")
            .track_focus(leaving)
            .absolute()
            .inset_5()
            .children(old);
        new.insert(0, inert(old, true).into_any_element());
    }
    new
}

#[cfg(test)]
mod tests;

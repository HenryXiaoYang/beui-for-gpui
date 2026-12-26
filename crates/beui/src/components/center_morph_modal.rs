//! A modal that unfolds from its middle.

use crate::{
    Filter, Transform,
    interaction::focus_visible,
    modal::{cycle_focus, inert, trap_focus},
    overlay::{Dismiss, Side, overlay},
    prelude::*,
    tooltip::Tooltip,
    vector::{Placement, SvgPath, drawing},
};
use gpui::{CursorStyle, Entity, Role};
use std::rc::Rc;

type OnOpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type Part = Box<dyn FnOnce(&ModalHandle, &mut Window, &mut App) -> AnyElement>;

/// Opens and closes a [`CenterMorphModal`], for its trigger and its content.
#[derive(Clone)]
pub struct ModalHandle {
    open: bool,
    /// Where the modal keeps whether it is open, unless the app does.
    state: Option<Entity<bool>>,
    on_open_change: Option<OnOpenChange>,
}

impl ModalHandle {
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Opens or closes it. A controlled modal asks the app to.
    pub fn set_open(&self, open: bool, window: &mut Window, cx: &mut App) {
        if let Some(state) = &self.state {
            state.update(cx, |state, cx| {
                *state = open;
                cx.notify();
            });
        }
        if let Some(on_open_change) = &self.on_open_change {
            on_open_change(open, window, cx);
        }
    }

    pub fn toggle(&self, window: &mut Window, cx: &mut App) {
        self.set_open(!self.open, window, cx);
    }

    pub fn close(&self, window: &mut Window, cx: &mut App) {
        self.set_open(false, window, cx);
    }
}

/// What a [`CenterMorphModal`] says, for translation.
#[derive(Clone, Debug, PartialEq)]
pub struct CenterMorphModalLabels {
    /// Names the close button, and shows in its tooltip.
    pub close: SharedString,
    /// Names the area around the modal, which closes it.
    pub dismiss: SharedString,
}

impl Default for CenterMorphModalLabels {
    fn default() -> Self {
        Self {
            close: "Close modal".into(),
            dismiss: "Dismiss modal".into(),
        }
    }
}

/// A modal whose surface unfolds from its middle towards every edge, and folds back the same way.
///
/// It is drawn where its trigger is, but opens over the whole window. Escape, a press outside and
/// its close button close it. Tab stays inside, and focus goes back to where it was.
///
/// ```
/// # use beui::{center_morph_modal::CenterMorphModal, prelude::*};
/// CenterMorphModal::new("rename")
///     .aria_label("Rename the project")
///     .trigger(|modal, _, _| {
///         let modal = modal.clone();
///         div()
///             .id("open")
///             .role(gpui::Role::Button)
///             .aria_label("Rename")
///             .child(text("Rename"))
///             .on_click(move |_, window, cx| modal.toggle(window, cx))
///     })
///     .content(|modal, _, _| {
///         let modal = modal.clone();
///         div().p_8().child(
///             div()
///                 .id("done")
///                 .role(gpui::Role::Button)
///                 .aria_label("Done")
///                 .child(text("Done"))
///                 .on_click(move |_, window, cx| modal.close(window, cx)),
///         )
///     });
/// ```
#[derive(IntoElement)]
pub struct CenterMorphModal {
    id: ElementId,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OnOpenChange>,
    trigger: Option<Part>,
    content: Option<Part>,
    aria_label: Option<SharedString>,
    aria_description: Option<SharedString>,
    dismissible: bool,
    show_close_button: bool,
    labels: CenterMorphModalLabels,
    style: StyleRefinement,
}

impl CenterMorphModal {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: None,
            default_open: false,
            on_open_change: None,
            trigger: None,
            content: None,
            aria_label: None,
            aria_description: None,
            dismissible: true,
            show_close_button: true,
            labels: CenterMorphModalLabels::default(),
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

    /// What opens it, which stays in the page. A modal that the app opens needs none.
    pub fn trigger<E: IntoElement>(
        mut self,
        trigger: impl FnOnce(&ModalHandle, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.trigger = Some(Box::new(|modal, window, cx| {
            trigger(modal, window, cx).into_any_element()
        }));
        self
    }

    /// What is in it. Only built while it shows.
    pub fn content<E: IntoElement>(
        mut self,
        content: impl FnOnce(&ModalHandle, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Some(Box::new(|modal, window, cx| {
            content(modal, window, cx).into_any_element()
        }));
        self
    }

    /// Names the modal for assistive technology.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Says more about it than its name.
    pub fn aria_description(mut self, description: impl Into<SharedString>) -> Self {
        self.aria_description = Some(description.into());
        self
    }

    /// Whether Escape and a press outside close it, as by default.
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// Whether there is a close button in the top right corner, as by default.
    pub fn show_close_button(mut self, show: bool) -> Self {
        self.show_close_button = show;
        self
    }

    /// Replaces all texts.
    pub fn labels(mut self, labels: CenterMorphModalLabels) -> Self {
        self.labels = labels;
        self
    }
}

/// Styles the panel.
impl Styled for CenterMorphModal {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

const RADIUS: f32 = 16.;
const EASE: Ease = Ease(0.2, 0., 0.2, 1.);
const UNFOLD: Transition = Transition::tween(0.43, EASE);
const FOLD: Transition = Transition::tween(0.3, EASE);
const SCRIM_IN: Transition = Transition::tween(0.28, Ease::OUT);
const SCRIM_OUT: Transition = Transition::tween(0.2, Ease::OUT);
const CLOSE_IN: Transition = Transition::tween(0.2, Ease::OUT).delay(0.16);
const CLOSE_OUT: Transition = Transition::tween(0.1, Ease::OUT);
/// The same when there should be less movement.
const REDUCED: Transition = Transition::tween(0.14, Ease::OUT);
const SCRIM_REDUCED: Transition = Transition::tween(0.1, Ease::OUT);
const CLOSE_REDUCED: Transition = Transition::tween(0.12, Ease::OUT);

impl RenderOnce for CenterMorphModal {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let default_open = self.default_open;
            let state = window.use_keyed_state("open", cx, |_, _| default_open);
            let modal = ModalHandle {
                open: self.open.unwrap_or(*state.read(cx)),
                state: self.open.is_none().then_some(state),
                on_open_change: self.on_open_change.take(),
            };
            let trigger = self.trigger.take();
            let trigger = trigger.map(|trigger| trigger(&modal, window, cx));
            let layer = self.layer(&modal, window, cx);
            div().id(id).flex_none().children(trigger).children(layer)
        })
    }
}

impl CenterMorphModal {
    fn layer(
        &mut self,
        modal: &ModalHandle,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let open = modal.open;
        let focus = trap_focus(open, window, cx);
        let panel_bounds = bounds_tracker("panel-bounds", window, cx);
        let (enter, exit) = match reduce {
            true => (SCRIM_REDUCED, SCRIM_REDUCED),
            false => (SCRIM_IN, SCRIM_OUT),
        };
        let scrim = presence("scrim", open, enter, exit, window, cx);
        let (enter, exit) = match reduce {
            true => (REDUCED, REDUCED),
            false => (UNFOLD, FOLD),
        };
        let shown = presence("panel", open, enter, exit, window, cx)?.progress;
        let (unfolded, opacity) = if reduce { (1., shown) } else { (shown, 1.) };

        let dismissible = open && self.dismissible;
        let scrim = scrim.map(|scrim| {
            let modal = modal.clone();
            let shade = div()
                .id("scrim")
                .cover()
                .bg(alpha(theme.background, 0.1))
                .role(Role::Button)
                .aria_label(self.labels.dismiss.clone())
                .map(|this| match dismissible {
                    true => this.on_click(move |_, window, cx| modal.close(window, cx)),
                    false => this.aria(|node| node.set_disabled()),
                });
            effect(shade)
                .backdrop(Filter::Blur(8.))
                .opacity(scrim.progress)
        });
        let content = self.content.take();
        let content = window.with_id("content", |window| {
            content.map(|content| content(modal, window, cx))
        });
        let close = self
            .show_close_button
            .then(|| close_button(modal, self.labels.close.clone(), window, cx));
        let keys = focus.clone();
        let mut panel = div()
            .id("panel")
            .track_focus(&focus)
            .relative()
            .w_full()
            .max_w(px(416.))
            .rounded(px(RADIUS))
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            // Presses stay off the scrim, and the wheel still scrolls a panel that is too tall.
            .block_mouse_except_scroll()
            .role(Role::Dialog)
            .aria(|node| node.set_modal())
            .when_some(self.aria_label.take(), |this, label| this.aria_label(label))
            .when_some(self.aria_description.take(), |this, description| {
                this.aria_description(description)
            })
            .when(open, |this| {
                this.on_key_down(move |event, window, cx| cycle_focus(event, &keys, window, cx))
            })
            .child(panel_bounds.probe())
            .children(content)
            .children(close);
        panel.style().refine(&self.style);
        let mut panel = effect(panel).opacity(opacity);
        if unfolded < 1. {
            panel = panel.mask(silhouette(unfolded));
        }

        let page = div()
            .size_full()
            .font_family(crate::font::SANS)
            .type_base()
            .text_color(theme.foreground)
            .children(scrim)
            .child(
                // The shadow is that of the silhouette, so it unfolds too.
                effect(
                    div()
                        .id("scroll")
                        .absolute()
                        .inset_4()
                        .overflow_y_scroll()
                        .child(
                            div()
                                .min_h_full()
                                .flex()
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .py_8()
                                .child(panel),
                        ),
                )
                .filter(Filter::DropShadow {
                    x: 0.,
                    y: 25.,
                    blur: 25.,
                    color: alpha(gpui::black(), 0.15),
                }),
            );
        let layer = overlay("layer", inert(page, !open));
        // Its panel tells layers under this one that a press in it is not outside of them.
        let layer = if open {
            layer.modal().panel(&panel_bounds)
        } else {
            layer
        };
        let layer = if dismissible {
            let modal = modal.clone();
            layer.on_dismiss(move |reason, window, cx| {
                // The scrim takes care of presses, on release.
                if reason == Dismiss::Escape {
                    modal.close(window, cx);
                }
            })
        } else {
            layer
        };
        Some(layer.into_any_element())
    }
}

/// What shows of the panel: from a dot in its middle, at 0, to all of it.
fn silhouette(unfolded: f32) -> impl IntoElement {
    drawing(move |bounds, window, _| {
        let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        let inset = 0.48 * (1. - unfolded);
        let (left, top) = (width * inset, height * inset);
        let (right, bottom) = (width - left, height - top);
        let r = RADIUS.min((right - left) / 2.).min((bottom - top) / 2.);
        SvgPath::builder()
            .move_to(left + r, top)
            .line_to(right - r, top)
            .arc_to(r, r, false, true, [right, top + r])
            .line_to(right, bottom - r)
            .arc_to(r, r, false, true, [right - r, bottom])
            .line_to(left + r, bottom)
            .arc_to(r, r, false, true, [left, bottom - r])
            .line_to(left, top + r)
            .arc_to(r, r, false, true, [left + r, top])
            .close()
            .build()
            .fill(Placement::at(bounds.origin, 1.), gpui::black(), window);
    })
    .size_full()
}

fn close_button(
    modal: &ModalHandle,
    label: SharedString,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let theme = *cx.theme();
    let reduce = motion::reduced_motion(cx);
    let open = modal.open;
    window.with_id("close", |window| {
        let pointer = pointer("pointer", window, cx);
        let (background, color) = match pointer.hovered {
            true => (alpha(theme.foreground, 0.08), theme.foreground),
            false => (alpha(theme.foreground, 0.05), theme.muted_foreground),
        };
        let background = animated("background", background, Transition::CSS, window, cx);
        let color = animated("color", color, Transition::CSS, window, cx);
        let (transition, shown) = match (open, reduce) {
            (true, false) => (CLOSE_IN, 1.),
            (true, true) => (CLOSE_REDUCED, 1.),
            (false, _) => (CLOSE_OUT, 0.),
        };
        let opacity = animated_from("opacity", 0., shown, transition, window, cx);
        // A press waits as long as the button did when it came in: `motion` gives both the same
        // transition.
        let scale = match (open, pointer.pressed) {
            _ if reduce => 1.,
            (false, _) => 0.88,
            (true, true) => 0.95,
            (true, false) => 1.,
        };
        let scale = animated_from("scale", 0.8, scale, transition, window, cx);
        let scale = if reduce { 1. } else { scale };
        let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
        let focus = focus.read(cx).clone().tab_index(0).tab_stop(true);
        let ringed = focus_visible("ring", &focus, window, cx);
        let modal = modal.clone();
        let button = div()
            .id("close")
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .size_8()
            .rounded_full()
            .bg(background)
            .text_color(color)
            .role(Role::Button)
            .aria_label(label.clone())
            .cursor(CursorStyle::PointingHand)
            .track_focus(&focus)
            .when(ringed, |this| {
                this.child(box_shadow(px(16.), [ring(2., theme.ring)]))
            })
            .child(lucide::X.size_4())
            .on_click(move |_, window, cx| modal.close(window, cx));
        let button = effect(pointer.track(button))
            .transform(Transform::new().scale(scale))
            .opacity(opacity);
        div().absolute().top_4().right_4().child(
            Tooltip::new("tip")
                .side(Side::Left)
                .label(label)
                .child(button),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Global, Modifiers, Render, TestAppContext, VisualTestContext};
    use std::time::Duration;

    #[derive(Default)]
    struct Log {
        /// Whether the app keeps it open, if it does.
        open: Option<bool>,
        fixed: bool,
        /// How tall the content is.
        tall: f32,
        changes: Vec<bool>,
        clicks: usize,
    }

    impl Global for Log {}

    struct Stage;

    fn button(id: &'static str, window: &mut Window, cx: &mut App) -> gpui::Stateful<gpui::Div> {
        let focus = window.use_keyed_state(id, cx, |_, cx| cx.focus_handle());
        let focus = focus.read(cx).clone().tab_index(0).tab_stop(true);
        div().id(id).track_focus(&focus).child(text(id))
    }

    impl Render for Stage {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let mut modal = CenterMorphModal::new("modal")
                .dismissible(!cx.global::<Log>().fixed)
                .on_open_change(|open, _, cx| cx.global_mut::<Log>().changes.push(open))
                .trigger(move |modal, window, cx| {
                    let modal = modal.clone();
                    button("open", window, cx)
                        .on_click(move |_, window, cx| modal.toggle(window, cx))
                })
                .content(move |_, window, cx| {
                    let inside = button("inside", window, cx).debug_selector(|| "inside".into());
                    let inside = inside.min_h(px(cx.global::<Log>().tall));
                    inside.on_click(|_, _, cx| cx.global_mut::<Log>().clicks += 1)
                });
            modal.open = cx.global::<Log>().open;
            crate::interaction::browser_focus(div().size_full().child(modal), window, cx)
        }
    }

    fn stage(log: Log, cx: &mut TestAppContext) -> &mut VisualTestContext {
        cx.update(|cx| {
            crate::init(cx);
            cx.set_global(log);
        });
        let (_, cx) = cx.add_window_view(|_, _| Stage);
        frames(cx, 2);
        cx
    }

    fn frames(cx: &mut VisualTestContext, count: usize) {
        for _ in 0..count {
            cx.executor().advance_clock(Duration::from_millis(16));
            cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
        }
    }

    fn press(key: &'static str, cx: &mut VisualTestContext) {
        cx.simulate_keystrokes(key);
        let keystroke = gpui::Keystroke::parse(key).unwrap();
        cx.simulate_event(gpui::KeyUpEvent { keystroke });
        frames(cx, 3);
    }

    fn log(cx: &mut VisualTestContext) -> (Vec<bool>, usize) {
        cx.update(|_, cx| {
            let log = cx.global_mut::<Log>();
            (
                std::mem::take(&mut log.changes),
                std::mem::take(&mut log.clicks),
            )
        })
    }

    #[gpui::test]
    fn the_keyboard_goes_in_and_back(cx: &mut TestAppContext) {
        in_and_back(false, cx);
    }

    #[gpui::test]
    fn the_keyboard_goes_in_and_back_without_movement(cx: &mut TestAppContext) {
        in_and_back(true, cx);
    }

    fn in_and_back(reduced: bool, cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_reduce_motion(reduced));
        let cx = stage(Log::default(), cx);
        press("tab", cx);
        press("enter", cx);
        // Focus is on the first control inside, and goes round by the close button.
        for key in ["enter", "tab", "tab", "enter"] {
            press(key, cx);
        }
        assert_eq!(log(cx), (vec![true], 2));
        press("escape", cx);
        // It is on its way out, and the trigger has the focus again.
        press("enter", cx);
        assert_eq!(log(cx), (vec![false, true], 0));
    }

    #[gpui::test]
    fn content_that_is_too_tall_scrolls(cx: &mut TestAppContext) {
        let log = Log {
            open: Some(true),
            tall: 3000.,
            ..Log::default()
        };
        let cx = stage(log, cx);
        frames(cx, 40);
        let top = |cx: &mut VisualTestContext| cx.debug_bounds("inside").unwrap().top();
        let before = top(cx);
        assert!(before > px(0.), "it starts at its top");
        let middle = cx.update(|window, _| window.viewport_size());
        cx.simulate_event(gpui::ScrollEvent {
            position: point(middle.width / 2., middle.height / 2.),
            delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-200.))),
            ..Default::default()
        });
        frames(cx, 2);
        assert_eq!(top(cx), before - px(200.));
    }

    #[gpui::test]
    fn a_press_outside_closes_it_unless_it_is_fixed(cx: &mut TestAppContext) {
        let outside = point(px(8.), px(300.));
        for (fixed, changes) in [(false, vec![false]), (true, vec![])] {
            let cx = stage(
                Log {
                    open: Some(true),
                    fixed,
                    ..Log::default()
                },
                cx,
            );
            frames(cx, 40);
            cx.simulate_click(outside, Modifiers::default());
            assert_eq!(log(cx).0, changes);
            press("escape", cx);
            assert_eq!(log(cx).0, changes, "a controlled one stays open");
        }
    }
}

//! A corner button that grows into a feedback form.

mod shell;
mod state;
#[cfg(test)]
mod tests;
mod views;

use crate::work::work;
use crate::{
    interaction::{BoundsTracker, focus_visible},
    laid_out::laid_out,
    modal::inert,
    overlay::overlay,
    prelude::*,
    shadow::browser_ring,
};
use gpui::{AvailableSpace, CursorStyle, Entity, Role, Task, accesskit::HasPopup};
use shell::Shell;
use state::{OnSubmit, Status, Widget};
use std::{fmt::Debug, rc::Rc};
use views::View;

/// What the user wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeedbackData {
    /// As typed. Never blank.
    pub message: SharedString,
}

/// The corner a [`FeedbackWidget`] sits in and grows from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum FeedbackPosition {
    #[default]
    BottomRight,
    BottomLeft,
}

/// The texts of a [`FeedbackWidget`], in English by default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeedbackLabels {
    /// Heads the form and names the button, the panel and the field for screen readers. "Help us
    /// improve" by default.
    pub title: SharedString,
    /// Shown in the empty field, "Share an idea or report a bug" by default.
    pub placeholder: SharedString,
    /// Name of the form's close button for screen readers, "Close" by default.
    pub close: SharedString,
    /// Text of the button that closes the form without sending, "Cancel" by default.
    pub cancel: SharedString,
    /// Text of the button that sends the message, "Submit" by default. It is disabled while the
    /// field is blank.
    pub submit: SharedString,
    /// Shown on the submit button until the task is done, "Sending" by default.
    pub sending: SharedString,
    /// Heads the thanks, "Thanks!" by default. They close by themselves after 1.6 seconds.
    pub sent_title: SharedString,
    /// Text under the heading of the thanks, "Your feedback helps us build something better." by
    /// default.
    pub sent_description: SharedString,
    /// Heads what shows when sending failed, "Something went wrong" by default.
    pub error_title: SharedString,
    /// Text under the heading of the error, "We couldn't send your feedback. Please try again." by
    /// default.
    pub error_description: SharedString,
    /// Text of the button that sends the same message again after an error, "Try again" by default.
    pub retry: SharedString,
}

impl Default for FeedbackLabels {
    fn default() -> Self {
        Self {
            title: "Help us improve".into(),
            placeholder: "Share an idea or report a bug".into(),
            close: "Close".into(),
            cancel: "Cancel".into(),
            submit: "Submit".into(),
            sending: "Sending".into(),
            sent_title: "Thanks!".into(),
            sent_description: "Your feedback helps us build something better.".into(),
            error_title: "Something went wrong".into(),
            error_description: "We couldn't send your feedback. Please try again.".into(),
            retry: "Try again".into(),
        }
    }
}

/// A round button in a corner of its positioned parent that grows into a form, sends what is
/// written there, and thanks or offers another try.
///
/// Escape and a press outside close it, except while it is sending.
///
/// ```
/// # use beui::{feedback_widget::FeedbackWidget, prelude::*};
/// div().relative().size_full().child(
///     FeedbackWidget::new("feedback").on_submit(|feedback, _, cx| {
///         cx.background_spawn(async move {
///             println!("{}", feedback.message);
///             Ok::<_, std::io::Error>(())
///         })
///     }),
/// );
/// ```
#[derive(IntoElement)]
pub struct FeedbackWidget {
    id: ElementId,
    on_submit: Option<OnSubmit>,
    position: FeedbackPosition,
    icon: Option<AnyElement>,
    title: Option<SharedString>,
    placeholder: Option<SharedString>,
    labels: FeedbackLabels,
    style: StyleRefinement,
}

impl FeedbackWidget {
    /// `id` is unique among its siblings: the message and what the widget shows are kept under it.
    /// It is placed absolutely, so its parent has to be `relative`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            on_submit: None,
            position: FeedbackPosition::default(),
            icon: None,
            title: None,
            placeholder: None,
            labels: FeedbackLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Sends the feedback. The form waits for the task, and an error keeps the message for another
    /// try. Without this the user is thanked, but nothing is sent.
    pub fn on_submit<E: Debug + 'static>(
        mut self,
        handler: impl Fn(FeedbackData, &mut Window, &mut App) -> Task<Result<(), E>> + 'static,
    ) -> Self {
        self.on_submit = Some(Rc::new(move |data, window, cx| {
            work(handler(data, window, cx))
        }));
        self
    }

    /// The corner of the parent it sits in, bottom right by default.
    pub fn position(mut self, position: FeedbackPosition) -> Self {
        self.position = position;
        self
    }

    /// Heads the form and names the button. Overrides the one in [`labels`](Self::labels).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Shows in the empty field. Overrides the one in [`labels`](Self::labels).
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// The icon of the button, 20 pixels in size. A speech bubble by default.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Replaces all texts. [`title`](Self::title) and [`placeholder`](Self::placeholder) win over
    /// the ones in here.
    pub fn labels(mut self, labels: FeedbackLabels) -> Self {
        self.labels = labels;
        self
    }
}

/// Styles the corner everything hangs on, which has no size. It is 16 pixels from the parent's.
impl Styled for FeedbackWidget {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

const TRIGGER: f32 = 48.;
/// The panel's padding and border.
const INSET: f32 = 9.;

/// It grows with a slight overshoot, and shrinks faster and calmer.
const GROW: Transition = Transition::tween(0.4, Ease(0.34, 1.25, 0.64, 1.));
const CALM: Ease = Ease(0.22, 1., 0.36, 1.);
const SHRINK: Transition = Transition::tween(0.28, CALM);
const FADE: Transition = Transition::tween(0.22, CALM);
const SLIDE: Transition = Transition::tween(0.4, CALM);
const SLIDE_BY: f32 = 40.;

impl RenderOnce for FeedbackWidget {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id, |window| self.render_in_scope(window, cx))
    }
}

impl FeedbackWidget {
    fn render_in_scope(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        if let Some(title) = self.title.take() {
            self.labels.title = title;
        }
        if let Some(placeholder) = self.placeholder.take() {
            self.labels.placeholder = placeholder;
        }
        let widget = window.use_keyed_state("widget", cx, Widget::new);
        let (status, current) = widget.update(cx, |widget, cx| {
            widget.sync(self.on_submit.take(), &self.labels.placeholder, cx);
            (widget.status, widget.view)
        });
        let open = status != Status::Idle;
        let reduce = motion::reduced_motion(cx);
        let or_none = |transition| if reduce { Transition::NONE } else { transition };

        // How far the panel has come in, and the button has gone.
        let target = if open { 1. } else { 0. };
        let fade = animated("fade", target, or_none(FADE), window, cx);
        let slide = animated("slide", target, or_none(SLIDE), window, cx);
        let panel_shows = open || slide > 0.;
        let right = self.position == FeedbackPosition::BottomRight;
        let side = if right { 1. } else { -1. };

        let width = (f32::from(window.viewport_size().width) * 0.86).min(320.);
        let inner = width - 2. * INSET;
        let mut views: Vec<(View, AnyElement, [f32; 3])> = Vec::new();
        let mut content = [inner, 0.];
        if panel_shows {
            views = window.with_id("views", |window| {
                self.views(&widget, current, status, reduce, window, cx)
            });
            for (view, mut element, look) in std::mem::take(&mut views) {
                let space = size(
                    AvailableSpace::Definite(px(inner)),
                    AvailableSpace::MaxContent,
                );
                // Its elements keep their state under the panel's id when they are drawn, too.
                let size =
                    window.with_id("panel", |window| element.layout_as_root(space, window, cx));
                if view == current {
                    content[1] = size.height.into();
                }
                views.push((view, laid_out(element, size).into_any_element(), look));
            }
        }

        let layout = if open {
            [width, content[1] + 2. * INSET]
        } else {
            [TRIGGER, TRIGGER]
        };
        let morph = or_none(if open { GROW } else { SHRINK });
        let radius = if open { 20. } else { 40. };
        let shell = Shell {
            layout,
            shown: animated("shell", layout, morph, window, cx).map(|side: f32| side.max(0.)),
            radius: animated("radius", radius, morph, window, cx).max(0.),
            right,
        };

        let trigger = (!open || slide < 1.).then(|| {
            let icon = self
                .icon
                .unwrap_or_else(|| lucide::MESSAGE_SQUARE.size_5().into_any_element());
            window.with_id("trigger", |window| {
                let press = pointer("pointer", window, cx);
                let pressed = press.pressed && !open && !reduce;
                let press_scale = if pressed { 0.92 } else { 1. };
                let press_scale = animated("press", press_scale, SLIDE, window, cx);
                let (scale, turn) = if reduce {
                    (1., 0.)
                } else {
                    (1. - 0.03 * slide, 45. * slide)
                };
                let icon = effect(div().flex_none().size_5().child(icon))
                    .transform(crate::Transform::new().rotate(turn).scale(scale));
                let focus = widget.read(cx).trigger_focus.clone();
                let ring = focus_visible("ring", &focus, window, cx);
                let mut button = div()
                    .id("trigger")
                    .relative()
                    .size(px(TRIGGER))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(theme.foreground)
                    .child(icon)
                    .when(ring, |this| this.child(browser_ring(px(0.), 0.)));
                if !open {
                    let widget = widget.clone();
                    button = press
                        .track(button)
                        .role(Role::Button)
                        .aria_label(self.labels.title.clone())
                        .aria(|node| node.set_has_popup(HasPopup::Dialog))
                        .track_focus(&focus)
                        .cursor(CursorStyle::PointingHand)
                        .on_click(move |_, window, cx| {
                            widget.update(cx, |widget, cx| widget.open(window, cx))
                        });
                }
                let (shift, blur) = if reduce {
                    (0., 0.)
                } else {
                    (-side * SLIDE_BY * slide, 2. * fade)
                };
                let button = effect(button).transform(crate::Transform::new().scale(press_scale));
                shell.stretched(button, shift).opacity(1. - fade).blur(blur)
            })
        });
        let trigger = trigger.map(|trigger| shell.at_trigger(trigger));

        let panel = panel_shows.then(|| {
            // It is new when it comes in, and glides from then on.
            let at = window.with_id("panel", |window| {
                animated("place", shell.content_place(), morph, window, cx)
            });
            let layers = views.into_iter().map(|(_, element, [opacity, y, blur])| {
                let view = effect(div().child(element))
                    .opacity(opacity)
                    .transform(crate::Transform::new().translate(0., y))
                    .blur(blur);
                div().absolute().left_0().top_0().child(view)
            });
            let layers = div()
                .id("panel")
                .track_focus(&widget.read(cx).panel_focus)
                .role(Role::Dialog)
                .aria_label(self.labels.title.clone())
                .size_full()
                .children(layers);
            let (scale, shift, blur) = if reduce {
                (1., 0., 0.)
            } else {
                let gone = 1. - slide;
                (1. - 0.03 * gone, side * SLIDE_BY * gone, 2. * (1. - fade))
            };
            let moved = shell
                .moved(layers, at, content, scale, shift)
                .opacity(fade)
                .blur(blur * shell.shrink());
            shell.place(at, content).child(inert(moved, !open))
        });
        // What comes in goes over what leaves.
        let (below, above) = if open {
            (trigger, panel)
        } else {
            (panel, trigger)
        };

        let outside: BoundsTracker = bounds_tracker("bounds", window, cx);
        let dismiss = open.then(|| {
            let widget = widget.clone();
            overlay("dismiss", div())
                .panel(&outside)
                .on_dismiss(move |_, window, cx| {
                    widget.update(cx, |widget, cx| {
                        if widget.status != Status::Sending {
                            widget.close(window, cx);
                        }
                    })
                })
        });
        let mut root = div()
            .id(self.id)
            .absolute()
            .bottom_4()
            .map(|this| if right { this.right_4() } else { this.left_4() });
        root.style().refine(&self.style);
        root.child(shell.shadow())
            .child(shell.frame(outside, below.into_iter().chain(above), &theme))
            .children(dismiss)
    }

    /// The views that show, the one that is coming in last, and how each looks: its opacity, its
    /// vertical offset and its blur.
    fn views(
        &self,
        widget: &Entity<Widget>,
        current: View,
        status: Status,
        reduce: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<(View, AnyElement, [f32; 3])> {
        const SHOWN: [f32; 3] = [1., 0., 0.];
        let (hidden, gone, enter, exit) = if reduce {
            ([0., 0., 0.], [0., 0., 0.], 0.18, 0.14)
        } else {
            ([0., 8., 4.], [0., -8., 4.], 0.24, 0.16)
        };
        // `None` until the panel has shown a view, which comes in with it.
        let mounted = window.use_keyed_state("mounted", cx, |_, _| None::<Vec<View>>);
        let before = mounted.read(cx).clone();
        let open = status != Status::Idle;
        let mut leaving = Vec::new();
        let mut entered = Vec::new();
        for view in [View::Form, View::Sent, View::Error] {
            let known = before.as_ref().is_some_and(|views| views.contains(&view));
            if view != current && !known {
                continue;
            }
            let shows = open && view == current;
            let (look, element) = window.with_id(view.id(), |window| {
                let from = if before.is_none() { SHOWN } else { hidden };
                let (to, duration) = if shows { (SHOWN, enter) } else { (gone, exit) };
                let transition = Transition::tween(duration, Ease::OUT);
                let look = animated_from("look", from, to, transition, window, cx);
                let element = views::render(view, widget, status, &self.labels, reduce, window, cx);
                (look, element)
            });
            if view == current {
                entered.push((view, element, look));
            } else if look != gone {
                leaving.push((view, element, look));
            }
        }
        leaving.append(&mut entered);
        let now = leaving.iter().map(|(view, ..)| *view).collect();
        mounted.update(cx, |mounted, _| *mounted = Some(now));
        leaving
    }
}

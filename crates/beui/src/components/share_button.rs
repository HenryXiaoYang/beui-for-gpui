//! Share button.

use crate::work::{Work, work};
use crate::{
    Transform,
    interaction::{BoundsTracker, focus_visible},
    motion::{Presence, SPRING_PRESS, presence_list},
    overlay::overlay,
    prelude::*,
};
use gpui::{ClickEvent, CursorStyle, Entity, FocusHandle, Role, Task, relative};
use std::{
    cell::RefCell,
    fmt::Debug,
    rc::{Rc, Weak},
    time::Duration,
};

type OnAction = Rc<dyn Fn(&SharedString, &mut Window, &mut App) -> Work>;
type Toggle = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type Choose = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// A round button that fans its actions out on an arc and names the one you are on. The one you
/// choose turns into a check, and the fan folds back in. Escape or a press outside closes it.
///
/// It shares nothing by itself: [`on_action`](Self::on_action) says what each action does.
///
/// ```
/// # use beui::{prelude::*, share_button::ShareButton};
/// use gpui::{ClipboardItem, Task};
///
/// ShareButton::new("share").on_action(|action, _, cx| {
///     if action == "copy" {
///         cx.write_to_clipboard(ClipboardItem::new_string("https://beui.dev".into()));
///     }
///     Task::ready(Ok::<_, ()>(()))
/// });
/// ```
#[derive(IntoElement)]
pub struct ShareButton {
    id: ElementId,
    actions: Option<Vec<ShareAction>>,
    on_action: Option<OnAction>,
    labels: ShareButtonLabels,
    sound: bool,
    handle: Option<ShareButtonHandle>,
    style: StyleRefinement,
}

/// One of a [`ShareButton`]'s actions.
pub struct ShareAction {
    id: SharedString,
    label: SharedString,
    icon: AnyElement,
    done_label: Option<SharedString>,
}

impl ShareAction {
    /// `id` must be unique in the button and is what [`ShareButton::on_action`] is given. `label`
    /// is shown beside the icon while the action has the pointer or the focus.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        icon: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: icon.into_any_element(),
            done_label: None,
        }
    }

    /// Replaces the label once the action is done, such as "Copied".
    pub fn done_label(mut self, label: impl Into<SharedString>) -> Self {
        self.done_label = Some(label.into());
        self
    }
}

/// The words of a [`ShareButton`]. The last four belong to its default actions.
#[derive(Clone, Debug, PartialEq)]
pub struct ShareButtonLabels {
    /// Name of the button for screen readers while the fan is closed, "Share" by default.
    pub share: SharedString,
    /// Name of the button for screen readers while the fan is open, "Close" by default.
    pub close: SharedString,
    /// Beside the default action "copy", "Copy link" by default.
    pub copy: SharedString,
    /// Beside the default action "copy" once it is done, "Copied" by default.
    pub copied: SharedString,
    /// Beside the default action "email", "Email" by default.
    pub email: SharedString,
    /// Beside the default action "message", "Message" by default.
    pub message: SharedString,
}

impl Default for ShareButtonLabels {
    fn default() -> Self {
        Self {
            share: "Share".into(),
            close: "Close".into(),
            copy: "Copy link".into(),
            copied: "Copied".into(),
            email: "Email".into(),
            message: "Message".into(),
        }
    }
}

/// Works a [`ShareButton`] from code. Keep it with your state and give it to
/// [`ShareButton::handle`]. It does nothing while the button isn't there.
#[derive(Clone, Default)]
pub struct ShareButtonHandle(Rc<RefCell<Weak<Controls>>>);

struct Controls {
    open: bool,
    toggle: Toggle,
    choose: Choose,
}

impl ShareButtonHandle {
    /// Whether the fan is open. `false` while the button isn't there.
    pub fn is_open(&self) -> bool {
        self.controls().is_some_and(|it| it.open)
    }

    fn controls(&self) -> Option<Rc<Controls>> {
        self.0.borrow().upgrade()
    }

    /// Opens the fan, or closes it.
    pub fn toggle(&self, window: &mut Window, cx: &mut App) {
        if let Some(controls) = self.controls() {
            (controls.toggle)(false, window, cx);
        }
    }

    /// Runs [`ShareButton::on_action`] with this id, as pressing the action does. It also does so
    /// while the fan is closed, and for an id that no action has.
    pub fn choose(&self, action: impl Into<SharedString>, window: &mut Window, cx: &mut App) {
        if let Some(controls) = self.controls() {
            (controls.choose)(&action.into(), window, cx);
        }
    }
}

impl ShareButton {
    /// `id` is unique among its siblings. It has the actions "copy", "email" and "message", which
    /// only show a check without an [`on_action`](Self::on_action).
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            actions: None,
            on_action: None,
            labels: ShareButtonLabels::default(),
            sound: false,
            handle: None,
            style: StyleRefinement::default(),
        }
    }

    /// Adds one action. The first one takes the place of the default ones.
    pub fn action(self, action: ShareAction) -> Self {
        self.actions([action])
    }

    /// Adds actions, in place of the default ones, whose ids are "copy", "email" and "message".
    pub fn actions(mut self, actions: impl IntoIterator<Item = ShareAction>) -> Self {
        self.actions.get_or_insert_default().extend(actions);
        self
    }

    /// Does what the action with the given id stands for. The check shows when the task is done,
    /// and if it fails the fan stays open. The task goes on if the button disappears. Return
    /// `Task::ready(Ok::<_, ()>(()))` when there is nothing to wait for.
    pub fn on_action<E: Debug + 'static>(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) -> Task<Result<(), E>> + 'static,
    ) -> Self {
        self.on_action = Some(Rc::new(move |action, window, cx| {
            work(handler(action, window, cx))
        }));
        self
    }

    /// The button's texts and the names of the default actions in another language. English by
    /// default.
    pub fn labels(mut self, labels: ShareButtonLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Plays swishes as the fan opens and closes, and a chime when an action is done.
    pub fn sound(mut self, sound: bool) -> Self {
        self.sound = sound;
        self
    }

    /// Lets code open the fan and choose, with a handle that you keep.
    pub fn handle(mut self, handle: &ShareButtonHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }
}

impl Styled for ShareButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The actions sit on an arc above the button, from upper left to upper right.
const RADIUS: f32 = 62.;
const ARC_FROM: f32 = 158.;
const ARC_TO: f32 = 22.;
/// Each action leaves a beat after the one before. They come home faster.
const STAGGER_OUT: f32 = 0.04;
const STAGGER_IN: f32 = 0.025;
const SPRING_FAN: Transition = Transition::spring(480., 24., 0.6);
const SPRING_HOVER: Transition = Transition::spring(600., 26., 0.5);
const FADE_IN: Transition = Transition::tween(0.12, Ease::OUT);
const HOME: Transition = Transition::tween(0.18, Ease::OUT);
const DONE: Duration = Duration::from_millis(1000);

/// Where an action sits, from the button's centre.
fn spot(index: usize, count: usize) -> [f32; 2] {
    let angle = if count == 1 {
        90.
    } else {
        ARC_FROM - (ARC_FROM - ARC_TO) * index as f32 / (count - 1) as f32
    };
    let (sin, cos) = angle.to_radians().sin_cos();
    [cos * RADIUS, -sin * RADIUS]
}

/// On which side of its bubble a name is: away from the fan, so that it never lands on a
/// neighbour.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Side {
    Left,
    Right,
    Top,
}

impl Side {
    fn of(x: f32) -> Self {
        if x < -RADIUS / 3. {
            Self::Left
        } else if x > RADIUS / 3. {
            Self::Right
        } else {
            Self::Top
        }
    }

    /// Where a name comes from, relative to its place.
    fn away(self) -> [f32; 2] {
        match self {
            Self::Left => [4., 0.],
            Self::Right => [-4., 0.],
            Self::Top => [0., 4.],
        }
    }
}

/// Which action the pointer or the focus is on, and which one is done.
#[derive(Clone, Default)]
struct Marked {
    active: Option<SharedString>,
    done: Option<SharedString>,
}

struct State {
    open: bool,
    marked: Marked,
    /// What the fan showed while it was open, which it keeps as it folds in.
    last: Marked,
    /// The action under the pointer.
    hovered: Option<SharedString>,
    /// The action that had the focus in the last frame.
    focused: Option<SharedString>,
    trigger: FocusHandle,
    actions: Vec<(SharedString, FocusHandle)>,
    /// Closes the fan a while after an action is done.
    timer: Option<Task<()>>,
}

impl State {
    fn focused(&self, window: &Window) -> Option<&SharedString> {
        self.actions
            .iter()
            .find(|(_, handle)| handle.is_focused(window))
            .map(|(id, _)| id)
    }

    fn follow_focus(&mut self, window: &Window) {
        let focused = self.focused(window).cloned();
        if self.focused == focused {
            return;
        }
        if focused.is_some() {
            self.marked.active.clone_from(&focused);
        } else if self.marked.done.is_none() && self.marked.active == self.focused {
            self.marked.active = None;
        }
        self.focused = focused;
    }

    fn hover(&mut self, action: &SharedString, hovered: bool) {
        if hovered {
            self.hovered = Some(action.clone());
            self.marked.active = Some(action.clone());
        } else if self.hovered.as_ref() == Some(action) {
            // Otherwise the pointer has already entered the next one.
            self.hovered = None;
            if self.marked.done.is_none() {
                self.marked.active = None;
            }
        }
    }
}

fn close(state: &Entity<State>, window: &mut Window, cx: &mut App) {
    if state.read(cx).focused(window).is_some() {
        let trigger = state.read(cx).trigger.clone();
        window.focus(&trigger, cx);
    }
    state.update(cx, |state, cx| {
        state.open = false;
        state.marked = Marked::default();
        state.hovered = None;
        state.timer = None;
        cx.notify();
    });
}

/// Shows the check, and closes after a while.
fn finish(state: &Entity<State>, action: SharedString, window: &mut Window, cx: &mut App) {
    // Closed before the action was done. Opened again, it would close by itself.
    if !state.read(cx).open {
        return;
    }
    let this = state.downgrade();
    let timer = window.spawn(cx, async move |cx| {
        cx.background_executor().timer(DONE).await;
        cx.update(|window, cx| {
            if let Some(state) = this.upgrade() {
                close(&state, window, cx);
            }
        })
        .ok();
    });
    state.update(cx, |state, cx| {
        state.marked.done = Some(action.clone());
        state.marked.active = Some(action);
        state.timer = Some(timer);
        cx.notify();
    });
}

impl RenderOnce for ShareButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let reduce = motion::reduced_motion(cx);
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let labels = self.labels;
            let actions = self.actions.unwrap_or_else(|| {
                vec![
                    ShareAction::new("copy", labels.copy.clone(), lucide::LINK)
                        .done_label(labels.copied.clone()),
                    ShareAction::new("email", labels.email.clone(), lucide::MAIL),
                    ShareAction::new("message", labels.message.clone(), lucide::MESSAGE_CIRCLE),
                ]
            });
            let state = window.use_keyed_state("state", cx, |_, cx| State {
                open: false,
                marked: Marked::default(),
                last: Marked::default(),
                hovered: None,
                focused: None,
                trigger: cx.focus_handle().tab_stop(true),
                actions: Vec::new(),
                timer: None,
            });
            let (open, marked, shown) = state.update(cx, |state, cx| {
                let mut known = std::mem::take(&mut state.actions);
                state.actions = actions
                    .iter()
                    .map(|action| {
                        let at = known.iter().position(|(id, _)| *id == action.id);
                        at.map(|at| known.swap_remove(at)).unwrap_or_else(|| {
                            (action.id.clone(), cx.focus_handle().tab_stop(true))
                        })
                    })
                    .collect();
                state.follow_focus(window);
                if state.open {
                    state.last = state.marked.clone();
                }
                (state.open, state.marked.clone(), state.last.clone())
            });

            let sound = self.sound;
            let toggle: Toggle = {
                let state = state.clone();
                Rc::new(move |keyboard, window, cx| {
                    if state.read(cx).open {
                        if sound {
                            crate::sounds::CLOSE.play(cx);
                        }
                        return close(&state, window, cx);
                    }
                    if sound {
                        crate::sounds::OPEN.play(cx);
                    }
                    let first = state.update(cx, |state, cx| {
                        state.open = true;
                        cx.notify();
                        state.actions.first().map(|(_, focus)| focus.clone())
                    });
                    if let Some(first) = first.filter(|_| keyboard) {
                        window.focus(&first, cx);
                    }
                })
            };
            let choose: Choose = {
                let (state, on_action) = (state.downgrade(), self.on_action);
                Rc::new(move |action, window, cx| {
                    let work = on_action.as_ref().map(|act| act(action, window, cx));
                    let (state, action) = (state.clone(), action.clone());
                    window
                        .spawn(cx, async move |cx| {
                            if let Some(work) = work
                                && work.await.is_err()
                            {
                                return Ok(());
                            }
                            cx.update(|window, cx| {
                                if sound {
                                    crate::sounds::SUCCESS.play(cx);
                                }
                                // The button may be gone by now.
                                if let Some(state) = state.upgrade() {
                                    finish(&state, action, window, cx);
                                }
                            })
                        })
                        .detach();
                })
            };
            // The button on screen owns them, so that they are gone together.
            let controls = Rc::new(Controls {
                open,
                toggle,
                choose: choose.clone(),
            });
            if let Some(handle) = &self.handle {
                *handle.0.borrow_mut() = Rc::downgrade(&controls);
            }

            let root = bounds_tracker("root", window, cx);
            let count = actions.len();
            let (mut resting, mut lifted, mut bounds) = (Vec::new(), Vec::new(), Vec::new());
            for (index, action) in actions.into_iter().enumerate() {
                let on = shown.active.as_ref() == Some(&action.id);
                let bubble = Bubble {
                    index,
                    count,
                    lifted: on,
                    finished: shown.done.as_ref() == Some(&action.id),
                    // The spring depends on whether any action is active.
                    busy: marked.active.is_some(),
                    open,
                    reduce,
                };
                let tracker = bounds_tracker(("bubble", index), window, cx);
                let bubble = bubble.render(action, [&root, &tracker], &state, &choose, window, cx);
                bounds.push(tracker);
                if on {
                    lifted.extend(bubble);
                } else {
                    resting.extend(bubble);
                }
            }
            let trigger = Trigger {
                open,
                reduce,
                label: if open { labels.close } else { labels.share },
            };
            let focus = state.read(cx).trigger.clone();
            let trigger = trigger.render(&focus, controls, window, cx);
            let dismiss = open.then(|| {
                let mut layer = overlay("dismiss", div()).panel(&root);
                for bubble in &bounds {
                    layer = layer.ignore(bubble);
                }
                layer.on_dismiss(move |_, window, cx| {
                    if sound {
                        crate::sounds::CLOSE.play(cx);
                    }
                    close(&state, window, cx);
                })
            });
            let mut element = div()
                .id(id)
                .relative()
                .flex()
                .flex_none()
                .child(root.probe())
                .children(resting)
                .child(trigger)
                .children(lifted)
                .children(dismiss);
            element.style().refine(&self.style);
            element
        })
    }
}

/// An action's bubble.
struct Bubble {
    index: usize,
    count: usize,
    /// It is the one you are on.
    lifted: bool,
    finished: bool,
    busy: bool,
    open: bool,
    reduce: bool,
}

impl Bubble {
    /// `None` while it is in the button.
    fn render(
        &self,
        action: ShareAction,
        [root, bounds]: [&BoundsTracker; 2],
        state: &Entity<State>,
        choose: &Choose,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        window.with_id(ElementId::from(action.id.clone()), |window| {
            let wait = |step: usize, stagger: f32| {
                if self.reduce {
                    0.
                } else {
                    step as f32 * stagger
                }
            };
            let out = wait(self.index, STAGGER_OUT);
            let home = HOME.delay(wait(self.count - 1 - self.index, STAGGER_IN));
            let shown = motion::presence("shown", self.open, FADE_IN.delay(out), home, window, cx)?;

            let theme = *cx.theme();
            let [x, y] = spot(self.index, self.count);
            let side = Side::of(x);
            let small = if self.reduce { 1. } else { 0.3 };
            let up = self.lifted && !self.reduce;
            let target = match (self.open, self.reduce) {
                (false, false) => [0., 0., small],
                (_, _) if up => [x, y - 3., 1.1],
                _ => [x, y, 1.],
            };
            let spring = match (self.open, self.busy) {
                (false, _) => home,
                (true, true) => SPRING_HOVER,
                (true, false) => SPRING_FAN.delay(out),
            };
            let x = animated_from("x", 0., target[0], spring, window, cx);
            let y = animated_from("y", 0., target[1], spring, window, cx);
            let scale = animated_from("scale", small, target[2], spring, window, cx);

            let hovered = self.open && state.read(cx).hovered.as_ref() == Some(&action.id);
            let (border, background, color) = if self.finished {
                (
                    alpha(theme.primary, 0.3),
                    theme.primary,
                    theme.primary_foreground,
                )
            } else {
                let background = if hovered {
                    theme.muted
                } else {
                    theme.background
                };
                (theme.border, background, theme.foreground)
            };
            let fade = Transition::css(0.2, Ease::TAILWIND);
            let border = animated("border", border, fade, window, cx);
            let background = animated("background", background, fade, window, cx);
            let color = animated("color", color, fade, window, cx);

            let focus = state.read(cx).actions[self.index].1.clone();
            let ringed = focus_visible("ringed", &focus, window, cx);
            let icon = self.icon(action.icon, window, cx);
            let words = match &action.done_label {
                Some(done) if self.finished => done.clone(),
                _ => action.label.clone(),
            };
            let name = self.name(words.clone(), side, window, cx);

            let mut button = div()
                .id(("bubble", self.index))
                .relative()
                .size_10()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .border_1()
                .border_color(border)
                .bg(background)
                .text_color(color)
                .role(Role::Button)
                .aria_label(words)
                .when(ringed, |this| {
                    let ring = ring(2., alpha(theme.ring, 0.5));
                    this.child(box_shadow(px(20.), [ring]).border(1.))
                })
                .child(bounds.probe())
                .child(icon)
                .children(name);
            if self.open {
                let (id, choose) = (action.id.clone(), choose.clone());
                let (at, over, state, walk) = (self.index, action.id, state.clone(), state.clone());
                // The button in the middle covers a bubble that is on its way out.
                let (lifted, root) = (self.lifted, root.clone());
                let covered = move |window: &Window, cx: &App| {
                    let pointer = window.mouse_position();
                    !lifted && root.get(cx).is_some_and(|it| it.contains(&pointer))
                };
                let covered_click = covered.clone();
                button = button
                    .track_focus(&focus)
                    .cursor(CursorStyle::PointingHand)
                    .on_click(move |event, window, cx| {
                        if matches!(event, ClickEvent::Keyboard(_)) || !covered_click(window, cx) {
                            choose(&id, window, cx);
                        }
                    })
                    .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
                    .on_hover(move |hovered, window, cx| {
                        if *hovered && covered(window, cx) {
                            return;
                        }
                        state.update(cx, |state, cx| {
                            state.hover(&over, *hovered);
                            cx.notify();
                        })
                    })
                    .on_key_down(move |event, window, cx| {
                        let actions = &walk.read(cx).actions;
                        let next = match event.keystroke.key.as_str() {
                            "right" => at + 1,
                            "left" => at + actions.len() - 1,
                            _ => return,
                        };
                        let focus = actions[next % actions.len()].1.clone();
                        cx.stop_propagation();
                        window.focus(&focus, cx);
                    });
            }
            // It takes clicks where it is laid out, which has to be on a whole pixel.
            let grid = window.scale_factor();
            let [left, top] = [x, y].map(|at| (at * grid).round() / grid);
            let button = effect(button)
                .transform(Transform::new().translate(x - left, y - top).scale(scale))
                .opacity(shown.progress);
            Some(
                div()
                    .absolute()
                    .left(px(left))
                    .top(px(top))
                    .child(button)
                    .into_any_element(),
            )
        })
    }

    /// The action's icon, or a check once it is done.
    fn icon(&self, icon: AnyElement, window: &mut Window, cx: &mut App) -> AnyElement {
        let icons = presence_list(
            "icons",
            &[self.finished],
            Transition::NONE,
            HOME,
            window,
            cx,
        );
        let mut icon = Some(icon);
        let small = if self.reduce { 1. } else { 0.5 };
        let turn = if self.reduce { 0. } else { -30. };
        let icons: Vec<_> = icons
            .into_iter()
            .filter_map(|item| {
                let icon = if item.key {
                    let check = lucide::CHECK.size_4().stroke_width(2.5);
                    check.into_any_element()
                } else {
                    icon.take()?
                };
                let pose = Pose {
                    from: [0., small, turn],
                    // It leaves without turning.
                    to: [0., small, 0.],
                };
                window.with_id(usize::from(item.key), |window| {
                    Some(pose.show(icon, item.presence, item.initial, window, cx))
                })
            })
            .collect();
        swap(icons)
    }

    fn name(
        &self,
        words: SharedString,
        side: Side,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let theme = *cx.theme();
        let key = self.lifted.then_some(self.finished);
        let names = presence_list("names", key.as_slice(), Transition::NONE, HOME, window, cx);
        let [dx, dy] = if self.reduce { [0.; 2] } else { side.away() };
        names
            .into_iter()
            .map(|item| {
                window.with_id(("name", usize::from(item.key)), |window| {
                    // One that leaves keeps the words it had.
                    let last = window.use_keyed_state("words", cx, |_, _| words.clone());
                    if item.presence.open {
                        last.update(cx, |last, _| last.clone_from(&words));
                    }
                    let words = last.read(cx).clone();
                    let (target, spring) = if item.presence.open {
                        (0., SPRING_HOVER)
                    } else {
                        (1., HOME)
                    };
                    let away = animated_from("away", 1., target, spring, window, cx);
                    let name = div()
                        .flex_none()
                        .rounded_full()
                        .border_1()
                        .border_color(theme.border)
                        .bg(theme.background)
                        .px_2()
                        .py_0p5()
                        .type_ratio(11.)
                        .medium()
                        .text_color(theme.foreground)
                        .child(text(words).nowrap());
                    let name = effect(name)
                        .transform(Transform::new().translate(dx * away, dy * away))
                        .opacity(1. - away);
                    // Wide enough to centre any name on the bubble without knowing its size.
                    const REACH: f32 = 400.;
                    let slot = div().absolute().flex().items_center();
                    match side {
                        Side::Left => slot.top_0().bottom_0().right(relative(1.)).mr_2(),
                        Side::Right => slot.top_0().bottom_0().left(relative(1.)).ml_2(),
                        Side::Top => slot
                            .bottom(relative(1.))
                            .mb_2()
                            .left(px(-REACH))
                            .right(px(-REACH))
                            .justify_center(),
                    }
                    .child(name)
                    .into_any_element()
                })
            })
            .collect()
    }
}

/// Where an icon comes from and where it goes: opacity, scale and degrees.
struct Pose {
    from: [f32; 3],
    to: [f32; 3],
}

impl Pose {
    fn show(
        self,
        icon: AnyElement,
        presence: Presence,
        initial: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        const HERE: [f32; 3] = [1., 1., 0.];
        let start = if initial { HERE } else { self.from };
        let (target, transition) = if presence.open {
            (HERE, SPRING_PRESS)
        } else {
            (self.to, HOME)
        };
        let [opacity, scale, turn] = ["opacity", "scale", "turn"]
            .into_iter()
            .zip(start.into_iter().zip(target))
            .map(|(id, (start, target))| animated_from(id, start, target, transition, window, cx))
            .collect::<Vec<_>>()
            .try_into()
            .unwrap_or(HERE);
        effect(icon)
            .opacity(opacity)
            .transform(Transform::new().scale(scale).rotate(turn))
            .into_any_element()
    }
}

/// A 16px box with everything in it on top of each other.
fn swap(icons: Vec<AnyElement>) -> AnyElement {
    let icons = icons.into_iter().map(|icon| div().cover().child(icon));
    div()
        .relative()
        .flex_none()
        .size_4()
        .children(icons)
        .into_any_element()
}

/// The button in the middle.
struct Trigger {
    open: bool,
    reduce: bool,
    label: SharedString,
}

impl Trigger {
    fn render(
        self,
        focus: &FocusHandle,
        controls: Rc<Controls>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        window.with_id("trigger", |window| {
            let theme = *cx.theme();
            let pointer = pointer("pointer", window, cx);
            let (border, background, color) = if self.open {
                (theme.border, theme.muted, theme.foreground)
            } else {
                let strength = if pointer.hovered { 0.9 } else { 1. };
                (
                    theme.primary,
                    alpha(theme.primary, strength),
                    theme.primary_foreground,
                )
            };
            let fade = Transition::css(0.2, Ease::TAILWIND);
            let border = animated("border", border, fade, window, cx);
            let background = animated("background", background, fade, window, cx);
            let color = animated("color", color, fade, window, cx);
            let pressed = pointer.pressed && !self.reduce;
            let scale = if pressed { 0.92 } else { 1. };
            let scale = animated("scale", scale, SPRING_PRESS, window, cx);

            let icons = presence_list("icons", &[self.open], Transition::NONE, HOME, window, cx);
            let (small, quarter) = if self.reduce { (1., 0.) } else { (0.6, 90.) };
            let icons: Vec<_> = icons
                .into_iter()
                .map(|item| {
                    // The share mark turns away to the left, and the close mark to the right.
                    let (icon, turn) = if item.key {
                        (lucide::X, -quarter)
                    } else {
                        (lucide::SHARE_2, quarter)
                    };
                    let pose = Pose {
                        from: [0., small, turn],
                        to: [0., small, -turn],
                    };
                    let icon = icon.size_4().into_any_element();
                    window.with_id(usize::from(item.key), |window| {
                        pose.show(icon, item.presence, item.initial, window, cx)
                    })
                })
                .collect();

            let ringed = focus_visible("ringed", focus, window, cx);
            let button = div()
                .id("trigger")
                .relative()
                .size_10()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .border_1()
                .border_color(border)
                .bg(background)
                .text_color(color)
                .role(Role::Button)
                .aria_label(self.label)
                .aria_expanded(self.open)
                .when(ringed, |this| {
                    let ring = ring(2., alpha(theme.ring, 0.5));
                    this.child(box_shadow(px(20.), [ring]).border(1.))
                })
                .child(swap(icons));
            let button = pointer
                .track(button)
                .track_focus(focus)
                .cursor(CursorStyle::PointingHand)
                .on_click(move |event, window, cx| {
                    let keyboard = matches!(event, ClickEvent::Keyboard(_));
                    (controls.toggle)(keyboard, window, cx)
                });
            effect(button)
                .transform(Transform::new().scale(scale))
                .into_any_element()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext};

    struct Stage {
        handle: ShareButtonHandle,
        chosen: Vec<SharedString>,
        removed: bool,
    }

    impl Render for Stage {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let this = cx.entity();
            let share =
                ShareButton::new("share")
                    .handle(&self.handle)
                    .on_action(move |action, _, cx| {
                        this.update(cx, |this, _| this.chosen.push(action.clone()));
                        match action.as_ref() {
                            "email" => Task::ready(Err(std::io::Error::other("no"))),
                            "message" => cx.background_spawn({
                                let sent = cx.background_executor().timer(SENDING);
                                async move {
                                    sent.await;
                                    Ok(())
                                }
                            }),
                            _ => Task::ready(Ok(())),
                        }
                    });
            div()
                .pt_20()
                .pl_20()
                .children((!self.removed).then_some(share))
        }
    }

    const SENDING: Duration = Duration::from_millis(300);

    fn stage(
        cx: &mut TestAppContext,
    ) -> (ShareButtonHandle, Entity<Stage>, &mut VisualTestContext) {
        cx.update(crate::init);
        let handle = ShareButtonHandle::default();
        let (stage, cx) = cx.add_window_view(|_, _| Stage {
            handle: handle.clone(),
            chosen: Vec::new(),
            removed: false,
        });
        (handle, stage, cx)
    }

    fn wait(cx: &mut VisualTestContext, milliseconds: u64) {
        for _ in 0..milliseconds / 16 {
            cx.executor().advance_clock(Duration::from_millis(16));
            cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
        }
    }

    #[gpui::test]
    fn closes_a_while_after_an_action_is_done(cx: &mut TestAppContext) {
        let (handle, _, cx) = stage(cx);
        cx.update(|window, cx| handle.toggle(window, cx));
        wait(cx, 400);
        cx.update(|window, cx| handle.choose("email", window, cx));
        wait(cx, 1200);
        assert!(handle.is_open(), "a failed action keeps it open");
        cx.update(|window, cx| handle.choose("copy", window, cx));
        wait(cx, 900);
        assert!(handle.is_open());
        wait(cx, 200);
        assert!(!handle.is_open());
    }

    /// The bubbles start under the button, which must not press them too.
    #[gpui::test]
    fn pressing_the_button_twice_chooses_nothing(cx: &mut TestAppContext) {
        let (handle, stage, cx) = stage(cx);
        let at = point(px(100.), px(100.));
        cx.simulate_mouse_move(at, None, Modifiers::default());
        for open in [true, false] {
            cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
            cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
            wait(cx, 48);
            assert_eq!(handle.is_open(), open);
        }
        stage.read_with(cx, |stage, _| assert!(stage.chosen.is_empty()));
    }

    #[gpui::test]
    fn an_action_done_after_closing_shows_nothing(cx: &mut TestAppContext) {
        let (handle, _, cx) = stage(cx);
        cx.update(|window, cx| handle.toggle(window, cx));
        wait(cx, 100);
        cx.update(|window, cx| {
            handle.choose("message", window, cx);
            handle.toggle(window, cx);
        });
        wait(cx, 400);
        assert!(!handle.is_open());
        cx.update(|window, cx| handle.toggle(window, cx));
        wait(cx, 1500);
        assert!(handle.is_open(), "the late check doesn't close it");
    }

    #[gpui::test]
    fn an_action_outlives_the_button(cx: &mut TestAppContext) {
        let (handle, stage, cx) = stage(cx);
        cx.update(|window, cx| handle.toggle(window, cx));
        wait(cx, 100);
        cx.update(|window, cx| handle.choose("message", window, cx));
        stage.update(cx, |stage, cx| {
            stage.removed = true;
            cx.notify();
        });
        wait(cx, 600);
        assert!(!handle.is_open());
        cx.update(|window, cx| handle.choose("copy", window, cx));
        stage.read_with(cx, |stage, _| assert_eq!(stage.chosen, ["message"]));
    }

    fn enter(cx: &mut VisualTestContext) {
        cx.simulate_keystrokes("enter");
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
        });
    }

    /// Every action is a tab stop, and the arrows go round.
    #[gpui::test]
    fn the_keyboard_walks_the_fan(cx: &mut TestAppContext) {
        let (handle, stage, cx) = stage(cx);
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        enter(cx);
        wait(cx, 400);
        assert!(handle.is_open());
        cx.simulate_keystrokes("left left right right");
        enter(cx);
        wait(cx, 2000);
        assert!(!handle.is_open());
        stage.read_with(cx, |stage, _| assert_eq!(stage.chosen, ["copy"]));
        // The focus came back to the button.
        enter(cx);
        wait(cx, 100);
        assert!(handle.is_open());
    }

    #[test]
    fn the_fan_is_symmetric_and_names_point_outward() {
        let [left, top, right] = [0, 1, 2].map(|index| spot(index, 3));
        assert!((left[0] + right[0]).abs() < 1e-3 && (left[1] - right[1]).abs() < 1e-3);
        assert!(top[0].abs() < 1e-3 && (top[1] + RADIUS).abs() < 1e-3);
        assert_eq!(
            [left, top, right].map(|[x, _]| Side::of(x)),
            [Side::Left, Side::Top, Side::Right]
        );
        assert_eq!(Side::of(spot(0, 1)[0]), Side::Top);
    }
}

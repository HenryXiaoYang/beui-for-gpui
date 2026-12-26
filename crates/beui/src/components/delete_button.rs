//! Delete button.

use crate::{
    Transform,
    interaction::{Pointer, focus_visible},
    motion::{Present, SPRING_SWAP},
    prelude::*,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{CursorStyle, Entity, FocusHandle, MouseButton, Role, Task};
use std::{cell::RefCell, rc::Rc, time::Duration};

type OnDelete = Rc<dyn Fn(&mut Window, &mut App) -> Task<gpui::Result<()>>>;
type Action = Rc<dyn Fn(&mut Window, &mut App)>;

/// A delete that asks first. Its bin opens into a cross and a tick. The tick turns into a spinner
/// while the delete runs, then a drawn check with "Deleted", before the bin comes back. The cross,
/// Escape or moving the focus away cancels.
///
/// ```
/// # use beui::{delete_button::DeleteButton, prelude::*};
/// use gpui::Task;
///
/// DeleteButton::new("delete").on_delete(|_, cx| {
///     cx.background_spawn(async { Ok(std::fs::remove_file("draft.txt")?) })
/// });
/// ```
#[derive(IntoElement)]
pub struct DeleteButton {
    id: ElementId,
    on_delete: Option<OnDelete>,
    disabled: bool,
    labels: DeleteButtonLabels,
    sound: bool,
    handle: Option<DeleteButtonHandle>,
    style: StyleRefinement,
}

/// The words of a [`DeleteButton`]. All but `deleted` are only for assistive technology.
#[derive(Clone, Debug, PartialEq)]
pub struct DeleteButtonLabels {
    pub delete: SharedString,
    pub confirm: SharedString,
    pub cancel: SharedString,
    pub deleting: SharedString,
    pub deleted: SharedString,
}

impl Default for DeleteButtonLabels {
    fn default() -> Self {
        Self {
            delete: "Delete".into(),
            confirm: "Confirm delete".into(),
            cancel: "Cancel".into(),
            deleting: "Deleting".into(),
            deleted: "Deleted".into(),
        }
    }
}

/// Presses a [`DeleteButton`] from code. Keep it with your state and give it to
/// [`DeleteButton::handle`].
#[derive(Clone, Default)]
pub struct DeleteButtonHandle(Rc<RefCell<Option<Action>>>);

impl DeleteButtonHandle {
    /// Presses the bin, or the tick when it is asking. Does nothing while it deletes.
    pub fn press(&self, window: &mut Window, cx: &mut App) {
        let action = self.0.borrow().clone();
        if let Some(action) = action {
            action(window, cx);
        }
    }
}

impl DeleteButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            on_delete: None,
            disabled: false,
            labels: DeleteButtonLabels::default(),
            sound: false,
            handle: None,
            style: StyleRefinement::default(),
        }
    }

    /// Runs when the delete is confirmed. The spinner stays until the task is done, and if it
    /// fails the bin comes back. The task goes on if the button disappears. Return
    /// `Task::ready(Ok(()))` when there is nothing to wait for.
    pub fn on_delete(
        mut self,
        handler: impl Fn(&mut Window, &mut App) -> Task<gpui::Result<()>> + 'static,
    ) -> Self {
        self.on_delete = Some(Rc::new(handler));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn labels(mut self, labels: DeleteButtonLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Plays a tap when it asks, a close when that is cancelled and a crumple once deleted.
    pub fn sound(mut self) -> Self {
        self.sound = true;
        self
    }

    /// Lets code press the button.
    pub fn handle(mut self, handle: &DeleteButtonHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }
}

impl Styled for DeleteButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Without a task to wait for, the spinner still shows long enough to read.
const DELETING: Duration = Duration::from_millis(900);
/// How long "Deleted" stays before the bin comes back.
const DELETED: Duration = Duration::from_millis(1500);
const EXIT: Transition = Transition::tween(0.12, Ease::OUT);
const FADE_IN: Transition = Transition::tween(0.12, Ease::OUT);
const DRAW: Transition = Transition::tween(0.3, Ease::OUT).delay(0.08);
const SPIN_SECONDS: f32 = 0.8;
/// The cross and the tick open out from the centre, where the bin was.
const SPREAD: f32 = 10.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Idle,
    Confirm,
    Deleting,
    Deleted,
}

struct State {
    phase: Phase,
    /// Whether it has ever taken a step.
    used: bool,
    /// Whether the focus was in the pill in the last frame.
    focused: bool,
    /// Where each phase's face last was in the pill, in whole pixels. One that leaves stays there.
    left: [f32; 4],
    pill: FocusHandle,
    bin: FocusHandle,
    cancel: FocusHandle,
    confirm: FocusHandle,
}

impl State {
    fn has_focus(&self, window: &Window) -> bool {
        [&self.pill, &self.bin, &self.cancel, &self.confirm]
            .iter()
            .any(|handle| handle.is_focused(window))
    }
}

/// Goes to a step, taking the focus along if it is in the pill already: to the cross, which is the
/// safe choice, or to the bin.
fn go(state: &Entity<State>, phase: Phase, window: &mut Window, cx: &mut App) {
    let focus = state.update(cx, |state, cx| {
        state.phase = phase;
        cx.notify();
        state.has_focus(window).then(|| match phase {
            Phase::Confirm => state.cancel.clone(),
            _ => state.bin.clone(),
        })
    });
    if let Some(focus) = focus {
        window.focus(&focus, cx);
    }
}

fn delete(
    state: &Entity<State>,
    on_delete: Option<&OnDelete>,
    sound: bool,
    window: &mut Window,
    cx: &mut App,
) {
    // A second press can come before the tick is gone.
    if state.read(cx).phase != Phase::Confirm {
        return;
    }
    let pill = state.update(cx, |state, cx| {
        state.phase = Phase::Deleting;
        cx.notify();
        state.has_focus(window).then(|| state.pill.clone())
    });
    if let Some(pill) = pill {
        window.focus(&pill, cx);
    }
    let least = cx.background_executor().timer(DELETING);
    let work = on_delete.map(|on_delete| on_delete(window, cx));
    let state = state.downgrade();
    window
        .spawn(cx, async move |cx| {
            if let Some(work) = work
                && work.await.is_err()
            {
                return cx.update(|window, cx| {
                    if let Some(state) = state.upgrade() {
                        go(&state, Phase::Idle, window, cx);
                    }
                });
            }
            least.await;
            cx.update(|_, cx| {
                if sound {
                    crate::sounds::DELETE.play(cx);
                }
                set(&state, Phase::Deleted, cx);
            })?;
            cx.background_executor().timer(DELETED).await;
            cx.update(|_, cx| set(&state, Phase::Idle, cx))
        })
        .detach();
}

fn set(state: &gpui::WeakEntity<State>, phase: Phase, cx: &mut App) {
    // The button may be gone by now.
    state
        .update(cx, |state, cx| {
            state.phase = phase;
            cx.notify();
        })
        .ok();
}

impl RenderOnce for DeleteButton {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let state = window.use_keyed_state("state", cx, |_, cx| State {
                phase: Phase::Idle,
                used: false,
                focused: false,
                left: [0.; 4],
                pill: cx.focus_handle(),
                bin: cx.focus_handle(),
                cancel: cx.focus_handle(),
                confirm: cx.focus_handle(),
            });
            let (phase, used, pill_focus) = state.update(cx, |state, _| {
                let focused = state.has_focus(window);
                if state.phase == Phase::Confirm && state.focused && !focused {
                    state.phase = Phase::Idle;
                }
                state.focused = focused;
                state.used |= state.phase != Phase::Idle;
                (state.phase, state.used, state.pill.clone())
            });

            let content_width = self.content_width(phase, window);
            let face_width = content_width.round();
            let spring = if reduce {
                Transition::NONE
            } else {
                SPRING_SWAP
            };
            // Until its first step beUI's pill fits around the face with its border. Only from then
            // on does it spring, to widths that leave the border out.
            let natural = content_width + 2.;
            let width = if used {
                animated_from("width", natural, face_width, spring, window, cx)
            } else {
                natural
            };
            let left = state.update(cx, |state, _| {
                state.left[phase as usize] = ((width - 2. - content_width) / 2.).round();
                state.left
            });

            let sound = self.sound;
            let arm: Action = {
                let state = state.clone();
                Rc::new(move |window, cx| {
                    if sound {
                        crate::sounds::TAP.play(cx);
                    }
                    go(&state, Phase::Confirm, window, cx);
                })
            };
            let cancel: Action = {
                let state = state.clone();
                Rc::new(move |window, cx| {
                    if sound {
                        crate::sounds::CLOSE.play(cx);
                    }
                    go(&state, Phase::Idle, window, cx);
                })
            };
            let confirm: Action = {
                let (state, on_delete) = (state.clone(), self.on_delete.clone());
                Rc::new(move |window, cx| {
                    delete(&state, on_delete.as_ref(), sound, window, cx);
                })
            };
            if let Some(handle) = &self.handle {
                *handle.0.borrow_mut() = match phase {
                    _ if self.disabled => None,
                    Phase::Idle => Some(arm.clone()),
                    Phase::Confirm => Some(confirm.clone()),
                    _ => None,
                };
            }

            let present =
                motion::presence_list("faces", &[phase], Transition::NONE, EXIT, window, cx);
            let settled = present.len() == 1 && (width == face_width || !used);
            let mut ringed = false;
            let faces: Vec<_> = present
                .into_iter()
                .map(|item| {
                    let at = item.key as usize;
                    window.with_id(at, |window| {
                        let open = item.presence.open;
                        let face = Face { item, reduce };
                        let content = match face.item.key {
                            Phase::Idle => {
                                let focus = state.read(cx).bin.clone();
                                ringed |= focus_visible("ringed", &focus, window, cx);
                                let press = (open && !self.disabled).then(|| arm.clone());
                                self.bin(&face, focus, ringed, press, window, cx)
                            }
                            Phase::Confirm => {
                                let press = open.then(|| (cancel.clone(), confirm.clone()));
                                self.question(&face, &state, press, window, cx)
                            }
                            Phase::Deleting => self.spinner(&face, window, cx),
                            Phase::Deleted => self.done(&face, window, cx),
                        };
                        let slot = div().flex_none().child(content);
                        if open {
                            slot
                        } else {
                            let top = if at == Phase::Confirm as usize {
                                3.
                            } else {
                                -1.
                            };
                            slot.absolute().left(px(left[at])).top(px(top))
                        }
                    })
                })
                .collect();

            let content = div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .children(faces);
            let content = effect(content);
            let content = if settled && !ringed {
                content
            } else {
                content.rounded(px(17.)).clip()
            };
            let mut pill = div()
                .id(id)
                .relative()
                .flex_none()
                .h_9()
                .w(px(width))
                .rounded_full()
                .border_1()
                .border_color(theme.border)
                .bg(theme.background)
                .type_sm()
                .medium()
                .track_focus(&pill_focus.tab_stop(false))
                .on_key_down(move |event, window, cx| {
                    if event.keystroke.key == "escape" && phase == Phase::Confirm {
                        cx.stop_propagation();
                        cancel(window, cx);
                    }
                })
                .child(div().cover().child(content));
            pill.style().refine(&self.style);
            effect(pill).opacity(if self.disabled { 0.5 } else { 1. })
        })
    }
}

/// One step's content as it comes and goes.
struct Face {
    item: Present<Phase>,
    reduce: bool,
}

impl Face {
    /// What comes covers what leaves.
    fn hovered(&self, pointer: &Pointer) -> bool {
        pointer.hovered && self.item.presence.open
    }

    fn spring(&self) -> Transition {
        if self.item.presence.open {
            SPRING_SWAP
        } else {
            EXIT
        }
    }

    fn opacity(&self, window: &mut Window, cx: &mut App) -> f32 {
        let open = self.item.presence.open;
        let fade = if open { FADE_IN } else { EXIT };
        self.toward("opacity", 0., 1., fade, window, cx)
    }

    /// A value that is `away` before the content comes and after it goes.
    fn toward(
        &self,
        id: &'static str,
        away: f32,
        home: f32,
        transition: Transition,
        window: &mut Window,
        cx: &mut App,
    ) -> f32 {
        let start = if self.item.initial { home } else { away };
        let target = if self.item.presence.open { home } else { away };
        animated_from(id, start, target, transition, window, cx)
    }

    /// Fades, grows and sharpens it.
    fn show(
        &self,
        content: impl IntoElement,
        pressed: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let (small, blur) = if self.reduce { (1., 0.) } else { (0.8, 3.) };
        let resting = if pressed && !self.reduce { 0.9 } else { 1. };
        let spring = self.spring();
        let scale = self.toward("scale", small, resting, spring, window, cx);
        let blur = self.toward("blur", blur, 0., spring, window, cx);
        effect(content)
            .opacity(self.opacity(window, cx))
            .transform(Transform::new().scale(scale))
            .blur(blur.max(0.))
            .into_any_element()
    }
}

impl DeleteButton {
    fn content_width(&self, phase: Phase, window: &mut Window) -> f32 {
        match phase {
            Phase::Idle | Phase::Deleting => 36.,
            Phase::Confirm => 68.,
            Phase::Deleted => {
                let mut style = window.text_style();
                style.refine(&self.style.text);
                style.font_size = px(14.).into();
                style.font_weight = gpui::FontWeight::MEDIUM;
                let shaped = text(self.labels.deleted.clone())
                    .nowrap()
                    .shape(&style, window);
                let text = shaped.clusters.last().map_or(0., |last| last.right);
                12. + 16. + 6. + text + 14.
            }
        }
    }

    fn bin(
        &mut self,
        face: &Face,
        focus: FocusHandle,
        ringed: bool,
        press: Option<Action>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let pointer = pointer("pointer", window, cx);
        let color = if face.hovered(&pointer) && !self.disabled {
            theme.destructive
        } else {
            theme.muted_foreground
        };
        let color = animated("color", color, Transition::CSS, window, cx);
        let button = div()
            .id("bin")
            .relative()
            .size_9()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .role(Role::Button)
            .aria_label(self.labels.delete.clone())
            .when(ringed, |this| {
                let ring = ring(2., alpha(theme.ring, 0.5)).inset();
                this.child(box_shadow(px(18.), [ring]))
            })
            .child(lucide::TRASH_2.size_4().text_color(color));
        let button = pointer.track(button);
        let button = match press {
            Some(press) => button
                .track_focus(&focus.tab_stop(true))
                .cursor(CursorStyle::PointingHand)
                .on_click(move |_, window, cx| press(window, cx)),
            None => button,
        };
        face.show(button, pointer.pressed, window, cx)
    }

    /// The cross and the tick.
    fn question(
        &mut self,
        face: &Face,
        state: &Entity<State>,
        press: Option<(Action, Action)>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let (cancel, confirm) = press.unzip();
        let handles = state.read(cx);
        let (cancel_focus, confirm_focus) = (handles.cancel.clone(), handles.confirm.clone());
        let cross = Side {
            label: self.labels.cancel.clone(),
            icon: lucide::X.size_4(),
            offset: SPREAD,
            background: [gpui::transparent_black(), theme.muted],
            color: [theme.muted_foreground, theme.foreground],
        };
        let tick = Side {
            label: self.labels.confirm.clone(),
            icon: lucide::CHECK.size_4().stroke_width(2.5),
            offset: -SPREAD,
            background: [theme.destructive, alpha(theme.destructive, 0.9)],
            color: [gpui::white(); 2],
        };
        let cross = cross.render("cancel", face, cancel_focus, cancel, window, cx);
        let tick = tick.render("confirm", face, confirm_focus, confirm, window, cx);
        div()
            .w(px(68.))
            .flex()
            .items_center()
            .gap_1()
            .px_1()
            .child(cross)
            .child(tick)
            .into_any_element()
    }

    fn spinner(&self, face: &Face, window: &mut Window, cx: &mut App) -> AnyElement {
        let color = cx.theme().destructive;
        let turn = if face.reduce {
            0.
        } else {
            motion::elapsed("spin", (), None, window, cx) / SPIN_SECONDS * 360. % 360.
        };
        let spinner = drawing(move |bounds, window, _| {
            let at = Placement::fit(bounds, 24., 24.).rotated(turn);
            let stroke = Stroke::round(2.5);
            SvgPath::parse("M20 12a8 8 0 0 1-16 0a8 8 0 0 1 16 0Z").stroke(
                stroke,
                at,
                alpha(color, 0.25),
                window,
            );
            SvgPath::parse("M12 4a8 8 0 0 1 8 8").stroke(stroke, at, color, window);
        });
        let spinner = div()
            .id("deleting")
            .size_9()
            .flex()
            .items_center()
            .justify_center()
            .role(Role::Status)
            .aria_label(self.labels.deleting.clone())
            .child(spinner.size_4());
        face.show(spinner, false, window, cx)
    }

    fn done(&self, face: &Face, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = *cx.theme();
        let (start, draw) = if face.reduce {
            (1., Transition::NONE)
        } else {
            (0., DRAW)
        };
        let drawn = animated_from("drawn", start, 1., draw, window, cx);
        let check = drawing(move |bounds, window, _| {
            SvgPath::parse("M4.5 12.5l5 5L19.5 7").stroke(
                // Round ends show as a dot before the line starts.
                Stroke::round(2.5).trim(0., drawn.max(0.001)),
                Placement::fit(bounds, 24., 24.),
                theme.foreground,
                window,
            );
        });
        let done = div()
            .id("deleted")
            .h_9()
            .flex()
            .items_center()
            .gap_1p5()
            .pr_3p5()
            .pl_3()
            .text_color(theme.muted_foreground)
            .role(Role::Status)
            .aria_label(self.labels.deleted.clone())
            .child(check.flex_none().size_4())
            .child(text(self.labels.deleted.clone()).nowrap());
        face.show(done, false, window, cx)
    }
}

/// The cross or the tick. Colors are at rest and under the pointer.
struct Side {
    label: SharedString,
    icon: crate::icon::IconElement,
    offset: f32,
    background: [Hsla; 2],
    color: [Hsla; 2],
}

impl Side {
    fn render(
        self,
        id: &'static str,
        face: &Face,
        focus: FocusHandle,
        press: Option<Action>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        window.with_id(id, |window| {
            let ringed = focus_visible("ringed", &focus, window, cx);
            let pointer = pointer("pointer", window, cx);
            let hovered = usize::from(face.hovered(&pointer));
            let background = self.background[hovered];
            let background = animated("background", background, Transition::CSS, window, cx);
            let color = animated("color", self.color[hovered], Transition::CSS, window, cx);
            let (offset, small) = if face.reduce {
                (0., 1.)
            } else {
                (self.offset, 0.6)
            };
            let spring = face.spring();
            let x = face.toward("x", offset, 0., spring, window, cx);
            let scale = face.toward("scale", small, 1., spring, window, cx);
            let opacity = face.opacity(window, cx);
            let button = div()
                .id(id)
                .relative()
                .flex_none()
                .size_7()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(background)
                .role(Role::Button)
                .aria_label(self.label)
                .when(ringed, |this| {
                    this.child(box_shadow(px(14.), [ring(2., alpha(theme.ring, 0.5))]))
                })
                .child(self.icon.text_color(color));
            let button = pointer
                .track(button)
                // A press leaves the focus where it is, or losing it would cancel before the click.
                .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default());
            let button = match press {
                Some(press) => button
                    .track_focus(&focus.tab_stop(true))
                    .cursor(CursorStyle::PointingHand)
                    .on_click(move |_, window, cx| press(window, cx)),
                None => button,
            };
            effect(button)
                .opacity(opacity)
                .transform(Transform::new().translate(x, 0.).scale(scale))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Render, TestAppContext};

    struct Stage {
        handle: DeleteButtonHandle,
        fails: bool,
        deletes: usize,
    }

    impl Render for Stage {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let this = cx.entity();
            DeleteButton::new("delete")
                .handle(&self.handle)
                .on_delete(move |_, cx| {
                    let fails = this.update(cx, |this, _| {
                        this.deletes += 1;
                        this.fails
                    });
                    Task::ready(if fails {
                        Err(std::io::Error::other("no").into())
                    } else {
                        Ok(())
                    })
                })
        }
    }

    /// Whether it can be pressed `wait` ms after being confirmed twice at once, and how often it
    /// deleted.
    fn confirm(fails: bool, wait: u64, cx: &mut TestAppContext) -> (bool, usize) {
        cx.update(crate::init);
        let handle = DeleteButtonHandle::default();
        let (stage, cx) = cx.add_window_view(|_, _| Stage {
            handle: handle.clone(),
            fails,
            deletes: 0,
        });
        cx.update(|window, cx| handle.press(window, cx));
        cx.run_until_parked();
        cx.update(|window, cx| {
            handle.press(window, cx);
            handle.press(window, cx);
        });
        cx.executor().advance_clock(Duration::from_millis(wait));
        cx.run_until_parked();
        let ready = handle.0.borrow().is_some();
        (ready, stage.read_with(cx, |stage, _| stage.deletes))
    }

    #[gpui::test]
    fn deletes_once_and_comes_back(cx: &mut TestAppContext) {
        assert_eq!(confirm(false, 1000, cx), (false, 1));
        assert_eq!(confirm(false, 2500, cx), (true, 1));
    }

    #[gpui::test]
    fn a_failed_delete_comes_back_at_once(cx: &mut TestAppContext) {
        assert_eq!(confirm(true, 1, cx), (true, 1));
    }
}
